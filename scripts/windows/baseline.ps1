[CmdletBinding()]
param(
    [ValidateSet('Snapshot','Verify')][string]$Action = 'Verify',
    [string]$AssetsPath = 'assets/5065',
    [string]$Manifest = 'private-validation/baselines/5065-original.json'
)
. (Join-Path $PSScriptRoot 'common.ps1')
$assets = Resolve-ProjectPath $AssetsPath -MustExist
$destination = Resolve-ProjectPath $Manifest
if ($Action -eq 'Snapshot') { New-Item -ItemType Directory -Force -Path (Split-Path -Parent $destination) | Out-Null }
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
& (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') "reference-$($Action.ToLowerInvariant())" $assets $destination
if ($LASTEXITCODE -ne 0) { throw 'Reference baseline check failed; inspect the reported differences.' }
