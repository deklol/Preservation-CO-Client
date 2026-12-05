# Installs optional native grant actions; never grants/equips items or alters a player.
[CmdletBinding()]param()
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
$runtime=Get-Content (Join-Path $root 'native-runtime.json') -Raw | ConvertFrom-Json
if ([uint32]$runtime.accountId -ne 3 -or -not $runtime.gameReady) {throw 'Expected the ready native admin fixture.'}
$mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
function Query([string]$Sql) {
 $result=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
 if ($LASTEXITCODE -ne 0) {throw 'Native equipment query failed.'}
 return ($result -join "`n").Trim()
}
if ((Query 'SELECT VERSION()') -ne '4.0.17-nt' -or (Query "SELECT COUNT(*) FROM cq.cq_user WHERE id=4983955 AND account_id=3 AND HEX(name)='546573745B504D5D'") -ne '1') {throw 'Native database or character identity mismatch.'}
$path=Join-Path $root 'admin-equipment.sql'
if ((Get-Item $path).Length -gt 32768) {throw 'Unexpected grant SQL size.'}
$rows=@()
foreach ($line in [IO.File]::ReadAllLines($path)) {
 if ($line.StartsWith('--') -or -not $line.Trim()) {continue}
 if ($line -notmatch "^INSERT IGNORE INTO cq\.cq_action \(id,id_next,id_nextfail,type,data,param\) VALUES \(([0-9]+),0,0,501,([0-9]+),'(0 0 0 (13|3) \4 0 0 12 7 255 0 3)'\);$") {throw 'Unexpected grant SQL statement.'}
 $action=[uint32]$Matches[1];$item=[uint32]$Matches[2];$param=$Matches[3];$gem=[uint32]$Matches[4]
 $expected=1900000000+[Math]::Floor($item/1000)*2
 if ($gem -eq 3) {$expected++}
 if ($action -ne $expected -or $item % 10 -ne 9 -or $item -lt 110000 -or $item -gt 900999) {throw 'Unexpected item/action mapping.'}
 if (@($rows | Where-Object id -eq $action).Count) {throw 'Duplicate grant action.'}
 $hex=([BitConverter]::ToString([Text.Encoding]::ASCII.GetBytes($param))).Replace('-','')
 $rows+=@{id=$action;item=$item;hex=$hex;param=$param}
}
if ($rows.Count -lt 20 -or $rows.Count -gt 150) {throw 'Unexpected equipment catalog size.'}
$idList=($rows | ForEach-Object {$_.id}) -join ','
if ((Query ('SELECT COUNT(*) FROM cq.cq_action WHERE id_next IN ('+$idList+') OR id_nextfail IN ('+$idList+')')) -ne '0') {throw 'An existing action links to reserved grant IDs.'}
$checks=New-Object Text.StringBuilder
foreach ($row in $rows) {
 [void]$checks.AppendLine(('SELECT COUNT(*) FROM cq.cq_itemtype WHERE id='+$row.item+';'))
 [void]$checks.AppendLine(("SELECT COUNT(*) FROM cq.cq_action WHERE id="+$row.id+" AND (id_next<>0 OR id_nextfail<>0 OR type<>501 OR data<>"+$row.item+" OR HEX(param)<>'"+$row.hex+"');"))
}
$values=(Query $checks.ToString()).Split("`n")
if ($values.Count -ne $rows.Count*2) {throw 'Missing equipment preconditions.'}
for ($i=0;$i -lt $values.Count;$i+=2) {if ($values[$i].Trim() -ne '1' -or $values[$i+1].Trim() -ne '0') {throw 'Missing native item or conflicting grant action ID.'}}
$backup=Join-Path $root ('equipment-'+[Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $backup | Out-Null
$dump=Join-Path $backup 'actions-before.sql'
$saved=Start-Process (Join-Path $root 'server\MYSQL\bin\mysqldump.exe') -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--no-create-info','--where="id>=1900000000 AND id<1900002000"',('--result-file='+$dump),'cq','cq_action') -Wait -PassThru -WindowStyle Hidden
if ($saved.ExitCode -ne 0 -or -not (Test-Path $dump)) {throw 'Grant action backup failed.'}
$applied=Start-Process $mysql -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--batch','--skip-column-names') -RedirectStandardInput $path -RedirectStandardOutput (Join-Path $backup 'apply.log') -RedirectStandardError (Join-Path $backup 'error.log') -Wait -PassThru -WindowStyle Hidden
if ($applied.ExitCode -ne 0) {throw 'Grant action installation failed.'}
$checks=New-Object Text.StringBuilder
foreach ($row in $rows) {[void]$checks.AppendLine(("SELECT COUNT(*) FROM cq.cq_action WHERE id="+$row.id+" AND id_next=0 AND id_nextfail=0 AND type=501 AND data="+$row.item+" AND HEX(param)='"+$row.hex+"';"))}
$values=(Query $checks.ToString()).Split("`n")
if ($values.Count -ne $rows.Count -or @($values | Where-Object {$_.Trim() -ne '1'}).Count) {throw 'Grant action read-back failed.'}
@{schema=1;count=$rows.Count;itemsGranted=0;backup=$dump;actions=$rows} | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $backup 'result.json')
Write-Host ('Verified '+$rows.Count+' native equipment grant actions. No items were granted.')
Write-Host 'As Test[PM], run /reloadaction 0 once, then use the /action commands in docs/server-catalog.md.'
Write-Host ('Action backup: '+$dump)
