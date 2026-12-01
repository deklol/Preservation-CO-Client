[CmdletBinding()]
param([ValidateSet('Build','Refresh','Prepare','Unpack','Promote')][string]$Action='Prepare',[string]$Snapshot,[string]$Patch,[string]$OutputDirectory,[string]$BaselineDirectory)
. (Join-Path $PSScriptRoot 'common.ps1')
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
$tool=Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe'
if ($Action -eq 'Promote') {
 if (-not $BaselineDirectory) {throw '-BaselineDirectory is required for Promote.'}
 $source=Resolve-ProjectPath $BaselineDirectory -MustExist
 & $tool promote-server-baseline $script:Repository $source
 if ($LASTEXITCODE -ne 0) {throw 'Verified baseline promotion failed.'};return
}
if ($Action -eq 'Prepare') {
 if (-not $OutputDirectory) {
  $identity=(Get-FileHash (Join-Path $script:Repository 'server/baseline/manifest.json') -Algorithm SHA256).Hash.ToLowerInvariant().Substring(0,12)
  $OutputDirectory='private-validation/server-lab/repo-baseline-'+$identity
 }
 $output=Resolve-ProjectPath $OutputDirectory
 New-Item -ItemType Directory -Force (Split-Path $output) | Out-Null
 & $tool prepare-server-lab $script:Repository $output
 if ($LASTEXITCODE -ne 0) {throw 'SQL runtime preparation failed.'};return
}
if (-not $Snapshot) {throw '-Snapshot is required.'}
$snapshot=Resolve-ProjectPath $Snapshot -MustExist
if ($Action -eq 'Unpack') {
 if (-not $OutputDirectory) {throw '-OutputDirectory is required for Unpack.'}
 $output=Resolve-ProjectPath $OutputDirectory
 & $tool unpack-vm-export $script:Repository $snapshot $output
 if ($LASTEXITCODE -ne 0) {throw 'Snapshot verification failed.'};return
}
if ($Action -eq 'Build' -and -not $Patch) {throw '-Patch is required for Build.'}
$patchPath=if ($Action -eq 'Build') {Resolve-ProjectPath $Patch -MustExist} else {''}
if ($Action -eq 'Refresh' -and -not $OutputDirectory) {throw '-OutputDirectory is required for Refresh; preserve the existing baseline.'}
if (-not $OutputDirectory) {$OutputDirectory='server/baseline'}
$output=Resolve-ProjectPath $OutputDirectory
if (Test-Path $output) {throw 'Preserve the existing SQL baseline; use a new output directory.'}
New-Item -ItemType Directory -Force (Split-Path $output) | Out-Null
$work=Join-Path $script:Repository ('private-validation/server-baseline/build-'+[Guid]::NewGuid().ToString('N'))
foreach ($name in @('patched','roundtrip','roundtrip-input')) {New-Item -ItemType Directory -Force (Join-Path $work $name) | Out-Null}
$lab=Resolve-ProjectPath 'private-validation/server-lab/native01' -MustExist
function Smoke([string]$InputDirectory,[string]$Evidence,[string]$PatchDirectory) {
 $arguments=@('run','--rm','--network','none','--cpus','2','--memory','2g','--cap-drop','ALL','--security-opt','no-new-privileges','--entrypoint','bash','--mount',"type=bind,source=$lab,target=/lab,readonly",'--mount',"type=bind,source=$script:Repository/scripts/linux,target=/scripts,readonly",'--mount',"type=bind,source=$InputDirectory,target=/snapshot,readonly",'--mount',"type=bind,source=$Evidence,target=/evidence")
 if ($PatchDirectory) {$arguments+=@('--mount',"type=bind,source=$PatchDirectory,target=/patch,readonly")}
 Invoke-Container ($arguments+@('preservation-co-server-lab:bookworm','/scripts/server-snapshot-smoke.sh'))
}
Write-Output ('SQL baseline evidence: '+$work)
Smoke $snapshot (Join-Path $work 'patched') $patchPath
$canonical=Join-Path $work 'roundtrip-input/cq.sql'
& $tool normalize-server-sql (Join-Path $work 'patched/cq.sql') $canonical
if ($LASTEXITCODE -ne 0) {throw 'SQL byte normalization failed.'}
Copy-Item (Join-Path $snapshot 'counts.tsv') (Join-Path $work 'roundtrip-input/counts.tsv')
Copy-Item $canonical (Join-Path $work 'roundtrip/input.sql')
Smoke (Join-Path $work 'roundtrip-input') (Join-Path $work 'roundtrip') ''
$finalArgs=@('finalize-server-baseline',$script:Repository,$snapshot,(Join-Path $work 'patched'),(Join-Path $work 'roundtrip'),$output)
if ($Action -eq 'Refresh') {$finalArgs+=(Resolve-ProjectPath 'server/baseline' -MustExist)}
& $tool @finalArgs
if ($LASTEXITCODE -ne 0) {throw 'SQL baseline round-trip verification failed.'}
Write-Output ('Verified baseline: '+$output)
