# Applies only the owner's explicit private-lab settings to a verified native server.
[CmdletBinding()]param([switch]$DisablePunishment,[switch]$VerifyOnly)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
$settingsPath=Join-Path $root 'native-lab-settings.json'
$settings=if ($DisablePunishment) {@{schema=1;disablePunishment=$true}} elseif (Test-Path $settingsPath) {Get-Content $settingsPath -Raw | ConvertFrom-Json} else {return}
if ($settings.schema -ne 1 -or $settings.disablePunishment -ne $true) {throw 'Unexpected explicit lab setting.'}
$runtime=Get-Content (Join-Path $root 'native-runtime.json') -Raw | ConvertFrom-Json
$entry=@($runtime.processes | Where-Object name -eq 'game')
if ($entry.Count -ne 1) {throw 'Expected one recorded native game process.'}
$process=Get-Process -Id $entry[0].pid
$expected=Join-Path $root 'server\GameServer\MsgServer.exe'
if ($process.Path -ne $expected -or $process.StartTime.ToUniversalTime().ToString('o') -ne $entry[0].startUtc) {throw 'Native game process identity changed.'}
$stream=[IO.File]::OpenRead($expected);$sha=[Security.Cryptography.SHA256]::Create()
try {$digest=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$sha.Dispose()}
if ($digest -ne '38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351') {throw 'Original native server binary identity mismatch.'}
if (-not ('NativeLabSetting' -as [type])) {
 Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
public static class NativeLabSetting {
 [DllImport("kernel32.dll",SetLastError=true)] static extern IntPtr OpenProcess(uint access,bool inherit,int pid);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool ReadProcessMemory(IntPtr p,IntPtr a,byte[] b,UIntPtr n,out UIntPtr read);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool WriteProcessMemory(IntPtr p,IntPtr a,byte[] b,UIntPtr n,out UIntPtr written);
 [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr p);
 public static int Read(int pid,long imageBase) {
  IntPtr p=OpenProcess(0x410,false,pid);
  if(p==IntPtr.Zero)throw new Win32Exception();
  try {byte[] b=new byte[1];UIntPtr count;if(!ReadProcessMemory(p,new IntPtr(imageBase+0xf74e7),b,(UIntPtr)1,out count)||count.ToUInt64()!=1)throw new Win32Exception();if(b[0]!=0&&b[0]!=1)throw new Exception("Unexpected native punishment flag");return b[0];}finally{CloseHandle(p);}
 }
 public static int Disable(int pid,long imageBase) {
  IntPtr p=OpenProcess(0x438,false,pid);
  if(p==IntPtr.Zero) throw new Win32Exception();
  try {
   // Initialized writable data flag used by native /punish, never executable code.
   IntPtr address=new IntPtr(imageBase+0xf74e7);
   byte[] b=new byte[1];UIntPtr count;
   if(!ReadProcessMemory(p,address,b,(UIntPtr)1,out count)||count.ToUInt64()!=1) throw new Win32Exception();
   int previous=b[0];if(previous!=0&&previous!=1) throw new Exception("Unexpected native punishment flag");
   b[0]=0;
   if(!WriteProcessMemory(p,address,b,(UIntPtr)1,out count)||count.ToUInt64()!=1) throw new Win32Exception();
   b[0]=255;
   if(!ReadProcessMemory(p,address,b,(UIntPtr)1,out count)||count.ToUInt64()!=1||b[0]!=0) throw new Exception("Punishment setting verification failed");
   return previous;
  } finally {CloseHandle(p);}
 }
}
'@
}
if ($VerifyOnly) {
 if ([NativeLabSetting]::Read($process.Id,$process.MainModule.BaseAddress.ToInt64()) -ne 0) {throw 'Native punishment is currently enabled.'}
 Write-Host 'Native punishment verified disabled (read-only).'
 return
}
$previous=[NativeLabSetting]::Disable($process.Id,$process.MainModule.BaseAddress.ToInt64())
$settings | ConvertTo-Json | Set-Content $settingsPath
$runtime | Add-Member -NotePropertyName punishmentDisabled -NotePropertyValue $true -Force
$runtime | ConvertTo-Json -Depth 6 | Set-Content (Join-Path $root 'native-runtime.json')
@{schema=1;pid=$process.Id;startUtc=$entry[0].startUtc;binarySha256=$digest;flagRva='0xf74e7';before=$previous;after=0;persisted=$true;utc=[DateTime]::UtcNow.ToString('o')} | ConvertTo-Json | Set-Content (Join-Path $root ('punishment-setting-'+[Guid]::NewGuid().ToString('N')+'.json'))
Write-Host ('Native punishment disabled and read back as 0. Previous flag='+$previous+'. Reapplied by prepared native startup; executable unchanged.')
