# Temporary authenticated transfer from the explicitly prepared host-only VM.
[CmdletBinding()]param([ValidateSet('Start','Status','Stop')][string]$Action='Status',[string]$VmName='Win8.1Pro32bit',[ValidateSet('Snapshot','Protocol')][string]$Kind='Snapshot')
$ErrorActionPreference='Stop'
Import-Module Hyper-V
$repo=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$output=Join-Path $repo 'private-validation/server-baseline'
if ($Kind -eq 'Protocol') {$output=Join-Path $repo 'private-validation/protocol'}
New-Item -ItemType Directory -Force $output | Out-Null
$active=Join-Path $output 'active-export.json'
$ruleName='Preservation-NativeSnapshot-9866'
function Cleanup($State) {
 $process=Get-Process -Id $State.pid -ErrorAction SilentlyContinue
 if ($process -and $process.Path -eq $State.binary -and $process.StartTime.ToUniversalTime().ToString('o') -eq $State.startUtc) {Stop-Process -Id $process.Id}
 Get-NetFirewallRule -Name $ruleName -ErrorAction SilentlyContinue | Remove-NetFirewallRule
}
if ($Action -ne 'Start') {
 $state=Get-Content $active -Raw | ConvertFrom-Json
 if ($Action -eq 'Stop') {Cleanup $state;Write-Output 'Private snapshot receiver and its firewall rule stopped.';return}
 $receipt=[IO.Path]::ChangeExtension($state.archive,'receipt.json')
 if (Test-Path $receipt) {
  $result=Get-Content $receipt -Raw | ConvertFrom-Json
  if ($result.authenticated -ne $true -or $result.peer -ne '10.50.65.2') {throw 'Unexpected snapshot receipt.'}
  Cleanup $state
  Write-Output ('Verified private snapshot: '+$state.archive)
  Write-Output ('SHA256 '+$result.sha256+'; '+$result.bytes+' bytes. Temporary firewall rule removed.')
 } else {
  Get-Content (Join-Path $state.directory 'receiver.log') -ErrorAction SilentlyContinue
  Get-Content (Join-Path $state.directory 'receiver-error.log') -ErrorAction SilentlyContinue
  Write-Output 'Snapshot receipt not present yet.'
 }
 return
}
if (Get-NetFirewallRule -Name $ruleName -ErrorAction SilentlyContinue) {throw 'A previous snapshot receiver needs Status/Stop before another Start.'}
$network=Get-Content (Join-Path $repo 'private-validation/hyper-v/win81/interactive/network.json') -Raw | ConvertFrom-Json
$native=Get-Content (Join-Path $repo 'private-validation/hyper-v/win81/interactive/native-transfer.json') -Raw | ConvertFrom-Json
$vm=Get-VM -Name $VmName;$adapters=@(Get-VMNetworkAdapter -VM $vm)
if (-not $network.ok -or -not $native.ok -or $native.vmName -ne $VmName -or $vm.State.ToString() -ne 'Running' -or $adapters.Count -ne 1 -or $adapters[0].SwitchName -ne $network.switchName -or (Get-VMSwitch -Name $network.switchName).SwitchType.ToString() -ne 'Internal') {throw 'Expected the prepared private VM and internal switch.'}
$directory=Join-Path $output ('export-'+[Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $directory | Out-Null
$binary=Join-Path $directory 'snapshot-receiver.exe'
Copy-Item (Join-Path $repo 'dist/tools/windows-x64/client-tools.exe') $binary
$random=New-Object byte[] 32;$rng=[Security.Cryptography.RandomNumberGenerator]::Create()
try {$rng.GetBytes($random)} finally {$rng.Dispose()}
$token=([BitConverter]::ToString($random)).Replace('-','').ToLowerInvariant()
$config=Join-Path $directory 'snapshot-upload.json'
@{schema=1;host='10.50.65.1';port=9866;token=$token} | ConvertTo-Json | Set-Content $config
$archive=Join-Path $directory 'native-snapshot.zip'
$started=$null
try {
 New-NetFirewallRule -Name $ruleName -DisplayName $ruleName -Direction Inbound -Action Allow -Protocol TCP -LocalAddress '10.50.65.1' -RemoteAddress '10.50.65.2' -LocalPort 9866 -InterfaceAlias ('vEthernet ('+$network.switchName+')') -Program $binary -Profile Any | Out-Null
 $started=Start-Process $binary -ArgumentList @('receive-vm-export',$repo,$token,$archive) -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $directory 'receiver.log') -RedirectStandardError (Join-Path $directory 'receiver-error.log')
 $state=@{schema=1;directory=$directory;archive=$archive;pid=$started.Id;binary=$binary;startUtc=$started.StartTime.ToUniversalTime().ToString('o')}
 $state | ConvertTo-Json | Set-Content $active
 Copy-VMFile -VM $vm -SourcePath $config -DestinationPath ($native.guestDirectory+'\snapshot-upload.json') -FileSource Host -CreateFullPath -Force
 if ($Kind -eq 'Snapshot') {Copy-VMFile -VM $vm -SourcePath (Join-Path $repo 'server/baseline/manifest.json') -DestinationPath ($native.guestDirectory+'\baseline-capture-profile.json') -FileSource Host -CreateFullPath -Force}
 $guestAction=if ($Kind -eq 'Protocol') {'ReferenceCapture'} else {'NativeExport'}
 & (Join-Path $PSScriptRoot 'control-private-vm.ps1') -VmName $VmName -Action $guestAction
 Write-Output ('Native snapshot requested; check -Action Status. Evidence directory: '+$directory)
} catch {
 if ($started) {Cleanup $state} else {Get-NetFirewallRule -Name $ruleName -ErrorAction SilentlyContinue | Remove-NetFirewallRule}
 throw
}
