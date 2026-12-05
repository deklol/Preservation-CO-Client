[CmdletBinding()]
param([string]$VmName='Win8.1Pro32bit',[switch]$Stop,[switch]$RestartRelay)
$ErrorActionPreference='Stop'
Import-Module Hyper-V
$repo=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$output=Join-Path $repo 'private-validation/hyper-v/win81/interactive'
New-Item -ItemType Directory -Force -Path $output | Out-Null
$reportPath=Join-Path $output 'network.json'
$switchName='Preservation-Client-Lab'
$ruleName='Preservation-Client-Lab-GamePorts'
$binary=Join-Path $output 'client-tools-relay.exe'
if ($Stop -and $RestartRelay) { throw 'Select one relay action.' }
if ($RestartRelay) {
    $report=Get-Content $reportPath -Raw | ConvertFrom-Json
    if (-not $report.ok -or $report.vmName -ne $VmName -or (Get-VMSwitch -Name $report.switchName).SwitchType.ToString() -ne 'Internal') { throw 'Expected the prepared host-only lab.' }
    $built=Join-Path $repo 'dist/tools/windows-x64/client-tools.exe'
    $digest=(Get-FileHash $built -Algorithm SHA256).Hash.ToLowerInvariant()
    $binary=Join-Path $output ('client-tools-relay-'+$digest.Substring(0,12)+'.exe')
    if (-not (Test-Path $binary)) { Copy-Item -LiteralPath $built -Destination $binary }
    if ((Get-FileHash $binary -Algorithm SHA256).Hash.ToLowerInvariant() -ne $digest) { throw 'Relay binary identity mismatch.' }
    $savedBinary=if ($report.PSObject.Properties['relayBinary']) { $report.relayBinary } else { $built }
    $relay=Get-Process -Id $report.relayPid -ErrorAction SilentlyContinue
    if ($relay) {
        if ($relay.Path -ne $savedBinary -or $relay.StartTime.ToUniversalTime().ToString('o') -ne $report.relayStartUtc) { throw 'Saved relay process identity changed.' }
        Stop-Process -Id $relay.Id
    }
    Get-NetFirewallRule -Name $ruleName | Get-NetFirewallApplicationFilter | Set-NetFirewallApplicationFilter -Program $binary | Out-Null
    $suffix=[DateTime]::UtcNow.ToString('yyyyMMddHHmmss')
    $relay=Start-Process -FilePath $binary -ArgumentList @('lab-relay','10.50.65.1','10.50.65.2') -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $output ('relay-'+$suffix+'.log')) -RedirectStandardError (Join-Path $output ('relay-'+$suffix+'-error.log'))
    $report.relayPid=$relay.Id;$report.relayStartUtc=$relay.StartTime.ToUniversalTime().ToString('o')
    $report | Add-Member -NotePropertyName relayBinary -NotePropertyValue $binary -Force
    $report | ConvertTo-Json -Depth 5 | Set-Content $reportPath
    Write-Output 'Relay restarted from a private immutable copy; build exports are no longer locked.'
    return
}
if ($Stop) {
    $report=Get-Content $reportPath -Raw | ConvertFrom-Json
    if ($report.vmName -ne $VmName) { throw 'VM does not match saved lab.' }
    $relay=Get-Process -Id $report.relayPid -ErrorAction SilentlyContinue
    $savedBinary=if ($report.PSObject.Properties['relayBinary']) { $report.relayBinary } else { Join-Path $repo 'dist/tools/windows-x64/client-tools.exe' }
    if ($relay -and $relay.Path -eq $savedBinary -and $relay.StartTime.ToUniversalTime().ToString('o') -eq $report.relayStartUtc) { Stop-Process -Id $relay.Id }
    Get-NetFirewallRule -Name $ruleName -ErrorAction SilentlyContinue | Remove-NetFirewallRule
    $report | Add-Member -NotePropertyName stopped -NotePropertyValue $true -Force
    $report | ConvertTo-Json -Depth 5 | Set-Content $reportPath
    Write-Output 'Relay stopped and scoped firewall rule removed. VM remains on its isolated host-only switch.'
    return
}
if (Test-Path $reportPath) { throw 'Preserve the existing interactive network report before another setup.' }
if (Get-VMSwitch -Name $switchName -ErrorAction SilentlyContinue) { throw 'Reserved switch name already exists; not reused without provenance.' }
if (Get-NetFirewallRule -Name $ruleName -ErrorAction SilentlyContinue) { throw 'Reserved firewall rule already exists.' }
if (Get-NetRoute -DestinationPrefix '10.50.65.0/24' -ErrorAction SilentlyContinue) { throw 'Lab subnet already routed; choose another explicit profile.' }
$vm=Get-VM -Name $VmName
if ($vm.State.ToString() -ne 'Running') { throw 'Reference VM must be running.' }
$adapters=@(Get-VMNetworkAdapter -VM $vm)
if ($adapters.Count -ne 1 -or $adapters[0].SwitchName) { throw 'Expected one disconnected reference VM adapter.' }
$built=Join-Path $repo 'dist/tools/windows-x64/client-tools.exe'
if (-not (Test-Path $built)) { throw 'Build Windows tools first.' }
Copy-Item -LiteralPath $built -Destination $binary
$checkpoint=Checkpoint-VM -VM $vm -SnapshotName ('Before-interactive-lab-'+[DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss')) -Passthru
$report=[ordered]@{schema=1;vmName=$VmName;checkpointId=$checkpoint.Id.ToString();switchName=$switchName;switchType='Internal';hostAddress='10.50.65.1';guestAddress='10.50.65.2';guestMac=$adapters[0].MacAddress;originalNetwork=@($adapters | Select-Object Name,SwitchName,MacAddress);internetRouteAdded=$false;relayPid=$null;relayStartUtc=$null;ok=$false}
function Save-Report { $report | ConvertTo-Json -Depth 5 | Set-Content $reportPath }
Save-Report
try {
    New-VMSwitch -Name $switchName -SwitchType Internal | Out-Null
    $hostAdapter=Get-NetAdapter -Name ('vEthernet ('+$switchName+')')
    New-NetIPAddress -InterfaceIndex $hostAdapter.ifIndex -IPAddress '10.50.65.1' -PrefixLength 24 | Out-Null
    Connect-VMNetworkAdapter -VMNetworkAdapter $adapters[0] -SwitchName $switchName
    New-NetFirewallRule -Name $ruleName -DisplayName $ruleName -Direction Inbound -Action Allow -Protocol TCP -LocalAddress '10.50.65.1' -RemoteAddress '10.50.65.2' -LocalPort 9958,5816 -InterfaceAlias $hostAdapter.Name -Program $binary -Profile Any | Out-Null
    $relay=Start-Process -FilePath $binary -ArgumentList @('lab-relay','10.50.65.1','10.50.65.2') -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $output 'relay.log') -RedirectStandardError (Join-Path $output 'relay-error.log')
    $report.relayPid=$relay.Id;$report.relayStartUtc=$relay.StartTime.ToUniversalTime().ToString('o');$report['relayBinary']=$binary
    Start-Sleep -Seconds 2
    if ($relay.HasExited) { throw 'Private relay failed to stay running; inspect its log.' }
    $transfer=Get-Content (Join-Path $output '../vm-transfer.json') -Raw | ConvertFrom-Json
    $guestScript=Join-Path $repo 'scripts/windows/guest-connect-private-lab.ps1'
    Copy-VMFile -VM $vm -SourcePath $guestScript -DestinationPath ($transfer.guestDirectory+'\connect-private-lab.ps1') -FileSource Host -CreateFullPath
    $guestConfig=Join-Path $output 'private-network.json'
    @{schema=1;macAddress=$adapters[0].MacAddress;guestAddress='10.50.65.2';serverAddress='10.50.65.1'} | ConvertTo-Json | Set-Content $guestConfig
    Copy-VMFile -VM $vm -SourcePath $guestConfig -DestinationPath ($transfer.guestDirectory+'\private-network.json') -FileSource Host -CreateFullPath
    $report.ok=$true;Save-Report
    Write-Output 'Isolated host-only switch and guest-scoped relay ready; guest network configuration script transferred.'
} catch { $report['error']=$_.Exception.Message;Save-Report;throw }
