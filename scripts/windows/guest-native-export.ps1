# Consistent full SQL snapshot from only the prepared native guest; player data stays private.
[CmdletBinding()]param([switch]$ResumeTransfer)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
try {
$principal=New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
 $arguments=@('-NoProfile','-ExecutionPolicy','Bypass','-File',('"'+$PSCommandPath+'"'))
 if ($ResumeTransfer) {$arguments+='-ResumeTransfer'}
 Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -ArgumentList $arguments
 return
}
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
$runtime=Get-Content (Join-Path $root 'native-runtime.json') -Raw | ConvertFrom-Json
$upload=Get-Content (Join-Path $root 'snapshot-upload.json') -Raw | ConvertFrom-Json
if ($config.address -ne '10.50.65.2' -or $runtime.accountId -ne 3 -or -not $runtime.gameReady -or $upload.host -ne '10.50.65.1' -or $upload.port -ne 9866 -or $upload.token -notmatch '^[a-f0-9]{64}$') {throw 'Expected private snapshot profile.'}
function Hash([string]$Path) {
 $stream=[IO.File]::OpenRead($Path);$sha=[Security.Cryptography.SHA256]::Create()
 try {return ([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$sha.Dispose()}
}
$game=Join-Path $root 'server\GameServer'
if ((Hash (Join-Path $game 'MsgServer.exe')) -ne '38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351') {throw 'Native binary identity mismatch.'}
$mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
function Query([string]$Sql) {
 $value=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
 if ($LASTEXITCODE -ne 0) {throw 'Snapshot SQL query failed.'}
 return @($value)
}
if ((Query 'SELECT VERSION()') -ne '4.0.17-nt' -or (Query "SELECT COUNT(*) FROM cq.cq_user WHERE id=4983955 AND account_id=3 AND HEX(name)='546573745B504D5D'") -ne '1') {throw 'Native snapshot identity mismatch.'}
$work=if ($ResumeTransfer) {
 $saved=@(Get-ChildItem $root -Directory | Where-Object {$_.Name -match '^snapshot-[a-f0-9]{32}$' -and (Test-Path (Join-Path $_.FullName 'snapshot.json'))} | Sort-Object CreationTimeUtc -Descending | Select-Object -First 1)
 if ($saved.Count -ne 1) {throw 'No completed native snapshot is available to resume.'}
 & (Join-Path $root 'guest-native-creatures.ps1') -Repair
 $saved[0].FullName
} else {Join-Path $root ('snapshot-'+[Guid]::NewGuid().ToString('N'))}
if (-not $ResumeTransfer) {
New-Item -ItemType Directory $work | Out-Null
Start-Transcript (Join-Path $root 'snapshot-export.log') | Out-Null
$stopped=$false
try {
 foreach ($process in @(Get-Process Conquer -ErrorAction SilentlyContinue)) {if ($process.Path -eq (Join-Path $config.clientDirectory 'Conquer.exe')) {Stop-Process -Id $process.Id}}
 Start-Sleep -Seconds 7
 foreach ($name in @('npc','game')) {
  $record=@($runtime.processes | Where-Object name -eq $name)
  if ($record.Count -ne 1) {throw 'Expected exactly one recorded native writer.'}
  $process=Get-Process -Id $record[0].pid -ErrorAction SilentlyContinue
  if (-not $process -or $process.Path -ne $record[0].path -or $process.StartTime.ToUniversalTime().ToString('o') -ne $record[0].startUtc -or -not $process.Path.StartsWith($game+'\',[StringComparison]::OrdinalIgnoreCase)) {throw 'Native writer is stopped or its identity changed. Run Lab Server to READY before exporting.'}
 }
 $stopped=$true
 foreach ($name in @('npc','game')) {$record=@($runtime.processes | Where-Object name -eq $name);Stop-Process -Id $record[0].pid -Force}
 $dump=Join-Path $work 'cq.sql'
 $saved=Start-Process (Join-Path $root 'server\MYSQL\bin\mysqldump.exe') -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--opt','--quote-names',('--result-file='+$dump),'cq') -Wait -PassThru -WindowStyle Hidden
 if ($saved.ExitCode -ne 0 -or (Get-Item $dump).Length -lt 10000) {throw 'Native full SQL export failed.'}
 $counts=@();foreach ($table in (Query 'SHOW TABLES FROM cq')) {
  if ($table -notmatch '^[a-zA-Z0-9_]+$') {throw 'Unexpected native table name.'}
  $counts+=($table+"`t"+(Query ('SELECT COUNT(*) FROM cq.'+$table)))
 }
 $counts | Set-Content -Encoding ASCII (Join-Path $work 'counts.tsv')
 $queries=@{
  'monster-details.tsv'='SELECT id,HEX(name),lookface,level,life,attack_min,attack_max,defence FROM cq.cq_monstertype ORDER BY id';
  'generators.tsv'='SELECT id,mapid,bound_x,bound_y,bound_cx,bound_cy,npctype,maxnpc FROM cq.cq_generator ORDER BY id';
  'maps.tsv'='SELECT id,HEX(name),mapdoc FROM cq.cq_map ORDER BY id';
  'actions.tsv'='SELECT id,id_next,id_nextfail,type,data,HEX(param) FROM cq.cq_action ORDER BY id'
 }
 foreach ($name in $queries.Keys) {Query $queries[$name] | Set-Content -Encoding ASCII (Join-Path $work $name)}
 foreach ($name in @('Cn_Res.ini','StrRes.ini')) {Copy-Item -LiteralPath (Join-Path $game ('ini\'+$name)) -Destination (Join-Path $work $name)}
 if (Test-Path (Join-Path $root 'native-lab-settings.json')) {Copy-Item (Join-Path $root 'native-lab-settings.json') (Join-Path $work 'native-lab-settings.json')}
 $assets=@()
 $captureProfile=Join-Path $root 'baseline-capture-profile.json'
 if (Test-Path $captureProfile) {
  $profile=Get-Content $captureProfile -Raw | ConvertFrom-Json
  foreach ($asset in $profile.assets) {
   if ($asset.path -notmatch '^map/(?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_.-]+$' -or @($asset.path.Split('/') | Where-Object {$_ -in @('.','..')}).Count) {throw 'Unexpected baseline capture map path.'}
   $file=Join-Path $game $asset.path
   $digest=Hash $file
   if ($digest -ne $asset.sha256) {throw 'Live map overlay differs from the baseline; review before refreshing.'}
   $assets+=@{path=$asset.path;bytes=(Get-Item $file).Length;sha256=$digest}
  }
 }
 $manifest=[ordered]@{schema=1;source='native private VM';mysqlVersion='4.0.17-nt';serverSha256=(Hash (Join-Path $game 'MsgServer.exe'));characterId=4983955;accountId=3;preservesPlayerData=$true;capturedUtc=[DateTime]::UtcNow.ToString('o');files=@();assets=$assets}
 foreach ($file in Get-ChildItem -LiteralPath $work -File) {$manifest.files+=@{path=$file.Name;bytes=$file.Length;sha256=(Hash $file.FullName)}}
 $manifest | ConvertTo-Json -Depth 5 | Set-Content -Encoding ASCII (Join-Path $work 'snapshot.json')
} finally {
 if ($stopped) {
  $previous=@($runtime.processes | Where-Object {$_.name -in @('game','npc')})
  $runtime.processes=@($runtime.processes | Where-Object {$_.name -notin @('game','npc')})
  foreach ($entry in @(@('game','MsgServer.exe'),@('npc','NpcServer.exe'))) {
   if ($entry[0] -eq 'npc') {
    $listening=$false
    for ($attempt=0;$attempt -lt 60;$attempt++) {if (@(Get-NetTCPConnection -State Listen -LocalPort 5816 -ErrorAction SilentlyContinue).Count) {$listening=$true;break};Start-Sleep -Seconds 2}
    if (-not $listening) {throw 'Game listener did not become ready before restarting creatures.'}
   }
   $old=@($previous | Where-Object name -eq $entry[0])
   $alive=if ($old.Count -eq 1) {Get-Process -Id $old[0].pid -ErrorAction SilentlyContinue} else {$null}
   if ($alive -and $alive.Path -eq $old[0].path -and $alive.StartTime.ToUniversalTime().ToString('o') -eq $old[0].startUtc) {$runtime.processes+=$old[0];continue}
   $exe=Join-Path $game $entry[1]
   $process=Start-Process $exe -WorkingDirectory $game -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $work ($entry[0]+'.log')) -RedirectStandardError (Join-Path $work ($entry[0]+'-error.log'))
   $runtime.processes+=@{name=$entry[0];pid=$process.Id;path=$exe;startUtc=$process.StartTime.ToUniversalTime().ToString('o')}
   Start-Sleep -Seconds 5
   if ($process.HasExited) {throw 'Native writer restart failed.'}
  }
  $runtime.gameReady=$true
  $runtime | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $root 'native-runtime.json')
  if (Test-Path (Join-Path $root 'native-lab-settings.json')) {& (Join-Path $root 'guest-native-settings.ps1')}
  & (Join-Path $root 'guest-native-creatures.ps1') -Repair
 }
 Stop-Transcript | Out-Null
}
}
# Explicit allowlist excludes runtime logs and the transfer token from the archive.
$payload=Join-Path $root ('snapshot-payload-'+[Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $payload | Out-Null
$manifest=Get-Content (Join-Path $work 'snapshot.json') -Raw | ConvertFrom-Json
if ($manifest.schema -ne 1 -or $manifest.serverSha256 -ne '38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351' -or $manifest.accountId -ne 3 -or -not $manifest.preservesPlayerData) {throw 'Completed snapshot identity mismatch.'}
foreach ($entry in $manifest.files) {
 if ($entry.path -notin @('cq.sql','counts.tsv','monster-details.tsv','generators.tsv','maps.tsv','actions.tsv','Cn_Res.ini','StrRes.ini','native-lab-settings.json')) {throw 'Unexpected snapshot payload file.'}
 $source=Join-Path $work $entry.path
 if ((Hash $source) -ne $entry.sha256 -or (Get-Item $source).Length -ne $entry.bytes) {throw 'Completed snapshot changed before transfer.'}
 Copy-Item $source (Join-Path $payload $entry.path)
}
Copy-Item (Join-Path $work 'snapshot.json') (Join-Path $payload 'snapshot.json')
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive=$payload+'.zip'
[IO.Compression.ZipFile]::CreateFromDirectory($payload,$archive,[IO.Compression.CompressionLevel]::Fastest,$false)
$digest=Hash $archive
$size=(Get-Item $archive).Length
$client=New-Object Net.Sockets.TcpClient
try {
 $client.Connect('10.50.65.1',9866)
 $stream=$client.GetStream();$stream.ReadTimeout=120000;$stream.WriteTimeout=120000
 $header=[Text.Encoding]::ASCII.GetBytes("NATIVE-SNAPSHOT1`n"+$upload.token+"`n"+$size+"`n"+$digest+"`n")
 $stream.Write($header,0,$header.Length)
 $file=[IO.File]::OpenRead($archive);try {$file.CopyTo($stream,65536)} finally {$file.Dispose()}
 $stream.Flush()
 $reader=New-Object IO.StreamReader($stream,[Text.Encoding]::ASCII)
 $reply=$reader.ReadLine()
 if ($reply -ne ('OK '+$digest)) {throw 'Host did not acknowledge the verified snapshot.'}
 Write-Host ('SQL snapshot delivered and verified: '+$size+' bytes; SHA256 '+$digest)
 Write-Host 'All tables and current player inventory preserved. Native game/NPC restarted; punishment setting reapplied.'
} finally {$client.Close()}
} catch {
 @{utc=[DateTime]::UtcNow.ToString('o');message=$_.Exception.Message;location=$_.InvocationInfo.PositionMessage} | ConvertTo-Json | Set-Content (Join-Path $root 'snapshot-export-failure.json')
 throw
}
