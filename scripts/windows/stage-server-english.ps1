# Windows PowerShell 5.1 administrator; copies a reviewed patch and checkpoints the named VM.
[CmdletBinding()]param([Parameter(Mandatory=$true)][string]$Patch,[string]$VmName='Win8.1Pro32bit')
. (Join-Path $PSScriptRoot 'common.ps1')
Import-Module Hyper-V
$patchPath=Resolve-ProjectPath $Patch -MustExist
$manifest=Get-Content (Join-Path $patchPath 'manifest.json') -Raw | ConvertFrom-Json
if ($manifest.schema -ne 1) {throw 'Invalid English patch manifest.'}
$output=Resolve-ProjectPath 'private-validation/hyper-v/win81/interactive' -MustExist
$native=Get-Content (Join-Path $output 'native-transfer.json') -Raw | ConvertFrom-Json
$network=Get-Content (Join-Path $output 'network.json') -Raw | ConvertFrom-Json
$vm=Get-VM -Name $VmName;$adapters=@(Get-VMNetworkAdapter -VM $vm)
if (-not $native.ok -or $native.vmName -ne $VmName -or -not $network.ok -or $network.vmName -ne $VmName -or $vm.State.ToString() -ne 'Running' -or $adapters.Count -ne 1 -or $adapters[0].SwitchName -ne $network.switchName -or (Get-VMSwitch -Name $network.switchName).SwitchType.ToString() -ne 'Internal' -or $native.guestDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Expected the prepared running private native VM.'}
$checkpoint=Checkpoint-VM -VM $vm -SnapshotName ('Before-English-'+[DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss')) -Passthru
$id=[Guid]::NewGuid().ToString('N');$guest=$native.guestDirectory+'\english-'+$id
$files=@('manifest.json','patch.sql','preconditions.sql','postconditions.sql')
foreach ($resource in $manifest.resources) {if ($resource.name -notin @('Cn_Res.ini','StrRes.ini')) {throw 'Unexpected resource name.'};$files+=$resource.name}
foreach ($asset in @($manifest.assets | Where-Object {$_})) {
 if ($asset.path -notmatch '^map/(?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_.-]+$' -or @($asset.path.Split('/') | Where-Object {$_ -in @('.','..')}).Count) {throw 'Unexpected map asset path.'}
 $files+=('assets/'+$asset.path)
}
foreach ($name in $files) {Copy-VMFile -VM $vm -SourcePath (Join-Path $patchPath $name) -DestinationPath ($guest+'\'+$name.Replace('/','\')) -FileSource Host -CreateFullPath}
$stream=[IO.File]::OpenRead((Join-Path $patchPath 'manifest.json'));$sha=[Security.Cryptography.SHA256]::Create()
try {$hash=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$sha.Dispose()}
$report=Join-Path $output ('english-transfer-'+$id+'.json')
@{schema=1;vmName=$VmName;patchDirectory=$guest;manifestSha256=$hash;checkpointId=$checkpoint.Id.ToString();hostPatch=$patchPath} | ConvertTo-Json | Set-Content $report
Copy-VMFile -VM $vm -SourcePath $report -DestinationPath ($native.guestDirectory+'\active-english.json') -FileSource Host -CreateFullPath -Force
Copy-Item -LiteralPath $report -Destination (Join-Path $output 'english-transfer.json')
Write-Output ('English patch staged with checkpoint: '+$guest)
