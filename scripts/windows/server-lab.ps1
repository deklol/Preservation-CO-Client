[CmdletBinding()]
param(
    [ValidateSet('Inspect','Image','Prepare','PrepareClient','ConfigureClient','Observe','ObserveClient','Hold')][string]$Action = 'Inspect',
    [string]$LabPath = 'private-validation/server-lab/run01',
    [string]$ClientAddress,
    [switch]$OriginalDatabase
)
. (Join-Path $PSScriptRoot 'common.ps1')
if ($ClientAddress -and $Action -ne 'ConfigureClient') { throw '-ClientAddress applies only to ConfigureClient.' }
if ($OriginalDatabase -and $Action -ne 'Prepare') {throw '-OriginalDatabase applies only to Prepare.'}
$image = 'preservation-co-server-lab:bookworm'
if ($Action -eq 'Image') {
    Invoke-Container @('build','-f',(Join-Path $script:Repository 'tools/server-lab/Dockerfile'),'-t',$image,$script:Repository)
    return
}
if ($Action -eq 'Inspect') {
    & (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
    & (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') inspect-server $script:Repository
    if ($LASTEXITCODE -ne 0) { throw 'Static server inspection failed.' }
    return
}
$lab = Resolve-ProjectPath $LabPath
if ($Action -in @('Prepare','PrepareClient','ConfigureClient')) {
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $lab) | Out-Null
    & (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
    $command = switch ($Action) { 'Prepare' { 'prepare-server-lab' }; 'PrepareClient' { 'prepare-lab-client' }; 'ConfigureClient' { 'configure-lab-client' } }
    $extra=@(); if ($ClientAddress) { $extra+= $ClientAddress }
    if ($OriginalDatabase) {$extra+='--original-db'}
    & (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') $command $script:Repository $lab @extra
    if ($LASTEXITCODE -ne 0) { throw 'Lab preparation failed. Existing material was preserved.' }
    return
}
if (-not (Test-Path -LiteralPath (Join-Path $lab 'PREPARED.json'))) { throw 'Prepare this lab first.' }
$mode = if ($Action -eq 'ObserveClient') { 'client' } else { $Action.ToLowerInvariant() }
Invoke-Container @('run','--rm','--network','none','--cap-drop','ALL','--security-opt','no-new-privileges',
    '--pids-limit','512','--memory','3g','--cpus','2','--mount',"type=bind,source=$lab,target=/lab",$image,$mode)
