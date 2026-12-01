[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$VmName,
    [string]$OutputDirectory='private-validation/hyper-v',
    [switch]$CaptureScreen,
    [switch]$RunDxDiag,
    [switch]$RunOriginalClient,
    [switch]$InspectClient,
    [switch]$RepairGuestControls,
    [ValidateSet('Tab','Enter','Escape','Down','Up','Left','Right')][string[]]$GuestKeys,
    [ValidateRange(16,4096)][uint16]$CaptureWidth=640,
    [ValidateRange(16,4096)][uint16]$CaptureHeight=480
)
$ErrorActionPreference='Stop'
$repository=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
if (-not [IO.Path]::IsPathRooted($OutputDirectory)) { $OutputDirectory=Join-Path $repository $OutputDirectory }
$output=[IO.Path]::GetFullPath($OutputDirectory)
if (-not $output.StartsWith($repository+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)) { throw 'Use a repository-local output directory.' }
New-Item -ItemType Directory -Force -Path $output | Out-Null
$destination=Join-Path $output 'vm-inspection.json'
if ($CaptureScreen) { $destination=Join-Path $output 'vm-capture.json' }
if ($RunDxDiag) { $destination=Join-Path $output 'vm-dxdiag.json' }
if ($RunOriginalClient) { $destination=Join-Path $output 'vm-client.json' }
if ($InspectClient) { $destination=Join-Path $output 'vm-client-status.json' }
if ($RepairGuestControls) { $destination=Join-Path $output 'vm-control-repair.json' }
if ($GuestKeys) { $destination=Join-Path $output 'vm-interaction.json' }
if (@($RunDxDiag,$RunOriginalClient,$InspectClient,$RepairGuestControls,[bool]$GuestKeys | Where-Object { $_ }).Count -gt 1) { throw 'Select one guest input action.' }
if ($GuestKeys.Count -gt 8) { throw 'Limit each observed interaction to eight keys.' }
if ($RunDxDiag -and $RunOriginalClient) { throw 'Select one guest application action.' }
$guestInputSent=$false
function Save-VMThumbnail($Service,$Settings,[string]$Label) {
    $parameters=$Service.GetMethodParameters('GetVirtualSystemThumbnailImage')
    $parameters['TargetSystem']=$Settings.Path.Path
    $parameters['WidthPixels']=$CaptureWidth
    $parameters['HeightPixels']=$CaptureHeight
    $capture=$Service.InvokeMethod('GetVirtualSystemThumbnailImage',$parameters,$null)
    if ($capture.ReturnValue -ne 0) { throw "VM screenshot failed: $($capture.ReturnValue)" }
    $length=$capture.ImageData.Length
    $expected=[int]$CaptureWidth*[int]$CaptureHeight*2
    if ($length -ne $expected -and $length -ne $expected+4) { throw "Unexpected VM thumbnail byte length: $length" }
    $raw=Join-Path $output ($Label+'-'+[Guid]::NewGuid().ToString('N')+'.raw')
    [IO.File]::WriteAllBytes($raw,[byte[]]$capture.ImageData)
    return @{raw=$raw;width=$CaptureWidth;height=$CaptureHeight;bytes=$length}
}
function Send-VMKey($Keyboard,[string]$Method,[uint32]$Code) {
    $parameters=$Keyboard.GetMethodParameters($Method)
    $parameters['keyCode']=$Code
    $response=$Keyboard.InvokeMethod($Method,$parameters,$null)
    if ($response.ReturnValue -ne 0) { throw "VM key operation $Method failed: $($response.ReturnValue)" }
}
try {
    Import-Module Hyper-V
    $vm=Get-VM -Name $VmName
    $adapters=@(Get-VMNetworkAdapter -VM $vm | Select-Object Name,SwitchName,Status,IPAddresses)
    $services=@(Get-VMIntegrationService -VM $vm | Select-Object Name,Enabled,PrimaryStatusDescription)
    $disks=@(Get-VMHardDiskDrive -VM $vm | Select-Object ControllerType,ControllerNumber,ControllerLocation,Path)
    $result=[ordered]@{schema=1;ok=$true;name=$vm.Name;state=$vm.State.ToString();generation=$vm.Generation;version=$vm.Version.ToString();
        memoryStartup=$vm.MemoryStartup;processorCount=$vm.ProcessorCount;checkpointType=$vm.CheckpointType.ToString();
        networkAdapters=$adapters;integrationServices=$services;disks=$disks;changesMade=$false}
    if ($CaptureScreen -or $RunDxDiag -or $RunOriginalClient -or $InspectClient -or $RepairGuestControls -or $GuestKeys) {
        $computer=Get-WmiObject -Namespace root/virtualization/v2 -Class Msvm_ComputerSystem -Filter "Name='$($vm.Id)'"
        $settings=@($computer.GetRelated('Msvm_VirtualSystemSettingData','Msvm_SettingsDefineState',$null,$null,'SettingData','ManagedElement',$false,$null))[0]
        $service=Get-WmiObject -Namespace root/virtualization/v2 -Class Msvm_VirtualSystemManagementService
        $result['desktopCapture']=Save-VMThumbnail $service $settings 'vm-desktop'
        if ($GuestKeys) {
            $transfer=Get-Content -Raw (Join-Path $output 'vm-transfer.json') | ConvertFrom-Json
            if ($vm.State.ToString() -ne 'Running' -or -not $transfer.ok -or $transfer.vmName -ne $VmName -or @($adapters | Where-Object { $_.SwitchName }).Count) { throw 'Guest interaction requires the prepared, running, disconnected reference VM.' }
            $keyboard=@($computer.GetRelated('Msvm_Keyboard'))[0]
            $codes=@{Tab=9;Enter=13;Escape=27;Down=40;Up=38;Left=37;Right=39}
            foreach ($key in $GuestKeys) {
                $guestInputSent=$true
                Send-VMKey $keyboard 'TypeKey' $codes[$key]
                Start-Sleep -Milliseconds 300
            }
            Start-Sleep -Seconds 5
            $result['interactionCapture']=Save-VMThumbnail $service $settings 'vm-interaction'
            $result['changesMade']=$true
            $result['guestKeys']=$GuestKeys
        }
        if ($RunDxDiag -or $RunOriginalClient -or $InspectClient -or $RepairGuestControls) {
            if ($vm.State.ToString() -ne 'Running') { throw 'Diagnostic input requires a running VM.' }
            $command='dxdiag /whql:off'
            if ($RunOriginalClient -or $InspectClient -or $RepairGuestControls) {
                $transfer=Get-Content -Raw (Join-Path $output 'vm-transfer.json') | ConvertFrom-Json
                if (-not $transfer.ok -or $transfer.vmName -ne $VmName -or -not $transfer.networkDisconnected) { throw 'Expected a completed isolated VM transfer first.' }
                if (@($adapters | Where-Object { $_.SwitchName }).Count) { throw 'Disconnect reference VM networking before original-client launch.' }
                if (-not $transfer.guestDirectory.StartsWith('C:\Users\Public\Documents\ConquerLab\5065-') -or $transfer.guestDirectory -match '["\r\n]') { throw 'Invalid prepared guest path.' }
                $command='powershell.exe -NoProfile -NoExit -ExecutionPolicy Bypass -File "'+$transfer.guestDirectory+'\run-client.ps1"'
                if ($InspectClient -or $RepairGuestControls) {
                    # Keep the exact transferred filename; no guest filesystem enumeration.
                    $statusName='status-'+[Guid]::NewGuid().ToString('N')+'.ps1'
                    Copy-VMFile -VM $vm -SourcePath (Join-Path $PSScriptRoot 'guest-client-status.ps1') -DestinationPath ($transfer.guestDirectory+'\'+$statusName) -FileSource Host -CreateFullPath
                    $command='powershell.exe -NoProfile -NoExit -ExecutionPolicy Bypass -File "'+$transfer.guestDirectory+'\'+$statusName+'"'
                    if ($RepairGuestControls) { $command+=' -RepairControls' }
                }
            }
            $keyboard=@($computer.GetRelated('Msvm_Keyboard'))[0]
            if (-not $keyboard) { throw 'VM keyboard was not found.' }
            $guestInputSent=$true
            Send-VMKey $keyboard 'PressKey' 91
            try { Send-VMKey $keyboard 'TypeKey' 82 }
            finally { Send-VMKey $keyboard 'ReleaseKey' 91 }
            Start-Sleep -Seconds 2
            $result['runDialogCapture']=Save-VMThumbnail $service $settings 'vm-run-dialog'
            $parameters=$keyboard.GetMethodParameters('TypeText')
            $parameters['asciiText']=$command
            $response=$keyboard.InvokeMethod('TypeText',$parameters,$null)
            if ($response.ReturnValue -ne 0) { throw "VM text input failed: $($response.ReturnValue)" }
            Send-VMKey $keyboard 'TypeKey' 13
            if ($RunDxDiag) {
                Start-Sleep -Seconds 8
                $result['systemCapture']=Save-VMThumbnail $service $settings 'vm-dxdiag-system'
                Send-VMKey $keyboard 'PressKey' 17
                try { Send-VMKey $keyboard 'TypeKey' 9 }
                finally { Send-VMKey $keyboard 'ReleaseKey' 17 }
                Start-Sleep -Seconds 3
                $result['displayCapture']=Save-VMThumbnail $service $settings 'vm-dxdiag-display'
            } elseif ($InspectClient -or $RepairGuestControls) {
                Start-Sleep -Seconds 5
                $result['statusCapture']=Save-VMThumbnail $service $settings 'vm-client-status'
            } else {
                $captures=@()
                foreach ($delay in @(10,20,30)) {
                    Start-Sleep -Seconds $delay
                    $captures+=Save-VMThumbnail $service $settings 'vm-original-client'
                }
                $result['clientCaptures']=$captures
            }
            $result['changesMade']=$true
            $result['guestInput']=if ($RunDxDiag) { 'Opened dxdiag /whql:off and selected the next tab. No VM configuration was changed.' } elseif ($RepairGuestControls) { 'Requested guest-only registration of hash-verified bundled ActiveX controls and restart of this prepared client; may await guest UAC.' } elseif ($InspectClient) { 'Transferred and opened a process/bootstrap status script in the isolated VM.' } else { 'Launched the prepared isolated original-client bootstrap. No login credentials supplied.' }
        }
    }
} catch {
    $result=[ordered]@{schema=1;ok=$false;name=$VmName;error=$_.Exception.Message;changesMade=$guestInputSent}
}
[IO.File]::WriteAllText($destination,($result | ConvertTo-Json -Depth 7),[Text.UTF8Encoding]::new($false))
if (-not $result.ok) { Write-Error $result.error; exit 1 }
Write-Output $destination
