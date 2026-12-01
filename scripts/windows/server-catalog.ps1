[CmdletBinding()]
param([string]$PreparedLab='private-validation/server-lab/native01', [Parameter(Mandatory)][string]$OutputDirectory)
. (Join-Path $PSScriptRoot 'common.ps1')
$lab=Resolve-ProjectPath $PreparedLab -MustExist
$output=Resolve-ProjectPath $OutputDirectory
if (-not (Test-Path (Join-Path $lab 'PREPARED.json')) -or (Test-Path $output)) {throw 'Use a prepared lab and a new output directory.'}
New-Item -ItemType Directory -Path $output | Out-Null
Invoke-Container @('run','--rm','--network','none','--cpus','2','--memory','2g','--cap-drop','ALL','--security-opt','no-new-privileges','--entrypoint','bash','-e','HOME=/tmp','-e','WINEPREFIX=/tmp/wine','--mount',"type=bind,source=$lab,target=/lab,readonly",'--mount',"type=bind,source=$script:Repository/scripts/linux,target=/scripts,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-server-lab:bookworm','/scripts/server-catalog-export.sh')
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
& (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') admin-catalog $script:Repository $output (Join-Path $output 'catalog.md')
if ($LASTEXITCODE -ne 0) {throw 'Native catalog generation failed.'}
Write-Output (Join-Path $output 'catalog.md')
