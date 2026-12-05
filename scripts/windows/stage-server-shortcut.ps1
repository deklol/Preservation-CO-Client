# Host Windows PowerShell 5.1 administrator; copies only to the prepared private VM.
[CmdletBinding()]param([string]$VmName='Win8.1Pro32bit')
$ErrorActionPreference='Stop'
$repo=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$output=Join-Path $repo 'private-validation/hyper-v/win81/interactive'
Start-Transcript -Path (Join-Path $output 'stage-server-shortcut.log') -Append | Out-Null
try {
 Import-Module Hyper-V
 $native=Get-Content (Join-Path $output 'native-transfer.json') -Raw | ConvertFrom-Json
 $network=Get-Content (Join-Path $output 'network.json') -Raw | ConvertFrom-Json
 $hook=Get-Content (Join-Path $output 'hook-transfer.json') -Raw | ConvertFrom-Json
 $vm=Get-VM -Name $VmName
 $adapters=@(Get-VMNetworkAdapter -VM $vm)
 if (-not $native.ok -or -not $network.ok -or $native.vmName -ne $VmName -or $network.vmName -ne $VmName -or $hook.vmName -ne $VmName -or $vm.State.ToString() -ne 'Running' -or $adapters.Count -ne 1 -or $adapters[0].SwitchName -ne $network.switchName -or (Get-VMSwitch -Name $network.switchName).SwitchType.ToString() -ne 'Internal') {throw 'Expected the running prepared private VM.'}
 $root=$native.guestDirectory
 if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$' -or (Split-Path -Parent $hook.guestDirectory) -ne $root -or $hook.guestDirectory -notmatch '\\reference-hook-[a-f0-9]{32}$') {throw 'Unexpected prepared guest paths.'}
 $revision=[Guid]::NewGuid().ToString('N')
 $directory=Join-Path $output ('server-shortcut-'+$revision)
 New-Item -ItemType Directory $directory | Out-Null
 $names=@{bootstrap='server-bootstrap-'+$revision+'.ps1';settings='server-settings-'+$revision+'.ps1';creatures='server-creatures-'+$revision+'.ps1';client='prepare-server-route-'+$revision+'.ps1';start='start-lab-server-'+$revision+'.ps1';vip='account-vip-'+$revision+'.ps1'}
 $files=@()
 foreach ($item in @(
  @{source='guest-native-server.ps1';target=(Join-Path $root $names.bootstrap)},
  @{source='guest-native-settings.ps1';target=(Join-Path $root $names.settings)},
  @{source='guest-native-creatures.ps1';target=(Join-Path $root $names.creatures)},
  @{source='guest-reference-hook.ps1';target=(Join-Path $hook.guestDirectory $names.client)},
  @{source='guest-native-vip.ps1';target=(Join-Path $root $names.vip)},
  @{source='guest-server-desktop.ps1';target=(Join-Path $root $names.start)}
 )) {
  $source=Join-Path $PSScriptRoot $item.source
  $files+=@{path=$item.target;sha256=(Get-FileHash $source -Algorithm SHA256).Hash.ToLowerInvariant()}
  Copy-VMFile -VM $vm -SourcePath $source -DestinationPath $item.target -FileSource Host -CreateFullPath
 }
 $profile=@{schema=1;serverRoot=$root;hookDirectory=$hook.guestDirectory;bootstrapScript=$names.bootstrap;settingsScript=$names.settings;creaturesScript=$names.creatures;clientPrepScript=(Join-Path $hook.guestDirectory $names.client);files=$files}
 $profilePath=Join-Path $directory ([IO.Path]::ChangeExtension($names.start,'.json'))
 $profile | ConvertTo-Json -Depth 6 | Set-Content $profilePath
 Copy-VMFile -VM $vm -SourcePath $profilePath -DestinationPath (Join-Path $root (Split-Path $profilePath -Leaf)) -FileSource Host -CreateFullPath
 $linkPath=Join-Path $directory 'Lab Server.lnk'
 $shell=New-Object -ComObject WScript.Shell
 $link=$shell.CreateShortcut($linkPath)
 $link.TargetPath='C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe'
 $link.Arguments='-NoProfile -NoExit -ExecutionPolicy Bypass -File "'+(Join-Path $root $names.start)+'"'
 $link.WorkingDirectory=$root
 $link.IconLocation=(Join-Path $root 'server\GameServer\MsgServer.exe')+',0'
 $link.Description='Start the prepared local server, check client routing, and disable false bot-jail punishment.'
 $link.Save()
 # Shell Link RunAsUser flag requests the guest administrator consent normally.
 $bytes=[IO.File]::ReadAllBytes($linkPath)
 if ($bytes.Length -lt 0x4c -or [BitConverter]::ToUInt32($bytes,0) -ne 0x4c) {throw 'Unexpected Shell Link header.'}
 [Array]::Copy([BitConverter]::GetBytes(([BitConverter]::ToUInt32($bytes,0x14) -bor 0x2000)),0,$bytes,0x14,4)
 [IO.File]::WriteAllBytes($linkPath,$bytes)
 Copy-VMFile -VM $vm -SourcePath $linkPath -DestinationPath 'C:\Users\Public\Desktop\Lab Server.lnk' -FileSource Host -CreateFullPath -Force
 @{schema=1;ok=$true;vmName=$VmName;guestScript=(Join-Path $root $names.start);vipScript=(Join-Path $root $names.vip);shortcut='C:\Users\Public\Desktop\Lab Server.lnk';profile=$profile;utc=[DateTime]::UtcNow.ToString('o')} | ConvertTo-Json -Depth 8 | Set-Content (Join-Path $output 'server-shortcut-transfer.json')
 Write-Host 'Lab Server desktop shortcut installed in the prepared VM. VIP maintenance is separate from startup.'
} finally {Stop-Transcript | Out-Null}
