# Windows PowerShell 5.1 administrator; transfers only our rebuilt Rust tools.
[CmdletBinding()]param([string]$VmName='Win8.1Pro32bit')
$ErrorActionPreference='Stop'
Import-Module Hyper-V
$repo=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$output=Join-Path $repo 'private-validation/hyper-v/win81/interactive'
$native=Get-Content (Join-Path $output 'native-transfer.json') -Raw | ConvertFrom-Json
$network=Get-Content (Join-Path $output 'network.json') -Raw | ConvertFrom-Json
$vm=Get-VM -Name $VmName;$adapters=@(Get-VMNetworkAdapter -VM $vm)
if (-not $native.ok -or $native.vmName -ne $VmName -or -not $network.ok -or $network.vmName -ne $VmName -or $vm.State.ToString() -ne 'Running' -or $adapters.Count -ne 1 -or $adapters[0].SwitchName -ne $network.switchName -or (Get-VMSwitch -Name $network.switchName).SwitchType.ToString() -ne 'Internal' -or $native.guestDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Expected prepared, running host-only native reference VM.'}
$id=[Guid]::NewGuid().ToString('N')
$guest=$native.guestDirectory+'\reference-hook-'+$id
$metadata=Join-Path $output ('hook-transfer-'+$id+'.json')
$files=@()
foreach ($name in @('reference-launcher.exe','reference_hook.dll')) {
 $path=Join-Path $repo ('dist/tools/windows-x86/reference-hook/'+$name)
 $files+=@{name=$name;sha256=(Get-FileHash $path -Algorithm SHA256).Hash.ToLowerInvariant()}
 Copy-VMFile -VM $vm -SourcePath $path -DestinationPath ($guest+'\'+$name) -FileSource Host -CreateFullPath
}
@{schema=1;vmName=$VmName;guestDirectory=$guest;files=$files} | ConvertTo-Json -Depth 4 | Set-Content $metadata
Copy-VMFile -VM $vm -SourcePath $metadata -DestinationPath ($guest+'\transfer.json') -FileSource Host -CreateFullPath
Copy-VMFile -VM $vm -SourcePath (Join-Path $PSScriptRoot 'guest-reference-hook.ps1') -DestinationPath ($guest+'\run.ps1') -FileSource Host -CreateFullPath
Copy-VMFile -VM $vm -SourcePath (Join-Path $PSScriptRoot 'guest-reference-hook-status.ps1') -DestinationPath ($guest+'\status.ps1') -FileSource Host -CreateFullPath
Copy-Item -LiteralPath $metadata -Destination (Join-Path $output 'hook-transfer.json') -Force
Write-Output ('Transferred rebuilt Rust reference hook to '+$guest)
