# Offline maintenance of the explicitly requested Test[PM] lab character.
[CmdletBinding()]param([switch]$Apply)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
$runtime=Get-Content (Join-Path $root 'native-runtime.json') -Raw | ConvertFrom-Json
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
if ([uint32]$runtime.accountId -ne 3 -or -not $runtime.gameReady) {throw 'Expected ready native admin fixture.'}
$mysql=Join-Path $root 'server\MYSQL\bin\mysql.exe'
function Query([string]$Sql) {
 $lines=& $mysql --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names ('--execute='+$Sql)
 if ($LASTEXITCODE -ne 0) {throw 'Native progression query failed.'}
 return ($lines -join "`n").Trim()
}
if ((Query 'SELECT VERSION()') -ne '4.0.17-nt' -or (Query "SELECT COUNT(*) FROM cq.cq_user WHERE id=4983955 AND account_id=3 AND HEX(name)='546573745B504D5D'") -ne '1') {throw 'Native database or character identity mismatch.'}
$columns='id,level,profession,metempsychosis,strength,Speed,health,soul,additional_point,emoney,chk_sum,exp,auto_allot,life,mana'
if (-not $Apply) {
 Write-Host ('Fields: '+$columns)
 Write-Host (Query ('SELECT '+$columns+' FROM cq.cq_user WHERE id=4983955'))
 Write-Host 'Native point allotment: profession,level,force,Speed,health,soul'
 Write-Host (Query 'SELECT p.profession,p.level,p.force,p.Speed,p.health,p.soul FROM cq.cq_point_allot p WHERE p.level IN (1,120,130) ORDER BY p.profession,p.level')
 Write-Host 'Native CP/checksum examples: id,emoney,chk_sum'
 Write-Host (Query 'SELECT id,emoney,chk_sum FROM cq.cq_user WHERE emoney>0 LIMIT 5')
 return
}
if ($config.clientDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\5065-[a-f0-9]{12}\\client$') {throw 'Prepared client identity mismatch.'}
foreach ($process in @(Get-Process Conquer -ErrorAction SilentlyContinue)) {if ($process.Path -eq (Join-Path $config.clientDirectory 'Conquer.exe')) {Stop-Process -Id $process.Id}}
Start-Sleep -Seconds 7
$before=Query ('SELECT '+$columns+' FROM cq.cq_user WHERE id=4983955')
$fields=$before.Split("`t")
if ([uint32]$fields[2] -ne 10 -or [uint32]$fields[3] -ne 0) {throw 'This request was prepared for the existing first-life InternTrojan; class/rebirth changed.'}
$base=(Query 'SELECT p.force,p.Speed,p.health,p.soul FROM cq.cq_point_allot p WHERE p.profession=1 AND p.level=120').Split("`t")
if ($base.Count -ne 4) {throw 'Expected one native Trojan level-120 allocation.'}
Write-Host ('Native Trojan level-120 allocation: '+($base -join ','))
# Verify the matching original client/server table independently; a current
# database allocation is recorded for comparison, not used to guess the repair.
$bytes=[IO.File]::ReadAllBytes((Join-Path $root 'server\GameServer\ini\AutoAllot.dat'))
$sha=[Security.Cryptography.SHA256]::Create()
try {$digest=([BitConverter]::ToString($sha.ComputeHash($bytes))).Replace('-','').ToLowerInvariant()} finally {$sha.Dispose()}
if ($digest -ne '7ae286139f9cd927e1178dd7ab998e08ec391a0fa0b828a67b89fc2a5d875d80' -or $bytes.Length -ne 17324 -or [BitConverter]::ToUInt32($bytes,0) -ne 9 -or [BitConverter]::ToUInt32($bytes,4) -ne 120 -or [BitConverter]::ToUInt32($bytes,8) -ne 1) {throw 'Original fixed-stat table identity mismatch.'}
$offset=8+9*4+119*16
$stats=@(0..3 | ForEach-Object {[BitConverter]::ToUInt32($bytes,$offset+$_*4)})
if (($stats -join ',') -ne '185,72,110,0') {throw 'Unexpected original level-120 Trojan stats.'}
$unspent=3*(130-120)
function Checksum([uint32]$Account,[uint32]$Cps) {
 # MsgServer 0x4560a5; loader 0x456102 validates via 0x4560e1.
 $constants=@([uint32]0x1c32094,[uint32]0x2f93c2,[uint32]0x9234d5)
 return [uint32](([uint32]$constants[$Cps % 3]+$Account) -bxor $Cps)
}
foreach ($line in (Query 'SELECT account_id,emoney,chk_sum FROM cq.cq_user WHERE emoney>0 LIMIT 20').Split("`n")) {
 if (-not $line) {continue}
 $sample=$line.Split("`t")
 if ($sample.Count -ne 3 -or (Checksum ([uint32]$sample[0]) ([uint32]$sample[1])) -ne [uint32]$sample[2]) {throw 'Native CP checksum does not match the live database reference.'}
}
$checksum=Checksum 3 5000000
if ($checksum -ne 14581656) {throw 'CP checksum regression.'}
$backup=Join-Path $root ('progress-'+[Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $backup | Out-Null
$dump=Join-Path $backup 'character-before.sql'
$saved=Start-Process (Join-Path $root 'server\MYSQL\bin\mysqldump.exe') -ArgumentList @('--no-defaults','--host=127.0.0.1','--user=root','--no-create-info','--where=id=4983955',('--result-file='+$dump),'cq','cq_user') -Wait -PassThru -WindowStyle Hidden
if ($saved.ExitCode -ne 0 -or (Get-Item $dump).Length -lt 128) {throw 'Exact character backup failed.'}
$oldLevel=[uint32]$fields[1];$oldCps=[uint32]$fields[9]
[void](Query "UPDATE cq.cq_user SET emoney=5000000,chk_sum=$checksum,level=130,exp=0,strength=185,Speed=72,health=110,soul=0,additional_point=$unspent,auto_allot=0 WHERE id=4983955 AND account_id=3 AND HEX(name)='546573745B504D5D' AND profession=10 AND metempsychosis=0 AND level=$oldLevel AND emoney=$oldCps")
if ((Query "SELECT COUNT(*) FROM cq.cq_user WHERE id=4983955 AND account_id=3 AND emoney=5000000 AND chk_sum=$checksum AND level=130 AND exp=0 AND strength=185 AND Speed=72 AND health=110 AND soul=0 AND additional_point=30 AND auto_allot=0 AND profession=10 AND metempsychosis=0") -ne '1') {throw 'Character CP/level/stat read-back failed.'}
$after=Query ('SELECT '+$columns+' FROM cq.cq_user WHERE id=4983955')
@{schema=1;characterId=4983955;accountId=3;before=$before;after=$after;cps=5000000;level=130;fixedStats=$stats;nativeAllocation=$base;freePoints=$unspent;checksum=$checksum;autoAllotSha256=$digest;backup=$dump} | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $backup 'result.json')
Write-Host 'VERIFIED Test[PM]: 5,000,000 CPs; level 130; zero level EXP.'
Write-Host 'Strength 185; Agility 72; Vitality 110; Spirit 0; FREE POINTS 30.'
Write-Host ('CP checksum '+$checksum+' matches the native login formula. Class and rebirth preserved.')
Write-Host ('Before: '+$before)
Write-Host ('After:  '+$after)
Write-Host ('Exact row backup: '+$dump)
Write-Host 'Log back in using admin / admin.'
