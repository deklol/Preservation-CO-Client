[CmdletBinding()]
param([ValidateSet('Audit','ExportInterface')][string]$Action='Audit',[Parameter(Mandatory=$true)][string]$OutputPath)
. (Join-Path $PSScriptRoot 'common.ps1')
$output=Resolve-ProjectPath $OutputPath
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
$command=if($Action -eq 'Audit') {'audit-content'} else {'export-interface'}
& (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') $command $script:Repository $output
if($LASTEXITCODE -ne 0) {throw 'Content validation found unresolved references; inspect the private report.'}
