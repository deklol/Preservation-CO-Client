[CmdletBinding()]
param([ValidateSet('Audit','CombatAssets','ExportInterface')][string]$Action='Audit',[Parameter(Mandatory=$true)][string]$OutputPath)
. (Join-Path $PSScriptRoot 'common.ps1')
$output=Resolve-ProjectPath $OutputPath
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
$command=switch($Action){'Audit'{'audit-content'}'CombatAssets'{'audit-combat-assets'}default{'export-interface'}}
$inputPath=if($Action -eq 'CombatAssets'){Join-Path $script:Repository 'assets/5065'}else{$script:Repository}
& (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') $command $inputPath $output
if($LASTEXITCODE -ne 0) {throw 'Content validation found unresolved references; inspect the private report.'}
