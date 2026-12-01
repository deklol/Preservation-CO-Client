# Runs only in the prepared Windows reference VM; never installs Windows services.
[CmdletBinding()]param([switch]$NoClient,[switch]$Resume,[ValidatePattern('^[a-zA-Z0-9_.-]+\.ps1$')][string]$SettingsScript='guest-native-settings.ps1',[ValidatePattern('^[a-zA-Z0-9_.-]+\.ps1$')][string]$CreaturesScript='guest-native-creatures.ps1')
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if (-not $root.StartsWith('C:\Users\Public\Documents\ConquerLab\native-server-',[StringComparison]::OrdinalIgnoreCase)) { throw 'Prepared native server guest directory required.' }
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
if ($config.schema -ne 1 -or $config.address -ne '10.50.65.2' -or $config.clientDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\5065-[a-f0-9]{12}\\client$') { throw 'Unexpected native guest profile.' }
$log=Join-Path $root 'native-bootstrap.log'
function Note([string]$Message) { Write-Host $Message;Add-Content -LiteralPath $log -Value $Message }
function Hash([string]$Path) {
 $stream=[IO.File]::OpenRead($Path);$sha=[Security.Cryptography.SHA256]::Create()
 try {return ([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$sha.Dispose()}
}
try {
 if ((Hash (Join-Path $root 'server.zip')) -ne $config.archiveSha256 -or (Hash (Join-Path $root 'legacy-account.exe')) -ne $config.accountSha256) { throw 'Native payload identity mismatch.' }
 $server=Join-Path $root 'server'
 if (-not (Test-Path $server)) { Note 'Extracting hash-verified native server copy...';Add-Type -AssemblyName System.IO.Compression.FileSystem;[IO.Compression.ZipFile]::ExtractToDirectory((Join-Path $root 'server.zip'),$server) }
 foreach ($entry in @(
  @{path='GameServer\MsgServer.exe';sha='38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351'},
  @{path='GameServer\NpcServer.exe';sha='6d2761ac6a5b27756cdeaa610c4edb42db583374a1df118be3c06b7fd7c48dd5'},
  @{path='MYSQL\bin\mysqld-nt.exe';sha='19e80afd45d80f8b21638326eedbba9c9a51a26eef3b0a6cac219873bbc21dc4'}
 )) {if ((Hash (Join-Path $server $entry.path)) -ne $entry.sha) { throw "Native executable identity mismatch: $($entry.path)" }}
 $running=@(Get-Process MsgServer,NpcServer,mysqld-nt,legacy-account -ErrorAction SilentlyContinue)
 if ($running.Count -and -not $Resume) { throw 'Native service processes already exist. Inspect them before starting another copy.' }
 $expectedPaths=@{'mysqld-nt'=(Join-Path $server 'MYSQL\bin\mysqld-nt.exe');'legacy-account'=(Join-Path $root 'legacy-account.exe');'MsgServer'=(Join-Path $server 'GameServer\MsgServer.exe');'NpcServer'=(Join-Path $server 'GameServer\NpcServer.exe')}
 foreach ($process in $running) {if ($process.Path -ne $expectedPaths[$process.ProcessName]) {throw 'An unrelated server process is running; refusing to reuse it.'}}
 foreach ($name in $expectedPaths.Keys) {if (@($running | Where-Object ProcessName -eq $name).Count -gt 1) {throw 'Duplicate server processes require inspection.'}}
 $mysqlRoot=Join-Path $server 'MYSQL';$mysql=Join-Path $mysqlRoot 'bin\mysql.exe'
 $oldRuntime=Join-Path $root 'native-runtime.json'
 if (Test-Path $oldRuntime) {Copy-Item -LiteralPath $oldRuntime -Destination (Join-Path $root ('native-runtime-before-'+[Guid]::NewGuid().ToString('N')+'.json'))}
 $runtime=[ordered]@{schema=1;address='10.50.65.2';processes=@();accountReady=$false;gameReady=$false;gmVerified=$false;pmVerified=$false}
 function Save-Runtime { $runtime | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $root 'native-runtime.json') }
 function Start-ServiceProcess([string]$Name,[string]$Exe,[string[]]$Arguments,[string]$Directory) {
  $existing=@($running | Where-Object Path -eq $Exe)
  if ($existing.Count -eq 1) {
   $process=$existing[0]
   if ($process.HasExited) {throw 'A reused server process exited; inspect the partial startup.'}
   $runtime.processes+=@{name=$Name;pid=$process.Id;path=$Exe;startUtc=$process.StartTime.ToUniversalTime().ToString('o')};Save-Runtime
   Note ('Reusing verified '+$Name+' process '+$process.Id+'.')
   return $process
  }
  $options=@{FilePath=$Exe;WorkingDirectory=$Directory;WindowStyle='Hidden';PassThru=$true;RedirectStandardOutput=(Join-Path $root ($Name+'.log'));RedirectStandardError=(Join-Path $root ($Name+'-error.log'))}
  if ($Arguments.Count -gt 0 -and $Arguments[0]) {$options.ArgumentList=$Arguments}
  $process=Start-Process @options
  $runtime.processes+=@{name=$Name;pid=$process.Id;path=$Exe;startUtc=$process.StartTime.ToUniversalTime().ToString('o')};Save-Runtime
  return $process
 }
 Note 'Starting bundled MySQL only on guest loopback; no service is installed.'
 $database=Start-ServiceProcess 'mysql' (Join-Path $mysqlRoot 'bin\mysqld-nt.exe') @('--no-defaults','--standalone','--console',('--basedir='+$mysqlRoot),('--datadir='+(Join-Path $mysqlRoot 'data')),'--skip-innodb','--skip-grant-tables','--bind-address=127.0.0.1','--port=3306') $mysqlRoot
 $ready=$false
 for ($attempt=0;$attempt -lt 30;$attempt++) { $result=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names '--execute=SELECT VERSION()' 2>$null;if ($LASTEXITCODE -eq 0) {$ready=$true;break};Start-Sleep -Seconds 1 }
 if (-not $ready) {throw 'Native MySQL did not become ready.'};Note ('Native MySQL version: '+($result -join ' '))
 function Query([string]$Sql) {
  $output=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
  if ($LASTEXITCODE -ne 0) {throw 'Native fixture SQL failed.'};return ($output -join "`n").Trim()
 }
 $sqlBaseline=Join-Path $server 'baseline\cq.sql'
 if (Test-Path $sqlBaseline) {
  $baseline=Get-Content (Join-Path $server 'baseline\manifest.json') -Raw | ConvertFrom-Json
  $digest=Hash $sqlBaseline
  if ($baseline.schema -ne 1 -or -not $baseline.sqlRoundTripVerified -or $digest -ne $baseline.files.'cq.sql'.sha256 -or $baseline.serverSha256 -ne '38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351') {throw 'SQL baseline identity mismatch.'}
  $receipt=Join-Path $mysqlRoot 'data\baseline-applied.sha256'
  $exists=Query "SHOW DATABASES LIKE 'cq'"
  if ($exists) {
   if (-not (Test-Path $receipt) -or (Get-Content $receipt -Raw).Trim() -ne $digest) {throw 'Existing CQ has no matching baseline receipt; refusing to overwrite player data.'}
   Note 'Existing player database retained; baseline SQL is not imported again.'
  } else {
   if (Test-Path $receipt) {throw 'Baseline receipt exists but CQ is missing.'}
   [void](Query 'CREATE DATABASE cq')
   $import=Start-Process $mysql -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','cq') -RedirectStandardInput $sqlBaseline -RedirectStandardOutput (Join-Path $root 'baseline-import.log') -RedirectStandardError (Join-Path $root 'baseline-import-error.log') -WindowStyle Hidden -Wait -PassThru
   if ($import.ExitCode -ne 0) {throw 'Fresh SQL baseline import failed; inspect the new database before retrying.'}
   Set-Content -Encoding ASCII -Path $receipt -Value $digest
   Note 'Imported the SQL baseline into the fresh database, including preserved character and inventory.'
  }
  if (-not (Test-Path (Join-Path $root 'native-lab-settings.json'))) {Copy-Item (Join-Path $server 'baseline\native-lab-settings.json') (Join-Path $root 'native-lab-settings.json')}
 }
 $count=Query "SELECT COUNT(*) FROM cq.account WHERE name='admin'"
 if ($count -eq '0') { [void](Query "INSERT INTO cq.account (name,password) VALUES ('admin','admin')") }
 elseif ($count -eq '1') {
  $dump=Start-Process (Join-Path $mysqlRoot 'bin\mysqldump.exe') -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--no-create-info',"--where=name='admin'",'cq','account') -Wait -PassThru -WindowStyle Hidden -RedirectStandardOutput (Join-Path $root 'admin-account-before.sql')
  if ($dump.ExitCode -ne 0) {throw 'Could not preserve existing requested account.'}
  [void](Query "UPDATE cq.account SET password='admin' WHERE name='admin'")
 } else {throw 'Unexpected duplicate admin fixture.'}
 $accountId=[uint32](Query "SELECT id FROM cq.account WHERE name='admin' AND password='admin'")
 if ($accountId -eq 0) {throw 'Invalid admin account ID.'}
 $runtime['accountId']=$accountId
 $runtime['characterName']=Query ('SELECT name FROM cq.cq_user WHERE account_id='+$accountId)
 $account=Start-ServiceProcess 'account' (Join-Path $root 'legacy-account.exe') @('10.50.65.2',("$accountId")) $root
 Start-Sleep -Seconds 2
 if ($account.HasExited) {throw 'Native Rust account fixture exited. Inspect account-error.log.'}
 $runtime.accountReady=$true;Save-Runtime
 $gameRoot=Join-Path $server 'GameServer'
 $gameConfig=Join-Path $gameRoot 'config.ini'
 $encoding=[Text.Encoding]::GetEncoding(28591)
 $text=$encoding.GetString([IO.File]::ReadAllBytes($gameConfig))
 if ([regex]::Matches($text,'(?m)^GAMESERVER_IP\s*=').Count -ne 1) {throw 'Unexpected native game endpoint configuration.'}
 Copy-Item -LiteralPath $gameConfig -Destination (Join-Path $root 'game-config-before.ini')
 $text=[regex]::Replace($text,'(?m)^(GAMESERVER_IP\s*=)[^\r\n]*',{param($match) $match.Groups[1].Value+'127.0.0.1'})
 [IO.File]::WriteAllBytes($gameConfig,$encoding.GetBytes($text))
 Note 'Starting original native MsgServer and NpcServer...'
 $game=Start-ServiceProcess 'game' (Join-Path $gameRoot 'MsgServer.exe') @('') $gameRoot
 if (Test-Path (Join-Path $root 'native-lab-settings.json')) {
  $applied=$false
  for ($attempt=0;$attempt -lt 20;$attempt++) {
   try {& (Join-Path $root $SettingsScript);$applied=$true;break} catch {if ($game.HasExited) {throw};Start-Sleep -Milliseconds 200}
  }
  if (-not $applied) {throw 'Native punishment setting could not be applied before startup completed.'}
 }
 Start-Sleep -Seconds 5
 $ready=$false
 for ($attempt=0;$attempt -lt 60;$attempt++) {
  if ($game.HasExited) {throw 'Native MsgServer exited during startup.'}
  if ((Test-Path (Join-Path $root 'account.log')) -and (Get-Content (Join-Path $root 'account.log') -Raw) -match 'game IPC registered') {
   $tcp=New-Object Net.Sockets.TcpClient
   try {$pending=$tcp.BeginConnect('10.50.65.2',5816,$null,$null);if ($pending.AsyncWaitHandle.WaitOne(1000)) {$tcp.EndConnect($pending);$ready=$true}} catch {} finally {$tcp.Close()}
   if ($ready) {break}
  }
  Start-Sleep -Seconds 2
 }
 if (-not $ready) {throw 'Native game/account connection did not become ready.'}
 $npc=Start-ServiceProcess 'npc' (Join-Path $gameRoot 'NpcServer.exe') @('') $gameRoot
 $runtime.gameReady=$true;Save-Runtime
 if (Test-Path (Join-Path $root 'native-lab-settings.json')) {& (Join-Path $root $SettingsScript)}
 & (Join-Path $root $CreaturesScript) -Repair
 Note 'Native server ready in this VM. Realm Lab5065; admin / admin. GM verification is pending.'
 if ($NoClient) {return}
 Note 'Use the existing Lab Client routing-hook shortcut. Server startup does not launch an unhooked client or insert the VM address into its server list.'
} catch { Note ('ERROR: '+$_.Exception.Message);throw }
