[CmdletBinding()]
param([ValidateSet('Prepare','Stage')][string]$Action='Prepare',[string]$VmName='Win8.1Pro32bit',[string]$PreparedLab)
. (Join-Path $PSScriptRoot 'common.ps1')
if (-not $PreparedLab) {
 $baselineManifest=Join-Path $script:Repository 'server/baseline/manifest.json'
 $PreparedLab=if (Test-Path $baselineManifest) {'private-validation/server-lab/repo-baseline-'+(Get-FileHash $baselineManifest -Algorithm SHA256).Hash.ToLowerInvariant().Substring(0,12)} else {'private-validation/server-lab/native01'}
}
$lab=Resolve-ProjectPath $PreparedLab -MustExist
$metadata=Join-Path $lab 'native-payload.json'
function File-Hash([string]$Path) {
 $stream=[IO.File]::OpenRead($Path);$sha=[Security.Cryptography.SHA256]::Create()
 try {return ([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$sha.Dispose()}
}
if ($Action -eq 'Prepare') {
 $archive=Join-Path $lab 'native-server.zip'
 if (Test-Path $metadata) {throw 'Completed native payload already exists; preserve it.'}
 $account=Resolve-ProjectPath 'dist/tools/windows-x86/legacy-account.exe' -MustExist
 if (-not (Test-Path (Join-Path $lab 'PREPARED.json'))) {throw 'A verified server preparation is required.'}
 Add-Type -AssemblyName System.IO.Compression.FileSystem
 if (-not (Test-Path $archive)) { [IO.Compression.ZipFile]::CreateFromDirectory((Join-Path $lab 'server'),$archive,[IO.Compression.CompressionLevel]::NoCompression,$false) }
 # Also validates a completed ZIP left behind by an interrupted metadata write.
 $manifest=[IO.File]::ReadAllText((Join-Path $lab 'source-manifest.json')) | ConvertFrom-Json
 $zip=[IO.Compression.ZipFile]::OpenRead($archive);$seen=@{}
 try {foreach ($entry in $zip.Entries) {
   $relative=$entry.FullName.Replace('\','/')
   if ($relative.EndsWith('/')) {continue}
   if (-not $manifest.PSObject.Properties[$relative] -or $seen.ContainsKey($relative)) {throw "Unexpected/duplicate native payload path: $relative"}
   $stream=$entry.Open();$sha=[Security.Cryptography.SHA256]::Create()
   try {$digest=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$sha.Dispose()}
   if ($digest -ne (File-Hash (Join-Path (Join-Path $lab 'server') $relative))) {throw 'Native ZIP differs from its verified preparation.'}
   $seen[$relative]=$true
  }
  if ($seen.Count -ne @($manifest.PSObject.Properties).Count) {throw 'Native payload file count mismatch.'}
 } finally {$zip.Dispose()}
 @{schema=1;archiveSha256=(File-Hash $archive);accountSha256=(File-Hash $account);sourceManifestSha256=(File-Hash (Join-Path $lab 'source-manifest.json'));files=$seen.Count} | ConvertTo-Json | Set-Content $metadata
 Write-Output 'Verified prepared server packaged for the native reference VM.';return
}
Import-Module Hyper-V
$payload=Get-Content $metadata -Raw | ConvertFrom-Json
$output=Resolve-ProjectPath 'private-validation/hyper-v/win81/interactive'
$network=Get-Content (Join-Path $output 'network.json') -Raw | ConvertFrom-Json
$client=Get-Content (Join-Path $output '../vm-transfer.json') -Raw | ConvertFrom-Json
$vm=Get-VM -Name $VmName;$adapters=@(Get-VMNetworkAdapter -VM $vm)
if (-not $network.ok -or $network.vmName -ne $VmName -or $client.vmName -ne $VmName -or $adapters.Count -ne 1 -or $adapters[0].SwitchName -ne $network.switchName -or (Get-VMSwitch -Name $network.switchName).SwitchType.ToString() -ne 'Internal') {throw 'Prepared isolated reference VM required.'}
$reportPath=Join-Path $output 'native-transfer.json'
if (Test-Path $reportPath) {throw 'Preserve the existing native transfer before another staging operation.'}
$checkpoint=Checkpoint-VM -VM $vm -SnapshotName ('Before-native-server-'+[DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss')) -Passthru
$guest='C:\Users\Public\Documents\ConquerLab\native-server-'+$payload.archiveSha256.Substring(0,12)
$config=Join-Path $output 'native-config.json'
@{schema=1;address='10.50.65.2';archiveSha256=$payload.archiveSha256;accountSha256=$payload.accountSha256;clientDirectory=($client.guestDirectory+'\client')} | ConvertTo-Json | Set-Content $config
foreach ($item in @(
 @{source=(Join-Path $lab 'native-server.zip');name='server.zip'},
 @{source=(Join-Path $script:Repository 'dist/tools/windows-x86/legacy-account.exe');name='legacy-account.exe'},
 @{source=(Join-Path $PSScriptRoot 'guest-native-server.ps1');name='run-native-server.ps1'},
 @{source=(Join-Path $PSScriptRoot 'guest-native-settings.ps1');name='guest-native-settings.ps1'},
 @{source=(Join-Path $PSScriptRoot 'guest-native-creatures.ps1');name='guest-native-creatures.ps1'},
 @{source=$config;name='native-config.json'}
)) {Copy-VMFile -VM $vm -SourcePath $item.source -DestinationPath ($guest+'\'+$item.name) -FileSource Host -CreateFullPath}
@{schema=1;ok=$true;vmName=$VmName;guestDirectory=$guest;checkpointId=$checkpoint.Id.ToString();archiveSha256=$payload.archiveSha256} | ConvertTo-Json | Set-Content $reportPath
Write-Output 'Native server transferred; use control-private-vm.ps1 -Action NativeServer in the console session.'
