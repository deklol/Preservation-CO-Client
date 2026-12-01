# Windows PowerShell 5.1 administrator; input remains scoped to one private VM.
[CmdletBinding()]
param([string]$VmName='Win8.1Pro32bit',
 [ValidateSet('Capture','ServerDesktop','NativeVip','Launch','ReferenceHook','ReferenceTrace','ReferenceCapture','HookStatus','GameProbe','TaskSwitch','CloseForeground','NativeLocale','NativeEnglish','NativeReport','NativeWorld','NativeRescue','NativeEquipment','NativeExport','NativeExportResume','NativeProgressInspect','NativeProgress','NativeUiLogin','NativeUiCommand','NativeUiClick','NativePm','NativeGm','NativeServer','NativeClient','NativeAlias','Consent','AdminLogin','Click','Enter','Tab','Escape','Admin','GmName','StaffCommand')][string]$Action='Capture',
 [ValidateRange(0,4095)][int]$X,[ValidateRange(0,4095)][int]$Y,
 [ValidateLength(0,255)][string]$Text,[ValidateRange(0,5)][int]$Page=0)
$ErrorActionPreference='Stop'
Import-Module Hyper-V
$repo=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$output=Join-Path $repo 'private-validation/hyper-v/win81'
$report=Get-Content (Join-Path $output 'interactive/network.json') -Raw | ConvertFrom-Json
$transfer=Get-Content (Join-Path $output 'vm-transfer.json') -Raw | ConvertFrom-Json
$vm=Get-VM -Name $VmName
$adapters=@(Get-VMNetworkAdapter -VM $vm)
if (-not $report.ok -or $report.vmName -ne $VmName -or $vm.State.ToString() -ne 'Running' -or $adapters.Count -ne 1 -or $adapters[0].SwitchName -ne $report.switchName -or (Get-VMSwitch -Name $report.switchName).SwitchType.ToString() -ne 'Internal') { throw 'Expected the exact prepared host-only reference VM.' }
$computer=Get-WmiObject -Namespace root/virtualization/v2 -Class Msvm_ComputerSystem -Filter "Name='$($vm.Id)'"
$keyboard=@($computer.GetRelated('Msvm_Keyboard'))[0]
function Send-Key([string]$Method,[uint32]$Code) {
 if ($Method -eq 'TypeKey') {
  Send-Key 'PressKey' $Code
  try {Start-Sleep -Milliseconds 100} finally {Send-Key 'ReleaseKey' $Code}
  Start-Sleep -Milliseconds 80
  return
 }
 $parameters=$keyboard.GetMethodParameters($Method);$parameters['keyCode']=$Code
 $response=$keyboard.InvokeMethod($Method,$parameters,$null)
 if ($response.ReturnValue -ne 0) { throw "Private VM key failed: $($response.ReturnValue)" }
}
function Send-GameText([string]$Value) {
 # The reference game polls DirectInput. Instant TypeText/TypeKey events can be missed.
 foreach ($character in $Value.ToCharArray()) {
  $shift=$character -cmatch '[A-Z]'
  if ($character -match '[a-zA-Z0-9]') {$code=[uint32][char]([string]$character).ToUpperInvariant()}
  elseif ($character -eq '/') {$code=191}
  elseif ($character -eq ' ') {$code=32}
  elseif ($character -eq '~') {$code=192;$shift=$true}
  else {throw 'Unsupported game-input character.'}
  if ($shift) {Send-Key 'PressKey' 16}
  try {Send-Key 'TypeKey' $code} finally {if ($shift) {Send-Key 'ReleaseKey' 16}}
 }
}
function Send-Text([string]$Value) {
 $parameters=$keyboard.GetMethodParameters('TypeText');$parameters['asciiText']=$Value
 $response=$keyboard.InvokeMethod('TypeText',$parameters,$null)
 if ($response.ReturnValue -ne 0) { throw "Private VM text failed: $($response.ReturnValue)" }
}
function Click-Guest([int]$Horizontal,[int]$Vertical) {
 $mouse=@($computer.GetRelated('Msvm_SyntheticMouse'))[0]
 $controller=@($computer.GetRelated('Msvm_SyntheticDisplayController'))[0]
 $video=@($controller.GetRelated('Msvm_VideoHead'))[0]
 if ($Horizontal -ge $video.CurrentHorizontalResolution -or $Vertical -ge $video.CurrentVerticalResolution) {throw 'Mouse coordinates outside native guest display.'}
 $parameters=$mouse.GetMethodParameters('SetAbsolutePosition');$parameters['horizontalPosition']=$Horizontal;$parameters['verticalPosition']=$Vertical
 $response=$mouse.InvokeMethod('SetAbsolutePosition',$parameters,$null)
 if ($response.ReturnValue -ne 0) {throw "Private VM mouse positioning failed: $($response.ReturnValue)"}
 Start-Sleep -Milliseconds 150
 $parameters=$mouse.GetMethodParameters('SetButtonState');$parameters['buttonIndex']=[uint32]1;$parameters['isDown']=$true
 $response=$mouse.InvokeMethod('SetButtonState',$parameters,$null)
 if ($response.ReturnValue -ne 0) {throw "Private VM mouse press failed: $($response.ReturnValue)"}
 try {Start-Sleep -Milliseconds 150} finally {
  $parameters['isDown']=$false
  $response=$mouse.InvokeMethod('SetButtonState',$parameters,$null)
  if ($response.ReturnValue -ne 0) {throw "Private VM mouse release failed: $($response.ReturnValue)"}
 }
 Start-Sleep -Milliseconds 250
}
switch ($Action) {
 {$_ -in @('ServerDesktop','NativeVip')} {
    $desktop=Get-Content (Join-Path $output 'interactive/server-shortcut-transfer.json') -Raw | ConvertFrom-Json
    if (-not $desktop.ok -or $desktop.vmName -ne $VmName) {throw 'Expected the staged Lab Server shortcut.'}
    $script=if ($Action -eq 'NativeVip') {$desktop.vipScript} else {$desktop.guestScript}
    if ($script -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}\\(?:start-lab-server|account-vip)-[a-f0-9]{32}\.ps1$') {throw 'Unexpected staged helper path.'}
    $extra=if ($Action -eq 'NativeVip') {' -Apply'} else {''}
    Send-Key 'PressKey' 91
    try {Send-Key 'TypeKey' 82} finally {Send-Key 'ReleaseKey' 91}
    Start-Sleep -Seconds 2
    if ($Action -eq 'ServerDesktop') {Send-Text '"C:\Users\Public\Desktop\Lab Server.lnk"'} else {Send-Text ('powershell.exe -NoProfile -NoExit -ExecutionPolicy Bypass -File "'+$script+'"'+$extra)}
    Send-Key 'TypeKey' 13
    Start-Sleep -Seconds 8
 }
 {$_ -in @('ReferenceHook','ReferenceTrace','ReferenceCapture','HookStatus','GameProbe')} {
    $hook=Get-Content (Join-Path $output 'interactive/hook-transfer.json') -Raw | ConvertFrom-Json
    if ($hook.vmName -ne $VmName -or $hook.guestDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}\\reference-hook-[a-f0-9]{32}$') {throw 'Expected staged Rust reference hook.'}
    if ($Action -in @('HookStatus','GameProbe')) {
      Copy-VMFile -VM $vm -SourcePath (Join-Path $PSScriptRoot 'guest-reference-hook-status.ps1') -DestinationPath ($hook.guestDirectory+'\status.ps1') -FileSource Host -CreateFullPath -Force
    }
    if ($Action -eq 'ReferenceCapture') {Copy-VMFile -VM $vm -SourcePath (Join-Path $PSScriptRoot 'guest-protocol-export.ps1') -DestinationPath ($hook.guestDirectory+'\protocol-export.ps1') -FileSource Host -CreateFullPath -Force}
    Send-Key 'PressKey' 91
    try {Send-Key 'TypeKey' 82} finally {Send-Key 'ReleaseKey' 91}
    Start-Sleep -Seconds 2
    if ($Action -in @('HookStatus','GameProbe')) {
      $probeArgument=if ($Action -eq 'GameProbe') {' -Probe'} else {''}
      Send-Text ('powershell.exe -NoProfile -NoExit -ExecutionPolicy Bypass -File "'+$hook.guestDirectory+'\status.ps1"'+$probeArgument)
    } else {
      $traceArgument=if ($Action -eq 'ReferenceCapture') {' -Capture'} elseif ($Action -eq 'ReferenceTrace') {' -Trace'} else {''}
      Send-Text ('powershell.exe -NoProfile -NoExit -ExecutionPolicy Bypass -File "'+$hook.guestDirectory+'\run.ps1"'+$traceArgument)
    }
    Send-Key 'TypeKey' 13
    Start-Sleep -Seconds 8
 }
 'AdminLogin' {
    Click-Guest 135 199
    Click-Guest 510 230
    foreach ($row in @(655,683)) {
      Click-Guest 530 $row
      Send-Key 'PressKey' 17
      try {Send-Key 'TypeKey' 65} finally {Send-Key 'ReleaseKey' 17}
      Send-GameText 'admin'
    }
    Click-Guest 716 723
    Start-Sleep -Seconds 4
 }
 {$_ -in @('NativeServer','NativeClient','NativeAlias','NativeGm','NativePm','NativeLocale','NativeEnglish','NativeReport','NativeWorld','NativeRescue','NativeEquipment','NativeExport','NativeExportResume','NativeProgressInspect','NativeProgress','NativeUiLogin','NativeUiCommand','NativeUiClick')} {
    $native=Get-Content (Join-Path $output 'interactive/native-transfer.json') -Raw | ConvertFrom-Json
    if (-not $native.ok -or $native.vmName -ne $VmName -or $native.guestDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Expected verified native guest transfer.'}
    $guestName='run-native-server-'+[Guid]::NewGuid().ToString('N')+'.ps1'
    $source=switch ($Action) {
'NativeServer' {'guest-native-server.ps1'};'NativeClient' {'guest-native-client.ps1'};'NativeAlias' {'guest-native-alias.ps1'};{$_ -in @('NativeGm','NativePm')} {'guest-native-maintenance.ps1'};'NativeLocale' {'guest-native-locale.ps1'};'NativeEnglish' {'guest-native-english.ps1'};'NativeReport' {'guest-native-report.ps1'};'NativeWorld' {'guest-native-world-report.ps1'};'NativeRescue' {'guest-native-rescue.ps1'};'NativeEquipment' {'guest-native-equipment.ps1'};'NativeExport' {'guest-native-export.ps1'};'NativeExportResume' {'guest-native-export.ps1'};{$_ -in @('NativeProgressInspect','NativeProgress')} {'guest-native-progress.ps1'};{$_ -in @('NativeUiLogin','NativeUiCommand','NativeUiClick')} {'guest-native-ui.ps1'}}
    if ($Action -in @('NativeServer','NativeRescue','NativeExport','NativeExportResume','NativeEnglish')) {Copy-VMFile -VM $vm -SourcePath (Join-Path $PSScriptRoot 'guest-native-settings.ps1') -DestinationPath ($native.guestDirectory+'\guest-native-settings.ps1') -FileSource Host -CreateFullPath -Force}
    if ($Action -in @('NativeServer','NativeExport','NativeExportResume')) {Copy-VMFile -VM $vm -SourcePath (Join-Path $PSScriptRoot 'guest-native-creatures.ps1') -DestinationPath ($native.guestDirectory+'\guest-native-creatures.ps1') -FileSource Host -CreateFullPath -Force}
    if ($Action -eq 'NativeEquipment') {Copy-VMFile -VM $vm -SourcePath (Join-Path $repo 'tools/server-lab/admin-equipment.sql') -DestinationPath ($native.guestDirectory+'\admin-equipment.sql') -FileSource Host -CreateFullPath -Force}
    Copy-VMFile -VM $vm -SourcePath (Join-Path $PSScriptRoot $source) -DestinationPath ($native.guestDirectory+'\'+$guestName) -FileSource Host -CreateFullPath
    Send-Key 'PressKey' 91
    try {Send-Key 'TypeKey' 82} finally {Send-Key 'ReleaseKey' 91}
    Start-Sleep -Seconds 2
    $roleArgument=switch ($Action) {

     'NativeServer' {' -NoClient'}
     'NativeReport' {' -Page '+$Page}
     'NativeWorld' {' -Page '+$Page}
     'NativeExportResume' {' -ResumeTransfer'}
     'NativePm' {' -Role PM'}
     'NativeProgress' {' -Apply'}
     'NativeUiCommand' {if ($Text -notmatch '^/[a-zA-Z0-9 \[\]]{1,254}$') {throw 'Expected a bounded staff command.'};' -Action Command -X '+$X+' -Y '+$Y+' -Text "'+$Text+'"'}
     'NativeUiClick' {' -Action Click -X '+$X+' -Y '+$Y}
     default {''}
    }
    Send-Text ('powershell.exe -NoProfile -NoExit -ExecutionPolicy Bypass -File "'+$native.guestDirectory+'\'+$guestName+'"'+$roleArgument)
    Send-Key 'TypeKey' 13
    Start-Sleep -Seconds 8
 }
 'Launch' {
    if ($transfer.vmName -ne $VmName -or $transfer.guestDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\5065-[a-f0-9]{12}$') { throw 'Guest identity mismatch.' }
    $guestName='console-launch-'+[Guid]::NewGuid().ToString('N')+'.ps1'
    Copy-VMFile -VM $vm -SourcePath (Join-Path $PSScriptRoot 'guest-console-launch.ps1') -DestinationPath ($transfer.guestDirectory+'\'+$guestName) -FileSource Host -CreateFullPath
    Send-Key 'PressKey' 91
    try { Send-Key 'TypeKey' 82 } finally { Send-Key 'ReleaseKey' 91 }
    Start-Sleep -Seconds 2
    Send-Text ('powershell.exe -NoProfile -NoExit -ExecutionPolicy Bypass -File "'+$transfer.guestDirectory+'\'+$guestName+'"')
    Send-Key 'TypeKey' 13
    Start-Sleep -Seconds 8
 }
 'Click' {
    Click-Guest $X $Y
 }
 'StaffCommand' {
    if ($Text -notmatch '^/[a-zA-Z0-9 ~]+$') {throw 'Expected one bounded ASCII private-lab staff command.'}
    Click-Guest $X $Y
    Send-Key 'PressKey' 17
    try {Send-Key 'TypeKey' 65} finally {Send-Key 'ReleaseKey' 17}
    Send-GameText $Text
    Send-Key 'TypeKey' 13
    Start-Sleep -Seconds 2
 }
 'Enter' { Send-Key 'TypeKey' 13 }
 'Consent' {Send-Key 'PressKey' 18;try {Send-Key 'TypeKey' 89} finally {Send-Key 'ReleaseKey' 18}}
 'Tab' { Send-Key 'TypeKey' 9 }
 'TaskSwitch' {Send-Key 'PressKey' 18;try {Send-Key 'TypeKey' 9} finally {Send-Key 'ReleaseKey' 18}}
 'CloseForeground' {Send-Key 'PressKey' 18;try {Send-Key 'TypeKey' 115} finally {Send-Key 'ReleaseKey' 18}}
 'Escape' { Send-Key 'TypeKey' 27 }
 'Admin' { Send-Text 'admin' }
 'GmName' { Send-Text '[GM]Admin' }
}
Start-Sleep -Seconds 2
& (Join-Path $PSScriptRoot 'inspect-original-vm.ps1') -VmName $VmName -OutputDirectory $output -CaptureScreen -CaptureWidth 1024 -CaptureHeight 768
