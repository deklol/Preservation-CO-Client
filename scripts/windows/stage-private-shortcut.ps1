[CmdletBinding()]param([string]$VmName='Win8.1Pro32bit',[ValidateRange(1,20)][int]$Revision=2,[switch]$UseConsole)
$ErrorActionPreference='Stop'
Import-Module Hyper-V
$repo=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$output=Join-Path $repo 'private-validation/hyper-v/win81/interactive'
$network=Get-Content (Join-Path $output 'network.json') -Raw | ConvertFrom-Json
$transfer=Get-Content (Join-Path $output '../vm-transfer.json') -Raw | ConvertFrom-Json
if (-not $network.ok -or $network.vmName -ne $VmName -or $transfer.vmName -ne $VmName) { throw 'Expected prepared private network and guest transfer.' }
$vm=Get-VM -Name $VmName
$adapters=@(Get-VMNetworkAdapter -VM $vm)
if ($adapters.Count -ne 1 -or $adapters[0].SwitchName -ne $network.switchName) { throw 'Guest is not on the prepared host-only switch.' }
$shell=New-Object -ComObject WScript.Shell
$scriptName='connect-private-lab-r'+$Revision+'.ps1'
Copy-VMFile -VM $vm -SourcePath (Join-Path $repo 'scripts/windows/guest-connect-private-lab.ps1') -DestinationPath ($transfer.guestDirectory+'\'+$scriptName) -FileSource Host -CreateFullPath
$linkName='Connect Lab '+$Revision+'.lnk'
$path=Join-Path $output $linkName
$link=$shell.CreateShortcut($path)
$link.TargetPath='C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe'
$link.Arguments='-NoProfile -NoExit -ExecutionPolicy Bypass -File "'+$transfer.guestDirectory+'\'+$scriptName+'"'
if ($UseConsole) { $link.Arguments+=' -UseConsole' }
$link.WorkingDirectory=$transfer.guestDirectory
$link.Description='Configure only this prepared guest for the isolated Conquer compatibility lab.'
$link.Save()
Copy-VMFile -VM $vm -SourcePath $path -DestinationPath ('C:\Users\Public\Desktop\'+$linkName) -FileSource Host -CreateFullPath
$adapters | Select-Object Name,SwitchName,IPAddresses | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $output ('guest-adapter-r'+$Revision+'.json'))
Write-Output 'Guest desktop Connect Lab shortcut transferred; no guest typing used.'
