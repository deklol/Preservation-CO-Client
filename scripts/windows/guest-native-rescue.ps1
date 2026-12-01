# Owner-authorized move of the existing PM fixture, preserving its other state.
[CmdletBinding()]param()
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
$runtime=Get-Content (Join-Path $root 'native-runtime.json') -Raw | ConvertFrom-Json
if ([uint32]$runtime.accountId -ne 3 -or -not $runtime.gameReady) {throw 'Expected the ready native admin fixture.'}
$backup=Join-Path $root ('rescue-'+[Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $backup | Out-Null
Start-Transcript (Join-Path $backup 'rescue.log') | Out-Null
try {
 $mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
 function Query([string]$Sql) {
  $result=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
  if ($LASTEXITCODE -ne 0) {throw 'Native rescue query failed.'}
  return ($result -join "`n").Trim()
 }
 if ((Query 'SELECT VERSION()') -ne '4.0.17-nt') {throw 'Unexpected native database.'}
 $id=[uint32](Query "SELECT id FROM cq.cq_user WHERE account_id=3 AND HEX(name)='546573745B504D5D'")
 if ($id -ne 4983955) {throw 'Expected the existing Test[PM] character.'}
 foreach ($process in @(Get-Process Conquer -ErrorAction SilentlyContinue)) {if ($process.Path -eq (Join-Path $config.clientDirectory 'Conquer.exe')) {Stop-Process -Id $process.Id}}
 Start-Sleep -Seconds 7
 $dump=Join-Path $backup 'character-before.sql'
 $saved=Start-Process (Join-Path $root 'server\MYSQL\bin\mysqldump.exe') -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--no-create-info',('--where=id='+$id),('--result-file='+$dump),'cq','cq_user') -Wait -PassThru -WindowStyle Hidden
 if ($saved.ExitCode -ne 0 -or (Get-Item $dump).Length -lt 128) {throw 'Exact character backup failed.'}
 $before=Query ('SELECT id,recordmap_id,recordx,recordy,level,money,pk FROM cq.cq_user WHERE id='+$id)
 & (Join-Path $root 'guest-native-settings.ps1') -DisablePunishment
 [void](Query "UPDATE cq.cq_user SET recordmap_id=1002,recordx=430,recordy=380 WHERE id=$id AND account_id=3 AND HEX(name)='546573745B504D5D'")
 if ((Query "SELECT COUNT(*) FROM cq.cq_user WHERE id=$id AND recordmap_id=1002 AND recordx=430 AND recordy=380") -ne '1') {throw 'Twin City move verification failed.'}
 $after=Query ('SELECT id,recordmap_id,recordx,recordy,level,money,pk FROM cq.cq_user WHERE id='+$id)
 @{schema=1;characterId=$id;name='Test[PM]';before=$before;after=$after;punishmentDisabled=$true;backup=$dump} | ConvertTo-Json | Set-Content (Join-Path $backup 'result.json')
 Write-Host 'Test[PM] saved in Twin City: map 1002, coordinates 430,380.'
 Write-Host ('Verified before: '+$before)
 Write-Host ('Verified after:  '+$after)
 Write-Host ('Exact row backup: '+$dump)
 Write-Host 'Log in again using admin / admin. Other character attributes were preserved.'
} finally {Stop-Transcript | Out-Null}
