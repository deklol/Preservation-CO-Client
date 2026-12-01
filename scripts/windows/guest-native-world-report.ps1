# Read-only spawn/service diagnostics in the prepared native guest.
[CmdletBinding()]param([ValidateRange(0,2)][int]$Page=0)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
$mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
function Query([string]$Sql) {
 $result=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
 if ($LASTEXITCODE -ne 0) {throw 'World diagnostic SQL failed.'}
 return ($result -join '; ')
}
Clear-Host
Write-Host 'READ-ONLY NATIVE WORLD DIAGNOSTICS'
if ($Page -eq 2) {
 $failure=Join-Path $root 'snapshot-export-failure.json'
 if (Test-Path $failure) {Write-Host 'EXPORT FAILURE';Get-Content $failure | ForEach-Object {Write-Host $_}}
 $file=Join-Path $root 'snapshot-export.log'
 if (Test-Path $file) {Get-Content $file -Tail 8 | ForEach-Object {Write-Host $_}} else {Write-Host 'No export transcript exists.'}
 Write-Host 'DESKTOP STARTUP'
 Get-Content (Join-Path $root 'desktop-server.log') -Tail 18 -ErrorAction SilentlyContinue | ForEach-Object {Write-Host $_}
 foreach ($p in @(Get-Process MsgServer,NpcServer,mysqld-nt,legacy-account -ErrorAction SilentlyContinue)) {Write-Host ($p.ProcessName+' pid='+$p.Id)}
} elseif ($Page -eq 0) {
 Write-Host ('Account id/name/VIP: '+(Query "SELECT id,name,VIP FROM cq.account WHERE id=3"))
 Write-Host ('Monsters/generators: '+(Query 'SELECT COUNT(*) FROM cq.cq_monstertype')+'/'+(Query 'SELECT COUNT(*) FROM cq.cq_generator'))
 Write-Host ('Broken type references: '+(Query 'SELECT COUNT(*) FROM cq.cq_generator g LEFT JOIN cq.cq_monstertype m ON m.id=g.npctype WHERE m.id IS NULL'))
 Write-Host ('Twin City generators/max population: '+(Query 'SELECT COUNT(*),SUM(maxnpc) FROM cq.cq_generator WHERE mapid=1002'))
 Write-Host ('Player map/x/y: '+(Query 'SELECT recordmap_id,recordx,recordy FROM cq.cq_user WHERE id=4983955'))
 foreach ($p in @(Get-Process MsgServer,NpcServer,legacy-account,mysqld-nt -ErrorAction SilentlyContinue)) {
  Write-Host ($p.ProcessName+' pid='+$p.Id+' started='+$p.StartTime.ToString('s'))
  foreach ($c in @(Get-NetTCPConnection -OwningProcess $p.Id -ErrorAction SilentlyContinue | Where-Object {$_.State -in @('Listen','Established')} | Select-Object -First 5)) {Write-Host ('  '+$c.LocalAddress+':'+$c.LocalPort+' -> '+$c.RemoteAddress+':'+$c.RemotePort+' '+$c.State)}
 }
 foreach ($line in (Get-Content (Join-Path $root 'server\GameServer\config.ini'))) {if ($line -match '^(GAMESERVER_IP|GAMESERVER_PORT|MaxNpcPerTimer)=') {Write-Host $line}}
} else {
 $files=@(Get-ChildItem (Join-Path $root 'server\GameServer') -Recurse -File | Where-Object {$_.Extension -in @('.log','.txt') -and $_.FullName -match '(?i)npc|syslog|error' -and $_.Length -gt 0 -and $_.Length -lt 2097152} | Sort-Object LastWriteTime -Descending | Select-Object -First 3)
 $files+=@(Get-Item (Join-Path $root 'npc.log'),(Join-Path $root 'npc-error.log') -ErrorAction SilentlyContinue | Where-Object Length -gt 0)
 foreach ($file in $files) {
  Write-Host ('LOG '+$file.FullName.Substring($root.Length+1))
  foreach ($line in @(Get-Content -LiteralPath $file.FullName -Tail 5)) {if ($line -notmatch '(?i)password|passwd') {Write-Host $line.Substring(0,[Math]::Min(160,$line.Length))}}
 }
}
