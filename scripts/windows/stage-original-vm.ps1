[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$VmName,
    [string]$LabPath='private-validation/server-lab/run02',
    [string]$OutputDirectory='private-validation/hyper-v/win81',
    [switch]$Launch
)
. (Join-Path $PSScriptRoot 'common.ps1')
Import-Module Hyper-V
$lab=Resolve-ProjectPath $LabPath -MustExist
$output=Resolve-ProjectPath $OutputDirectory
New-Item -ItemType Directory -Force -Path $output | Out-Null
$payload=Get-Content -Raw (Join-Path $lab 'guest-client.json') | ConvertFrom-Json
if ($payload.schema -ne 1 -or $payload.public_source_package -ne $false -or $payload.archive.sha256 -notmatch '^[a-f0-9]{64}$') { throw 'Expected verified private guest payload metadata.' }
$vm=Get-VM -Name $VmName
if ($vm.Name -ne $VmName -or $vm.State.ToString() -ne 'Running') { throw 'Choose the exact name of a running reference VM.' }
$service=Get-VMIntegrationService -VM $vm -Name 'Guest Service Interface'
if (-not $service.Enabled -or $service.PrimaryStatusDescription -ne 'OK') { throw 'Hyper-V guest file transfer must be healthy first.' }
$guestDirectory='C:\Users\Public\Documents\ConquerLab\5065-'+$payload.archive.sha256.Substring(0,12)
$reportPath=Join-Path $output 'vm-transfer.json'
if (Test-Path -LiteralPath $reportPath) { throw 'An existing VM transfer report is present; preserve it and select a new output directory for another staging operation.' }
$adapters=@(Get-VMNetworkAdapter -VM $vm)
$report=[ordered]@{schema=1;vmName=$VmName;guestDirectory=$guestDirectory;archiveSha256=$payload.archive.sha256;
    originalNetwork=@($adapters | Select-Object Name,SwitchName,MacAddress);checkpointId=$null;networkDisconnected=$false;filesTransferred=$false;ok=$false}
function Save-TransferReport { [IO.File]::WriteAllText($reportPath,($report | ConvertTo-Json -Depth 6),[Text.UTF8Encoding]::new($false)) }
Save-TransferReport
try {
    $checkpoint=Checkpoint-VM -VM $vm -SnapshotName ('Original5065-before-test-'+[DateTime]::UtcNow.ToString('yyyyMMdd-HHmmss')) -Passthru
    $report.checkpointId=$checkpoint.Id.ToString()
    Save-TransferReport
    foreach ($adapter in $adapters) { Disconnect-VMNetworkAdapter -VMNetworkAdapter $adapter }
    $report.networkDisconnected=$true
    Save-TransferReport
    Write-Output 'Reference VM checkpoint created and only its network adapters disconnected.'
    $config=Join-Path $output 'guest-config.json'
    [IO.File]::WriteAllText($config,(@{schema=1;archiveSha256=$payload.archive.sha256;networkDisconnected=$true} | ConvertTo-Json),[Text.UTF8Encoding]::new($false))
    foreach ($item in @(
        @{source=(Join-Path $lab 'guest-client.zip');name='client.zip'},
        @{source=(Join-Path $PSScriptRoot 'guest-original-client.ps1');name='run-client.ps1'},
        @{source=$config;name='guest-config.json'}
    )) {
        Copy-VMFile -VM $vm -SourcePath $item.source -DestinationPath ($guestDirectory+'\'+$item.name) -FileSource Host -CreateFullPath
    }
    $report.filesTransferred=$true
    $report.ok=$true
    Save-TransferReport
    Write-Output 'Verified private client payload and bootstrap transferred to the VM.'
    if ($Launch) {
        & (Join-Path $PSScriptRoot 'inspect-original-vm.ps1') -VmName $VmName -OutputDirectory $output -RunOriginalClient -CaptureWidth 1152 -CaptureHeight 720
    }
} catch {
    $report['error']=$_.Exception.Message
    Save-TransferReport
    throw
}
