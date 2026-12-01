# Read-only database/log investigation in the prepared reference guest.
[CmdletBinding()]param([ValidateRange(0,5)][int]$Page=0)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest directory required.'}
$runtime=Get-Content (Join-Path $root 'native-runtime.json') -Raw | ConvertFrom-Json
$mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
function Query([string]$Sql) {
 $value=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
 if ($LASTEXITCODE -ne 0) {throw 'Read-only native report query failed.'}
 return @($value)
}
if ((Query 'SELECT VERSION()') -ne '4.0.17-nt' -or [uint32]$runtime.accountId -ne 3) {throw 'Expected the native admin fixture.'}
if ($Page -in @(4,5)) {
 Clear-Host
 Write-Host 'REVIEWED NATIVE PATCH: READ-ONLY SQL VERIFICATION'
 $transfer=Get-Content (Join-Path $root 'active-english.json') -Raw | ConvertFrom-Json
 $patch=$transfer.patchDirectory
 if ($patch -notmatch ('^'+[regex]::Escape($root)+'\\english-[a-f0-9]{32}$')) {throw 'Unexpected staged patch path.'}
 $manifest=Get-Content (Join-Path $patch 'manifest.json') -Raw | ConvertFrom-Json
 $resultPath=Join-Path $patch 'result.json'
 Write-Host ('Application result exists: '+(Test-Path $resultPath)+'; expected checks: '+$manifest.checks)
 if (Test-Path $resultPath) {$result=Get-Content $resultPath -Raw | ConvertFrom-Json;Write-Host ('Applied='+$result.applied+'; rows='+$result.rows+'; checks='+$result.checks)}
 $post=Join-Path $patch 'postconditions.sql'
 $lines=Get-Content $post
 $allowed=if ($Page -eq 5) {'^SELECT COUNT\(\*\) FROM cq_(npc|user) WHERE [^;]+;$'} else {'^SELECT COUNT\(\*\) FROM cq_(monstertype|action) WHERE [^;]+;$'}
 if ($Page -eq 5 -and $manifest.patchKind -ne 'market-npc-placement') {throw 'Expected the reviewed Market patch.'}
 if ($lines[0] -ne 'USE cq;' -or @($lines | Select-Object -Skip 1 | Where-Object {$_ -notmatch $allowed}).Count) {throw 'Expected read-only reviewed postconditions.'}
 $output=Join-Path $root ('monster-report-'+[Guid]::NewGuid().ToString('N')+'.txt')
 $process=Start-Process $mysql -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--batch','--skip-column-names') -RedirectStandardInput $post -RedirectStandardOutput $output -RedirectStandardError ($output+'.error') -WindowStyle Hidden -Wait -PassThru
 if ($process.ExitCode -ne 0) {throw 'Monster postcondition read-back failed.'}
 $values=@(Get-Content $output)
 $ok=$values.Count -eq [int]$manifest.checks -and @($values | Where-Object {$_ -ne '1'}).Count -eq 0
 Write-Host ('All current postconditions match: '+$ok+' ('+$values.Count+')')
 foreach ($name in @('game','npc')) {$record=@($runtime.processes | Where-Object name -eq $name);$alive=$false;if ($record.Count -eq 1) {$p=Get-Process -Id $record[0].pid -ErrorAction SilentlyContinue;if ($p -and $p.Path -eq $record[0].path) {$alive=$true}};Write-Host ($name+' process alive: '+$alive)}
 Write-Host ('Fixture id,level,CPs,free points: '+((Query 'SELECT id,level,emoney,additional_point FROM cq.cq_user WHERE account_id=3') -join '; '))
 Write-Host ('Current character items: '+(Query 'SELECT COUNT(*) FROM cq.cq_item WHERE player_id=4983955'))
 Write-Host ('Inventory MoonBoxes (721020): '+(Query 'SELECT COUNT(*) FROM cq.cq_item WHERE player_id=4983955 AND owner_id=4983955 AND position=0 AND type=721020'))
 Write-Host ('Punishment disabled recorded: '+$runtime.punishmentDisabled)
 if ($Page -eq 5) {
  $assetMatches=$true
  foreach ($asset in @($manifest.assets | Where-Object {$_})) {
   if ($asset.path -notmatch '^map/(?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_.-]+$' -or @($asset.path.Split('/') | Where-Object {$_ -in @('.','..')}).Count) {throw 'Unexpected Market map report path.'}
   $file=Join-Path $root ('server/GameServer/'+$asset.path);$stream=[IO.File]::OpenRead($file);$hash=[Security.Cryptography.SHA256]::Create()
   try {$actual=([BitConverter]::ToString($hash.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$hash.Dispose()}
   if ($actual -ne $asset.afterSha256) {$assetMatches=$false}
  }
  Write-Host ('All Market map assets match: '+$assetMatches)
  $bytes=[IO.File]::ReadAllBytes((Join-Path $root 'server/GameServer/map/map/street.DMap'))
  Write-Host ('Installed Market dimensions: '+[BitConverter]::ToUInt32($bytes,268)+' x '+[BitConverter]::ToUInt32($bytes,272))
  Write-Host ('Current character map/x/y: '+((Query 'SELECT recordmap_id,recordx,recordy FROM cq.cq_user WHERE id=4983955') -join ' '))
  $ok=$ok -and $assetMatches
  Write-Host 'ID / name / map / x / y:'
  foreach ($line in (Query 'SELECT id,name,mapid,cellx,celly FROM cq.cq_npc WHERE id IN (35,41,44,45,47,50,141,941,10019,10062,10065,35016) ORDER BY id')) {Write-Host $line}
 } else {
  Write-Host 'ID / name / level:'
  foreach ($line in (Query 'SELECT id,name,level FROM cq.cq_monstertype WHERE id IN (1,2,3,4,5,6,7,8,9,10,18,19,20) ORDER BY id')) {Write-Host $line}
 }
 if (-not $ok) {throw 'Current native files/database do not match the reviewed patch.'}
 return
}
$fields=@('id','account_id','name','level','pk','recordmap_id','recordx','recordy','task_mask','time_of_life','last_login','last_logout','online_time','chk_sum')
$select=($fields | ForEach-Object {if ($_ -eq 'name') {'HEX(name)'} else {$_}}) -join ','
$lines=@(Query ('SELECT '+$select+' FROM cq.cq_user WHERE account_id=3'))
if ($lines.Count -ne 1) {throw 'Expected exactly one admin character.'}
$values=$lines[0] -split "`t"
$character=[ordered]@{}
for ($i=0;$i -lt $fields.Count;$i++) {$character[$fields[$i]]=$values[$i]}
$mapId=[uint32]$character.recordmap_id
$map=@(Query ('SELECT id,HEX(name),type FROM cq.cq_map WHERE id='+$mapId))
$game=Join-Path $root 'server\GameServer'
$verifyPath=Join-Path $game 'verify.dat'
$verifyData=@{exists=(Test-Path -LiteralPath $verifyPath);bytes=0;records=0}
if ($verifyData.exists) {$verifyData.bytes=(Get-Item -LiteralPath $verifyPath).Length;$verifyData.records=[Math]::Floor($verifyData.bytes/16)}
$logMatches=@();$inventory=@()
$chineseTerms=[regex]::Unescape('\u5916\u6302|\u4f5c\u5f0a|\u5929\u7262|\u76d1\u72f1|\u8df3\u8dc3|\u901f\u5ea6')
$punishmentTerms='cheat|jail|prison|arrest|'+$chineseTerms
$encoding=[Text.Encoding]::GetEncoding(936)
foreach ($folder in @('crimelog','gmlog','log','msglog','syslog','mysql_log')) {
 $directory=Join-Path $game $folder
 if (-not (Test-Path $directory)) {continue}
 foreach ($file in @(Get-ChildItem -LiteralPath $directory -Recurse -File | Sort-Object LastWriteTime -Descending | Select-Object -First 15)) {
  $relative=$file.FullName.Substring($game.Length+1)
  $inventory+=@{path=$relative;length=$file.Length;time=$file.LastWriteTimeUtc.ToString('o')}
  if ($file.Length -eq 0 -or $file.Length -gt 8388608) {continue}
  $stream=New-Object IO.FileStream($file.FullName,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::ReadWrite)
  try {$bytes=New-Object byte[] ([int]$stream.Length);$offset=0;while ($offset -lt $bytes.Length) {$read=$stream.Read($bytes,$offset,$bytes.Length-$offset);if ($read -eq 0) {break};$offset+=$read}} finally {$stream.Dispose()}
  foreach ($line in ($encoding.GetString($bytes) -split "`r?`n")) {
   if ($line -match ('Test|4983955|'+$punishmentTerms)) {
    if ($line -match '(?i)password|passwd|lock_key') {continue}
    $logMatches+=@{path=$relative;line=$line.Substring(0,[Math]::Min(1000,$line.Length))}
   }
  }
 }
}
$report=[ordered]@{schema=1;character=$character;map=$map;verifyData=$verifyData;matches=$logMatches;inventory=$inventory;recordedUtc=[DateTime]::UtcNow.ToString('o')}
$report | ConvertTo-Json -Depth 6 | Set-Content -Encoding UTF8 (Join-Path $root ('server-report-'+[Guid]::NewGuid().ToString('N')+'.json'))
Clear-Host
Write-Host 'NATIVE SERVER READ-ONLY PRISON REPORT'
if ($Page -eq 0) {
 foreach ($key in $character.Keys) {Write-Host ($key+' = '+$character[$key])}
 Write-Host ('Map id / name HEX / type: '+($map -join '; '))
 Write-Host ('verify.dat exists='+$verifyData.exists+'; bytes='+$verifyData.bytes+'; complete records='+$verifyData.records)
 Write-Host ('Matching log lines: '+$logMatches.Count+' in '+$inventory.Count+' inspected files')
 foreach ($entry in @($logMatches | Where-Object {$_.line -match $punishmentTerms} | Select-Object -Last 8)) {Write-Host ($entry.path+': '+$entry.line)}
} elseif ($Page -eq 1) {
 foreach ($entry in @($logMatches | Select-Object -Last 22)) {Write-Host ($entry.path+': '+$entry.line)}
} elseif ($Page -eq 2) {
 foreach ($entry in @($inventory | Sort-Object time -Descending | Select-Object -First 22)) {Write-Host ($entry.path+' | '+$entry.length+' | '+$entry.time)}
} else {
 foreach ($entry in @($logMatches | Where-Object {$_.path -like 'gmlog*' -or $_.path -like 'crimelog*'} | Select-Object -Last 22)) {Write-Host ($entry.path+': '+$entry.line)}
}
