# Apply only a hash-checked English patch in the prepared disposable reference VM.
[CmdletBinding()]param()
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest directory required.'}
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
$runtime=Get-Content (Join-Path $root 'native-runtime.json') -Raw | ConvertFrom-Json
$transfer=Get-Content (Join-Path $root 'active-english.json') -Raw | ConvertFrom-Json
$patch=$transfer.patchDirectory
if ($patch -notmatch ('^'+[regex]::Escape($root)+'\\english-[a-f0-9]{32}$') -or $config.address -ne '10.50.65.2') {throw 'Unexpected private English patch profile.'}
function Hash([string]$Path) {
 $stream=[IO.File]::OpenRead($Path);$sha=[Security.Cryptography.SHA256]::Create()
 try {return ([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$sha.Dispose()}
}
if ((Hash (Join-Path $patch 'manifest.json')) -ne $transfer.manifestSha256) {throw 'English manifest identity mismatch.'}
$manifest=Get-Content (Join-Path $patch 'manifest.json') -Raw | ConvertFrom-Json
if ($manifest.schema -ne 1 -or $manifest.rows -lt 1 -or $manifest.checks -lt $manifest.rows) {throw 'Invalid English patch manifest.'}
foreach ($entry in @(@('patch.sql','patchSha256'),@('preconditions.sql','preconditionsSha256'),@('postconditions.sql','postconditionsSha256'))) {
 if ((Hash (Join-Path $patch $entry[0])) -ne $manifest.($entry[1])) {throw ('SQL hash mismatch: '+$entry[0])}
}
$gameRoot=Join-Path $root 'server\GameServer'
foreach ($resource in $manifest.resources) {
 if ($resource.name -notin @('Cn_Res.ini','StrRes.ini') -or (Hash (Join-Path $patch $resource.name)) -ne $resource.afterSha256 -or (Hash (Join-Path $gameRoot ('ini\'+$resource.name))) -ne $resource.beforeSha256) {throw 'Resource identity mismatch; nothing changed.'}
}
$mapAssets=@($manifest.assets | Where-Object {$_})
$patchTables=@('cq_npc','cq_dynanpc','cq_monstertype','cq_action')
if (@($manifest.playerRelocations | Where-Object {$_}).Count) {$patchTables+='cq_user'}
foreach ($asset in $mapAssets) {
 if ($asset.path -notmatch '^map/(?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_.-]+$' -or @($asset.path.Split('/') | Where-Object {$_ -in @('.','..')}).Count) {throw 'Unexpected reviewed map asset path.'}
 $target=Join-Path $gameRoot $asset.path
 if ((Hash (Join-Path $patch ('assets/'+$asset.path))) -ne $asset.afterSha256) {throw 'Map payload identity mismatch.'}
 if ($asset.beforeSha256) {if (-not (Test-Path -LiteralPath $target) -or (Hash $target) -ne $asset.beforeSha256) {throw 'Original native map asset changed; nothing applied.'}}
 elseif (Test-Path -LiteralPath $target) {throw 'New collision dependency already exists; inspect before applying.'}
}
$backup=Join-Path $patch 'backup'
if (Test-Path $backup) {throw 'This English application already has evidence; do not rerun it.'}
New-Item -ItemType Directory $backup | Out-Null
Start-Transcript (Join-Path $patch 'apply.log') | Out-Null
$mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
function Query([string]$Sql) {
 $result=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
 if ($LASTEXITCODE -ne 0) {throw 'Native English query failed.'}
 return ($result -join "`n").Trim()
}
function Sql-File([string]$Source,[string]$Name) {
 $process=Start-Process $mysql -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--batch','--skip-column-names','cq') -RedirectStandardInput $Source -RedirectStandardOutput (Join-Path $patch ($Name+'.txt')) -RedirectStandardError (Join-Path $patch ($Name+'-error.txt')) -Wait -PassThru -WindowStyle Hidden
 if ($process.ExitCode -ne 0) {throw ('Native SQL file failed: '+$Name)}
}
function Check-Results([string]$Name) {
 $lines=@(Get-Content (Join-Path $patch ($Name+'.txt')))
 if ($lines.Count -ne [int]$manifest.checks -or @($lines | Where-Object {$_ -ne '1'}).Count) {
  $failures=@();for ($i=0;$i -lt $lines.Count;$i++) {if ($lines[$i] -ne '1') {$failures+=($i+1)}}
  throw ('English patch '+$Name+' failed at checks: '+(($failures | Select-Object -First 15) -join ',')+'; nothing further will be applied.')
 }
}
function Restore-MapAssets {
 foreach ($asset in $mapAssets) {
  $target=Join-Path $gameRoot $asset.path
  if ($asset.beforeSha256) {Copy-Item -LiteralPath (Join-Path $backup ('assets/'+$asset.path)) -Destination $target -Force}
  elseif (Test-Path -LiteralPath $target) {
   if ((Hash $target) -ne $asset.afterSha256) {throw 'Unexpected new map file during rollback; retained for inspection.'}
   Remove-Item -LiteralPath $target
  }
 }
}
$writersStopped=$false
$rollbackNeeded=$false
try {
 if ((Query 'SELECT VERSION()') -ne '4.0.17-nt') {throw 'Expected the bundled native MySQL.'}
 Write-Host ('Staff character: '+(Query "SELECT name FROM cq.cq_user WHERE account_id=3"))
 foreach ($process in @(Get-Process Conquer -ErrorAction SilentlyContinue)) {if ($process.Path -eq (Join-Path $config.clientDirectory 'Conquer.exe')) {Stop-Process -Id $process.Id}}
 Start-Sleep -Seconds 7
 $writersStopped=$true
 foreach ($entry in @(@('NpcServer','NpcServer.exe'),@('MsgServer','MsgServer.exe'))) {
  foreach ($process in @(Get-Process $entry[0] -ErrorAction SilentlyContinue)) {if ($process.Path -eq (Join-Path $gameRoot $entry[1])) {Stop-Process -Id $process.Id}}
 }
 $runtime.gameReady=$false
 $runtime | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $root 'native-runtime.json')
 foreach ($table in $patchTables) {
  $dump=Start-Process (Join-Path $root 'server\MYSQL\bin\mysqldump.exe') -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--quote-names',('--result-file='+(Join-Path $backup ($table+'.sql'))),'cq',$table) -Wait -PassThru -WindowStyle Hidden
  if ($dump.ExitCode -ne 0 -or (Get-Item (Join-Path $backup ($table+'.sql'))).Length -lt 128) {throw 'Exact table backup failed.'}
 }
 foreach ($resource in $manifest.resources) {Copy-Item -LiteralPath (Join-Path $gameRoot ('ini\'+$resource.name)) -Destination (Join-Path $backup $resource.name)}
 foreach ($asset in $mapAssets) {if ($asset.beforeSha256) {$destination=Join-Path $backup ('assets/'+$asset.path);New-Item -ItemType Directory -Force (Split-Path $destination) | Out-Null;Copy-Item -LiteralPath (Join-Path $gameRoot $asset.path) -Destination $destination}}
 Sql-File (Join-Path $patch 'preconditions.sql') 'before'
 Check-Results 'before'
 try {
  $rollbackNeeded=$true
  Sql-File (Join-Path $patch 'patch.sql') 'apply'
  Sql-File (Join-Path $patch 'postconditions.sql') 'after'
  Check-Results 'after'
  foreach ($resource in $manifest.resources) {Copy-Item -LiteralPath (Join-Path $patch $resource.name) -Destination (Join-Path $gameRoot ('ini\'+$resource.name))}
  foreach ($asset in $mapAssets) {$target=Join-Path $gameRoot $asset.path;New-Item -ItemType Directory -Force (Split-Path $target) | Out-Null;Copy-Item -LiteralPath (Join-Path $patch ('assets/'+$asset.path)) -Destination $target -Force;if ((Hash $target) -ne $asset.afterSha256) {throw 'Installed map asset failed read-back verification.'}}
 } catch {
  # MyISAM is not transactional: restore full exact tables while both writers remain stopped.
  foreach ($table in $patchTables) {Sql-File (Join-Path $backup ($table+'.sql')) ('restore-'+$table)}
  foreach ($resource in $manifest.resources) {Copy-Item -LiteralPath (Join-Path $backup $resource.name) -Destination (Join-Path $gameRoot ('ini\'+$resource.name))}
  Restore-MapAssets
  $rollbackNeeded=$false
  throw
 }
 $path=Join-Path $gameRoot 'config.ini';$encoding=[Text.Encoding]::GetEncoding(28591)
 $text=$encoding.GetString([IO.File]::ReadAllBytes($path))
 if ([regex]::Matches($text,'(?m)^GAMESERVER_IP\s*=').Count -ne 1) {throw 'Unexpected NPC endpoint configuration.'}
 $text=[regex]::Replace($text,'(?m)^(GAMESERVER_IP\s*=)[^\r\n]*',{param($match) $match.Groups[1].Value+'127.0.0.1'})
 [IO.File]::WriteAllBytes($path,$encoding.GetBytes($text))
 $runtime.processes=@($runtime.processes | Where-Object {$_.name -notin @('game','npc')})
 foreach ($entry in @(@('game','MsgServer.exe'),@('npc','NpcServer.exe'))) {
  $process=Start-Process (Join-Path $gameRoot $entry[1]) -WorkingDirectory $gameRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $patch ($entry[0]+'.log')) -RedirectStandardError (Join-Path $patch ($entry[0]+'-error.log'))
  $runtime.processes+=@{name=$entry[0];pid=$process.Id;path=(Join-Path $gameRoot $entry[1]);startUtc=$process.StartTime.ToUniversalTime().ToString('o')}
  Start-Sleep -Seconds 5
  if ($process.HasExited) {throw ('Native '+$entry[0]+' exited during restart.')}
 }
 $runtime.gameReady=$true
 $runtime | Add-Member -NotePropertyName englishPatch -NotePropertyValue $patch -Force
 $runtime | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $root 'native-runtime.json')
 if (Test-Path (Join-Path $root 'native-lab-settings.json')) {& (Join-Path $root 'guest-native-settings.ps1')}
 $writersStopped=$false
 @{schema=1;applied=$true;rows=$manifest.rows;checks=$manifest.checks;character=(Query 'SELECT name FROM cq.cq_user WHERE account_id=3');backup=$backup;locale=(Get-WinSystemLocale).Name} | ConvertTo-Json | Set-Content (Join-Path $patch 'result.json')
 Write-Host ('English applied: '+$manifest.rows+' rows, '+$manifest.checks+' exact SQL checks passed before and after.')
 Write-Host ('Character: '+(Query 'SELECT name FROM cq.cq_user WHERE account_id=3')+'; login admin / admin.')
 Write-Host ('Backup: '+$backup)
 Write-Host 'Native game/NPC restarted. Launch the existing Rust reference hook to re-login.'
 $rollbackNeeded=$false
} catch {
 $failure=$_
 if ($rollbackNeeded) {
  $writersStopped=$true
  foreach ($entry in @(@('NpcServer','NpcServer.exe'),@('MsgServer','MsgServer.exe'))) {foreach ($p in @(Get-Process $entry[0] -ErrorAction SilentlyContinue)) {if ($p.Path -eq (Join-Path $gameRoot $entry[1])) {Stop-Process -Id $p.Id}}}
  foreach ($table in $patchTables) {Sql-File (Join-Path $backup ($table+'.sql')) ('restart-rollback-'+$table)}
  foreach ($resource in $manifest.resources) {Copy-Item -LiteralPath (Join-Path $backup $resource.name) -Destination (Join-Path $gameRoot ('ini\'+$resource.name)) -Force}
  Restore-MapAssets
 }
 Write-Host ('ERROR: '+$failure.Exception.Message);throw $failure
} finally {
 try {
  if ($writersStopped) {
   # A failed backup/precondition must not leave a previously running lab stopped.
   $runtime.gameReady=$false
   $runtime.processes=@($runtime.processes | Where-Object {$_.name -notin @('game','npc')})
   foreach ($entry in @(@('game','MsgServer.exe'),@('npc','NpcServer.exe'))) {
    $exe=Join-Path $gameRoot $entry[1]
    $alive=@(Get-Process ($entry[1].Replace('.exe','')) -ErrorAction SilentlyContinue | Where-Object {$_.Path -eq $exe})
    if ($alive.Count -gt 1) {throw 'Duplicate prepared native writer; inspect recovery logs.'}
    if ($alive.Count -eq 1) {$process=$alive[0]} else {
     $process=Start-Process $exe -WorkingDirectory $gameRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $patch ($entry[0]+'-recovery.log')) -RedirectStandardError (Join-Path $patch ($entry[0]+'-recovery-error.log'))
     Start-Sleep -Seconds 5
     if ($process.HasExited) {throw 'Prepared native writer recovery failed.'}
    }
    $runtime.processes+=@{name=$entry[0];pid=$process.Id;path=$exe;startUtc=$process.StartTime.ToUniversalTime().ToString('o')}
    $runtime | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $root 'native-runtime.json')
   }
   $runtime.gameReady=$true
   $runtime | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $root 'native-runtime.json')
   if (Test-Path (Join-Path $root 'native-lab-settings.json')) {& (Join-Path $root 'guest-native-settings.ps1')}
   Write-Host 'Prepared native writers recovered; inspect the retained patch error before retrying.'
  }
 } finally {Stop-Transcript | Out-Null}
}
