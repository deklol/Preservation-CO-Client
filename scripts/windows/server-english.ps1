[CmdletBinding()]param(
 [ValidateSet('Export','Plan','Translate','Patch','Events')][string]$Action='Plan',
 [Parameter(Mandatory=$true)][string]$Directory,[string]$Output,[string]$AppliedPatch,[switch]$BuildImage)
. (Join-Path $PSScriptRoot 'common.ps1')
$directoryPath=Resolve-ProjectPath $Directory -MustExist
$image='preservation-co-localization:zh-en'
if ($Action -eq 'Translate') {
 if ($BuildImage) {Invoke-Container @('build','-f',(Join-Path $script:Repository 'tools/localization/Dockerfile'),'-t',$image,$script:Repository)}
 Invoke-Container @('run','--rm','--network','none','--cpus','4','--memory','2g','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',("type=bind,source="+(Join-Path $script:Repository 'tools/localization')+",target=/tool,readonly"),'--mount',("type=bind,source=$directoryPath,target=/work"),$image,'python','/tool/translate.py','/work')
 return
}
if (-not $Output) {throw 'Output is required for Export, Plan and Patch.'}
$outputPath=Resolve-ProjectPath $Output
if (Test-Path $outputPath) {throw 'Preserve existing evidence; use a new output directory.'}
if ($Action -eq 'Export') {
 if (-not (Test-Path (Join-Path $directoryPath 'PREPARED.json'))) {throw 'Prepared server lab required.'}
 New-Item -ItemType Directory -Path $outputPath | Out-Null
 Invoke-Container @('run','--rm','--network','none','--cpus','2','--memory','2g','--cap-drop','ALL','--security-opt','no-new-privileges','--entrypoint','bash','--mount',("type=bind,source=$directoryPath,target=/lab,readonly"),'--mount',("type=bind,source="+(Join-Path $script:Repository 'scripts/linux')+",target=/scripts,readonly"),'--mount',("type=bind,source=$outputPath,target=/evidence"),'preservation-co-server-lab:bookworm','/scripts/server-text-export.sh')
 return
}
$source='/workspace'+$directoryPath.Substring($script:Repository.Length).Replace('\','/')
$destination='/workspace'+$outputPath.Substring($script:Repository.Length).Replace('\','/')
$command=switch ($Action) {'Plan' {'prepare-server-english'};'Events' {'build-server-english-events'};default {'build-server-english'}}
$parameters=@('/workspace',$source)
if ($Action -eq 'Events') {
 if (-not $AppliedPatch) {throw 'Events requires the already-applied patch directory.'}
 $appliedPath=Resolve-ProjectPath $AppliedPatch -MustExist
 $parameters+=('/workspace'+$appliedPath.Substring($script:Repository.Length).Replace('\','/'))
}
$parameters+=$destination
Invoke-Container ((Get-RustArguments -WritableSource)+@('--network','none',$script:RustImage,'cargo','run','--offline','--locked','-p','client-tools','--',$command)+$parameters)
