# Completes an already ready native lab without restarting MySQL/account/game.
[CmdletBinding()]param()
$ErrorActionPreference='Stop'
if (-not $PSScriptRoot.StartsWith('C:\Users\Public\Documents\ConquerLab\native-server-',[StringComparison]::OrdinalIgnoreCase)) {throw 'Prepared native reference directory required.'}
$config=Get-Content (Join-Path $PSScriptRoot 'native-config.json') -Raw | ConvertFrom-Json
$runtime=Get-Content (Join-Path $PSScriptRoot 'native-runtime.json') -Raw | ConvertFrom-Json
if (-not $runtime.accountReady -or -not $runtime.gameReady -or $config.address -ne '10.50.65.2' -or $config.clientDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\5065-[a-f0-9]{12}\\client$') {throw 'Native lab is not ready.'}
$server=Join-Path $PSScriptRoot 'server\GameServer'
$tcp=New-Object Net.Sockets.TcpClient
try {
 $pending=$tcp.BeginConnect('127.0.0.1',5816,$null,$null)
 if ($pending.AsyncWaitHandle.WaitOne(2000)) {$tcp.EndConnect($pending);$loopback=$true}else{$loopback=$false}
} catch {$loopback=$false} finally {$tcp.Close()}
if ($loopback) {
 $path=Join-Path $server 'config.ini';$encoding=[Text.Encoding]::GetEncoding(28591)
 $text=$encoding.GetString([IO.File]::ReadAllBytes($path))
 $text=[regex]::Replace($text,'(?m)^(GAMESERVER_IP\s*=)[^\r\n]*',{param($match) $match.Groups[1].Value+'127.0.0.1'})
 [IO.File]::WriteAllBytes($path,$encoding.GetBytes($text))
 foreach ($process in @(Get-Process NpcServer -ErrorAction SilentlyContinue)) {if ($process.Path -eq (Join-Path $server 'NpcServer.exe')) {Stop-Process -Id $process.Id}}
 $npc=Start-Process (Join-Path $server 'NpcServer.exe') -WorkingDirectory $server -WindowStyle Hidden -PassThru
 $runtime.processes=@($runtime.processes | Where-Object name -ne 'npc')+@(@{name='npc';pid=$npc.Id;path=(Join-Path $server 'NpcServer.exe');startUtc=$npc.StartTime.ToUniversalTime().ToString('o')})
 $runtime | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $PSScriptRoot 'native-runtime.json')
 Write-Host 'Native NPC connection restored to the guest-loopback game endpoint.'
}
$client=$config.clientDirectory
$desktop=[Environment]::GetFolderPath('DesktopDirectory')
$shell=New-Object -ComObject WScript.Shell;$link=$shell.CreateShortcut((Join-Path $desktop 'Lab Client.lnk'));$link.TargetPath=Join-Path $client 'Conquer.exe';$link.Arguments='blacknull';$link.WorkingDirectory=$client;$link.Save()
Write-Host 'Same-VM native server: 10.50.65.2. Realm Lab5065. Player admin / admin. GM verification pending.'
$existing=@(Get-Process Conquer -ErrorAction SilentlyContinue | Where-Object Path -eq (Join-Path $client 'Conquer.exe'))
if (-not $existing.Count) {Start-Process (Join-Path $client 'Conquer.exe') -ArgumentList 'blacknull' -WorkingDirectory $client}
