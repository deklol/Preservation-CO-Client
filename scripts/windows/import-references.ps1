[CmdletBinding()]
param([Parameter(Mandatory)][string]$ConquerRoot, [Parameter(Mandatory)][string]$FelixCoRoot)
. (Join-Path $PSScriptRoot 'common.ps1')
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
$tool = Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe'
& $tool import-references $script:Repository (Resolve-Path -LiteralPath $ConquerRoot).Path (Resolve-Path -LiteralPath $FelixCoRoot).Path
if ($LASTEXITCODE -ne 0) { throw 'Reference import failed. Originals were preserved.' }
