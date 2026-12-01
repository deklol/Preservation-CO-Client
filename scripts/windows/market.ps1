[CmdletBinding()]param([ValidateSet('Review','Plan','Patch','CheckMaps','CheckSpawns','Bundle')][string]$Action='Review',[Parameter(Mandatory=$true)][string]$InputPath,[Parameter(Mandatory=$true)][string]$OutputPath,[string]$PatchPath)
. (Join-Path $PSScriptRoot 'common.ps1')
$source=Resolve-ProjectPath $InputPath -MustExist;$output=Resolve-ProjectPath $OutputPath
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
$command=switch($Action){'Review'{'review-market'};'Plan'{'plan-market'};'Patch'{'patch-market'};'CheckMaps'{'check-market-maps'};'CheckSpawns'{'check-market-spawns'};'Bundle'{'bundle-market-assets'}}
$tool=Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe'
if ($Action -eq 'Bundle') {
 if (-not $PatchPath) {throw '-PatchPath is required for Bundle.'}
 $patch=Resolve-ProjectPath $PatchPath -MustExist
 & $tool $command $script:Repository $source $patch $output
} else {& $tool $command $script:Repository $source $output}
if ($LASTEXITCODE -ne 0) {throw 'Market review/patch validation failed.'}
