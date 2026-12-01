# One-time requested account maintenance; never called by normal server startup.
[CmdletBinding()]param([switch]$Apply)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
$mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
function Query([string]$Sql) {
 $lines=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
 if ($LASTEXITCODE -ne 0) {throw 'Native VIP query failed.'}
 return ($lines -join "`n").Trim()
}
if ((Query 'SELECT VERSION()') -ne '4.0.17-nt' -or (Query "SELECT COUNT(*) FROM cq.cq_user WHERE id=4983955 AND account_id=3 AND HEX(name)='546573745B504D5D'") -ne '1' -or (Query "SELECT COUNT(*) FROM cq.account WHERE id=3 AND name='admin'") -ne '1') {throw 'Native database/account/character identity mismatch.'}
$before=Query "SELECT VIP FROM cq.account WHERE id=3 AND name='admin'"
if ($Apply) {
 $backup=Join-Path $root ('vip-'+[Guid]::NewGuid().ToString('N'))
 New-Item -ItemType Directory $backup | Out-Null
 $dump=Join-Path $backup 'account-before.sql'
 $saved=Start-Process (Join-Path $root 'server\MYSQL\bin\mysqldump.exe') -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--no-create-info','--where=id=3',('--result-file='+$dump),'cq','account') -Wait -PassThru -WindowStyle Hidden
 if ($saved.ExitCode -ne 0 -or (Get-Item $dump).Length -lt 128) {throw 'Account row backup failed.'}
 [void](Query "UPDATE cq.account SET VIP=6 WHERE id=3 AND name='admin'")
 if ((Query "SELECT VIP FROM cq.account WHERE id=3 AND name='admin'") -ne '6') {throw 'VIP database read-back failed.'}
 @{schema=1;accountId=3;characterId=4983955;before=$before;after=6;backup=$dump;utc=[DateTime]::UtcNow.ToString('o')} | ConvertTo-Json | Set-Content (Join-Path $backup 'result.json')
 Write-Host ('VERIFIED admin / Test[PM] account VIP=6. Previous='+$before+'. Backup='+$dump)
} else {Write-Host ('admin / Test[PM] account VIP='+$before)}
