[CmdletBinding()]param([Parameter(Mandatory)][string]$SourceRoot)
. (Join-Path $PSScriptRoot 'common.ps1')
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
& (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') import-monster-reference $script:Repository $SourceRoot
if ($LASTEXITCODE -ne 0) {throw 'Monster reference import failed.'}
