# Checks the prepared creature service; repairs only its disconnected process.
[CmdletBinding()]param([switch]$Repair)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
$gameRoot=Join-Path $root 'server\GameServer'
$game=@(Get-Process MsgServer -ErrorAction SilentlyContinue)
$npc=@(Get-Process NpcServer -ErrorAction SilentlyContinue)
if ($game.Count -ne 1 -or $game[0].Path -ne (Join-Path $gameRoot 'MsgServer.exe') -or $npc.Count -gt 1) {throw 'Expected the prepared game and at most one creature process.'}
$exe=Join-Path $gameRoot 'NpcServer.exe'
if (($npc.Count -and $npc[0].Path -ne $exe) -or (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant() -ne '6d2761ac6a5b27756cdeaa610c4edb42db583374a1df118be3c06b7fd7c48dd5') {throw 'Creature service identity mismatch.'}
function Connected($Process) {
 if (-not $Process -or $Process.HasExited) {return $false}
 $connections=@(Get-NetTCPConnection -OwningProcess $Process.Id -State Established -ErrorAction SilentlyContinue | Where-Object {$_.RemotePort -eq 5816})
 foreach ($c in $connections) {
  $peer=@(Get-NetTCPConnection -OwningProcess $game[0].Id -State Established -LocalPort 5816 -ErrorAction SilentlyContinue | Where-Object {$_.RemotePort -eq $c.LocalPort -and $_.RemoteAddress -eq $c.LocalAddress -and $_.LocalAddress -eq $c.RemoteAddress})
  if ($peer.Count) {return $true}
 }
 return $false
}
$process=if ($npc.Count) {$npc[0]} else {$null}
# A fresh native process needs time to load maps before opening its game socket.
# Older disconnected processes have already exhausted this startup grace period.
if ($process -and ([DateTime]::UtcNow-$process.StartTime.ToUniversalTime()).TotalSeconds -lt 30) {
 for ($attempt=0;$attempt -lt 30;$attempt++) {
  if ($process.HasExited -or (Connected $process)) {break}
  Start-Sleep -Seconds 1
 }
}
if (-not (Connected $process)) {
 if (-not $Repair) {throw 'Creature service is disconnected; a running process alone is insufficient.'}
 $listening=$false
 for ($attempt=0;$attempt -lt 60;$attempt++) {
  if ($game[0].HasExited) {throw 'Game service exited; creature service was left unchanged.'}
  if (@(Get-NetTCPConnection -OwningProcess $game[0].Id -State Listen -LocalPort 5816 -ErrorAction SilentlyContinue).Count) {$listening=$true;break}
  Start-Sleep -Seconds 2
 }
 if (-not $listening) {throw 'Game listener is not ready; creature service was left unchanged.'}
 $runtimePath=Join-Path $root 'native-runtime.json'
 $runtime=Get-Content $runtimePath -Raw | ConvertFrom-Json
 Copy-Item $runtimePath (Join-Path $root ('native-runtime-before-creatures-'+[Guid]::NewGuid().ToString('N')+'.json'))
 if ($process) {Write-Host ('Restarting disconnected creature service '+$process.Id+'; game and database remain running.');Stop-Process -Id $process.Id;$process.WaitForExit()}
 $prefix=Join-Path $root ('creatures-'+[Guid]::NewGuid().ToString('N'))
 $process=Start-Process $exe -WorkingDirectory $gameRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput ($prefix+'.log') -RedirectStandardError ($prefix+'-error.log')
 $runtime.processes=@($runtime.processes | Where-Object name -ne 'npc')+@(@{name='npc';pid=$process.Id;path=$exe;startUtc=$process.StartTime.ToUniversalTime().ToString('o')})
 $runtime | ConvertTo-Json -Depth 6 | Set-Content $runtimePath
 $connected=$false
 for ($attempt=0;$attempt -lt 30;$attempt++) {if ($process.HasExited) {throw 'Creature service exited during startup.'};if (Connected $process) {$connected=$true;break};Start-Sleep -Seconds 1}
 if (-not $connected) {throw 'Creature service did not connect to MsgServer; inspect its retained logs.'}
}
@{schema=1;ok=$true;gamePid=$game[0].Id;npcPid=$process.Id;connectionVerified=$true;utc=[DateTime]::UtcNow.ToString('o')} | ConvertTo-Json | Set-Content (Join-Path $root 'creature-service-status.json')
Write-Host ('Creature service CONNECTED to MsgServer (both TCP endpoints verified); pid='+$process.Id+'.') -ForegroundColor Green
