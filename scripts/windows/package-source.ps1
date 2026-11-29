[CmdletBinding()]
param()
. (Join-Path $PSScriptRoot 'common.ps1')
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
& (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') package-source $script:Repository
if ($LASTEXITCODE -ne 0) { throw 'Source packaging failed.' }
