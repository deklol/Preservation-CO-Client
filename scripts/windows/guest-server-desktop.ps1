# Windows 8.1/PowerShell 4: starts only the prepared same-VM reference server.
[CmdletBinding()]param([switch]$Status)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
$profile=Get-Content ([IO.Path]::ChangeExtension($PSCommandPath,'.json')) -Raw | ConvertFrom-Json
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
if ($profile.schema -ne 1 -or $profile.serverRoot -ne $root -or $config.address -ne '10.50.65.2' -or $profile.hookDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}\\reference-hook-[a-f0-9]{32}$' -or (Split-Path -Parent $profile.hookDirectory) -ne $root) {throw 'Unexpected desktop server profile.'}
foreach ($file in $profile.files) {
 if (-not $file.path.StartsWith($root+'\',[StringComparison]::OrdinalIgnoreCase) -or (Get-FileHash -LiteralPath $file.path -Algorithm SHA256).Hash.ToLowerInvariant() -ne $file.sha256) {throw 'Desktop helper identity mismatch.'}
}
$principal=New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {throw 'Run the Lab Server desktop shortcut as administrator.'}
$mutex=New-Object Threading.Mutex($false,('Local\ConquerLabServer-'+(Split-Path $root -Leaf)))
$locked=$false
try {
 $locked=$mutex.WaitOne(0)
 if (-not $locked) {Write-Host 'Lab Server is already starting in another window.';return}
 Start-Transcript -Path (Join-Path $root 'desktop-server.log') -Append | Out-Null
 if (-not (Get-NetIPAddress -AddressFamily IPv4 -IPAddress $config.address -ErrorAction SilentlyContinue)) {throw 'The prepared VM address 10.50.65.2 is missing. Restore the private lab network first.'}
 $expected=@{
  'mysqld-nt'=(Join-Path $root 'server\MYSQL\bin\mysqld-nt.exe')
  'legacy-account'=(Join-Path $root 'legacy-account.exe')
  'MsgServer'=(Join-Path $root 'server\GameServer\MsgServer.exe')
  'NpcServer'=(Join-Path $root 'server\GameServer\NpcServer.exe')
 }
 function Services {
  $all=@(Get-Process mysqld-nt,legacy-account,MsgServer,NpcServer -ErrorAction SilentlyContinue)
  foreach ($p in $all) {if (-not $expected.ContainsKey($p.ProcessName) -or $p.Path -ne $expected[$p.ProcessName]) {throw 'A different server instance is running; it was left unchanged.'}}
  foreach ($name in $expected.Keys) {if (@($all | Where-Object ProcessName -eq $name).Count -gt 1) {throw 'Duplicate native server processes detected.'}}
  return $all
 }
 function Test-Port([string]$Address,[int]$Port) {
  $tcp=New-Object Net.Sockets.TcpClient
  try {$pending=$tcp.BeginConnect($Address,$Port,$null,$null);if (-not $pending.AsyncWaitHandle.WaitOne(2000)) {return $false};$tcp.EndConnect($pending);return $true} catch {return $false} finally {$tcp.Close()}
 }
 $services=@(Services)
 if ($services.Count -lt 4) {
  if ($Status) {Write-Host 'Lab Server is stopped.';return}
  @{schema=1;disablePunishment=$true} | ConvertTo-Json | Set-Content (Join-Path $root 'native-lab-settings.json')
  & (Join-Path $root $profile.bootstrapScript) -NoClient -Resume -SettingsScript $profile.settingsScript -CreaturesScript $profile.creaturesScript
  $services=@(Services)
 }
 if ($services.Count -ne 4) {throw 'Server startup remains incomplete; inspect desktop-server.log.'}
 if (-not (Test-Port '127.0.0.1' 9958) -or -not (Test-Port $config.address 5816)) {throw 'The native account/game listeners are not ready.'}
 $ipc=@(Get-NetTCPConnection -LocalPort 9865 -State Established -ErrorAction SilentlyContinue)
 if (-not $ipc.Count) {throw 'The game server has not registered with the Rust account fixture.'}
 if ($Status) {& (Join-Path $root $profile.creaturesScript)} else {& (Join-Path $root $profile.creaturesScript) -Repair}
 $services=@(Services)
 $mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
 $id=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+"SELECT id FROM cq.account WHERE name='admin'")
 # The historical account.id column uses ZEROFILL: its text result is 0003.
 [uint32]$accountIdentity=0
 if ($LASTEXITCODE -ne 0 -or -not [uint32]::TryParse(($id -join '').Trim(),[ref]$accountIdentity) -or $accountIdentity -ne 3) {throw 'The preserved admin account identity is unexpected.'}
 $runtimePath=Join-Path $root 'native-runtime.json'
 $runtime=Get-Content $runtimePath -Raw | ConvertFrom-Json
 if ($runtime.accountId -ne 3) {throw 'Native runtime account identity mismatch.'}
 if (-not $Status) {
  Copy-Item -LiteralPath $runtimePath -Destination (Join-Path $root ('native-runtime-before-desktop-'+[Guid]::NewGuid().ToString('N')+'.json'))
  $runtime.processes=@($services | ForEach-Object { $name=switch ($_.ProcessName) {'mysqld-nt' {'mysql'};'legacy-account' {'account'};'MsgServer' {'game'};'NpcServer' {'npc'}};@{name=$name;pid=$_.Id;path=$_.Path;startUtc=$_.StartTime.ToUniversalTime().ToString('o')} })
  $runtime.accountReady=$true;$runtime.gameReady=$true;$runtime.address=$config.address
  $runtime | ConvertTo-Json -Depth 6 | Set-Content $runtimePath
  & (Join-Path $root $profile.settingsScript) -DisablePunishment
  & $profile.clientPrepScript -PrepareOnly
 }
 & (Join-Path $root $profile.settingsScript) -VerifyOnly
 $list=Join-Path $config.clientDirectory 'Server.dat'
 $text=[Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($list))
 $addresses=[regex]::Matches($text,'(?m)^Ip\d+=([^\r\n]+)')
 if ($addresses.Count -ne 84 -or @($addresses | Where-Object {$_.Groups[1].Value -ne '192.0.2.1'}).Count) {throw 'Lab Client local-routing profile is not ready.'}
 $record=@{schema=1;ok=$true;utc=[DateTime]::UtcNow.ToString('o');accountPort=9958;gameAddress=$config.address;gamePort=5816;punishmentDisabled=$true;services=@($services | Select-Object ProcessName,Id);clientRoutingReady=$true;creatureConnectionVerified=$true}
 $record | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $root 'desktop-server-status.json')
 Write-Host 'Lab Server READY. Local routing checked; bot-jail punishment verified OFF.' -ForegroundColor Green
 Write-Host 'Open Lab Client, select Lab5065, and use admin / admin. Existing player progress is preserved.'
} catch {
 Write-Host ('Lab Server failed: '+$_.Exception.Message) -ForegroundColor Red
 throw
} finally {
 try {Stop-Transcript | Out-Null} catch {}
 if ($locked) {$mutex.ReleaseMutex()}
 $mutex.Dispose()
}
