# Offline, single-character maintenance in the explicitly prepared guest lab.
[CmdletBinding()]param([ValidateSet('GM','PM')][string]$Role='GM')
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest directory required.'}
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
$runtime=Get-Content (Join-Path $root 'native-runtime.json') -Raw | ConvertFrom-Json
if (-not $runtime.accountReady -or -not $runtime.gameReady -or $config.clientDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\5065-[a-f0-9]{12}\\client$') {throw 'Expected ready native reference lab.'}
$directory=Join-Path $root ('maintenance-'+[Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $directory | Out-Null
Start-Transcript (Join-Path $directory 'maintenance.log') | Out-Null
try {
 $mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
 function Query([string]$Sql) {
  $lines=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
  if ($LASTEXITCODE -ne 0) {throw 'Native maintenance query failed.'}
  return ($lines -join "`n").Trim()
 }
 if ((Query 'SELECT VERSION()') -ne '4.0.17-nt') {throw 'Unexpected native MySQL identity.'}
 $account=[uint32](Query "SELECT id FROM cq.account WHERE name='admin'")
 if ($account -ne [uint32]$runtime.accountId -or $account -eq 0) {throw 'Requested admin fixture identity mismatch.'}
 $name='Test['+$Role+']'
 $hex=([BitConverter]::ToString([Text.Encoding]::ASCII.GetBytes($name))).Replace('-','')
 $id=[uint32](Query "SELECT id FROM cq.cq_user WHERE account_id=$account AND HEX(name) IN ('54657374','546573745B474D5D','546573745B504D5D')")
 if ($id -eq 0) {throw 'Expected exactly the requested Test character on admin.'}
 if ((Query "SELECT COUNT(*) FROM cq.cq_user WHERE HEX(name)='$hex' AND id<>$id") -ne '0') {throw 'Requested staff name is already in use.'}
 # Disconnect only this prepared original client, allowing server logout/save.
 foreach ($process in @(Get-Process Conquer -ErrorAction SilentlyContinue)) {
  if ($process.Path -eq (Join-Path $config.clientDirectory 'Conquer.exe')) {Stop-Process -Id $process.Id}
 }
 Start-Sleep -Seconds 7
 $dump=Join-Path $directory 'character-before.sql'
 $backup=Start-Process (Join-Path $root 'server\MYSQL\bin\mysqldump.exe') -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--no-create-info',('--where=id='+$id),('--result-file='+$dump),'cq','cq_user') -Wait -PassThru -WindowStyle Hidden
 if ($backup.ExitCode -ne 0 -or -not (Test-Path $dump) -or (Get-Item $dump).Length -lt 128) {throw 'Cannot preserve exact character row; rename cancelled.'}
 $before=Query "SELECT id,account_id,HEX(name),level,money FROM cq.cq_user WHERE id=$id"
 [void](Query "UPDATE cq.cq_user SET name=0x$hex WHERE id=$id AND account_id=$account AND HEX(name) IN ('54657374','546573745B474D5D','546573745B504D5D')")
 if ((Query "SELECT COUNT(*) FROM cq.cq_user WHERE id=$id AND account_id=$account AND HEX(name)='$hex'") -ne '1') {throw 'Staff character rename verification failed.'}
 $after=Query "SELECT id,account_id,HEX(name),level,money FROM cq.cq_user WHERE id=$id"
 @{schema=1;characterId=$id;accountId=$account;before=$before;after=$after;name=$name;role=$Role;staffRuntimeVerified=$false;backup=$dump} | ConvertTo-Json | Set-Content (Join-Path $directory 'rename.json')
 $runtime | Add-Member -NotePropertyName characterName -NotePropertyValue $name -Force
 $runtime | Add-Member -NotePropertyName pmVerified -NotePropertyValue $false -Force
 $runtime.gmVerified=$false
 $runtime | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $root 'native-runtime.json')
 $directory | Set-Content (Join-Path $root 'last-maintenance.txt')
 Write-Host ('Renamed admin character ID '+$id+' to '+$name+'. Account/password remain admin/admin.')
 Write-Host ('Exact SQL row backup: '+$dump)
 Write-Host ($Role+' access needs a live command check after re-login.')
 Write-Host 'Stored non-ASCII NPC examples (CP936 decoded):'
 $sample=Query "SELECT id,HEX(name) FROM cq.cq_npc WHERE name REGEXP '[^ -~]' LIMIT 5"
 foreach ($line in ($sample -split "`n")) {
  $parts=$line -split "`t"; if ($parts.Count -ne 2) {continue}
  $bytes=New-Object byte[] ($parts[1].Length/2)
  for ($index=0;$index -lt $bytes.Length;$index++) {$bytes[$index]=[Convert]::ToByte($parts[1].Substring($index*2,2),16)}
  Write-Host ($parts[0]+': '+[Text.Encoding]::GetEncoding(936).GetString($bytes))
 }
} finally {Stop-Transcript | Out-Null}
