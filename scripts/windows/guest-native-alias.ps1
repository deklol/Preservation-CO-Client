# A same-VM endpoint excluded from source/DNS registration; no binary hooks.
[CmdletBinding()]param()
$ErrorActionPreference='Stop'
if (-not $PSScriptRoot.StartsWith('C:\Users\Public\Documents\ConquerLab\native-server-',[StringComparison]::OrdinalIgnoreCase)) {throw 'Prepared native guest root required.'}
$principal=New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
 Start-Process powershell.exe -Verb RunAs -ArgumentList @('-NoProfile','-NoExit','-ExecutionPolicy','Bypass','-File',('"'+$PSCommandPath+'"'))
 return
}
Add-Type -TypeDefinition @'
using System;using System.Text;using System.Collections.Generic;using System.Runtime.InteropServices;
public static class NativeLocalAddresses {
 [DllImport("ws2_32.dll")] static extern int WSAStartup(ushort version,byte[] data);
 [DllImport("ws2_32.dll")] static extern int WSACleanup();
 [DllImport("ws2_32.dll")] static extern int gethostname(StringBuilder name,int length);
 [DllImport("ws2_32.dll",CharSet=CharSet.Ansi)] static extern IntPtr gethostbyname(string name);
 public static string[] Read() {
  if(IntPtr.Size!=4)throw new Exception("32-bit reference guest required");
  if(WSAStartup(0x202,new byte[512])!=0)throw new Exception("Winsock initialization failed");
  try {var host=new StringBuilder(256);if(gethostname(host,256)!=0)throw new Exception("Hostname unavailable");var entry=gethostbyname(host.ToString());if(entry==IntPtr.Zero)throw new Exception("Local host entry unavailable");var list=Marshal.ReadIntPtr(entry,12);var values=new List<string>();for(int i=0;i<64;i++){var address=Marshal.ReadIntPtr(list,i*4);if(address==IntPtr.Zero)break;var b=new byte[4];Marshal.Copy(address,b,0,4);values.Add(String.Join(".",b));}return values.ToArray();}finally{WSACleanup();}
 }
}
'@
$config=Get-Content (Join-Path $PSScriptRoot 'native-config.json') -Raw | ConvertFrom-Json
$runtime=Get-Content (Join-Path $PSScriptRoot 'native-runtime.json') -Raw | ConvertFrom-Json
if (-not $runtime.gameReady -or -not $runtime.accountReady) {throw 'Native server is not ready.'}
$adapter=@(Get-NetAdapter | Where-Object {$_.MacAddress.Replace('-','') -eq '00155DF7E705'})
if ($adapter.Count -ne 1) {throw 'Expected exact lab network adapter.'}
$before=@([NativeLocalAddresses]::Read());Write-Host ('Legacy hostname addresses before: '+($before -join ', '))
$created=$false
if (-not (Get-NetIPAddress -InterfaceIndex $adapter[0].ifIndex -IPAddress '10.50.65.3' -ErrorAction SilentlyContinue)) {
 New-NetIPAddress -InterfaceIndex $adapter[0].ifIndex -IPAddress '10.50.65.3' -PrefixLength 24 -SkipAsSource $true | Out-Null
 $created=$true
}
Start-Sleep -Seconds 3
$after=@([NativeLocalAddresses]::Read());Write-Host ('Legacy hostname addresses after: '+($after -join ', '))
if ($after -contains '10.50.65.3') {
 if ($created) {Remove-NetIPAddress -InterfaceIndex $adapter[0].ifIndex -IPAddress '10.50.65.3' -Confirm:$false}
 throw 'The legacy hostname API enumerates this alias too; alias rolled back, client/account settings preserved.'
}
$exe=Join-Path $PSScriptRoot 'legacy-account.exe'
foreach ($process in @(Get-Process legacy-account -ErrorAction SilentlyContinue)) {if ($process.Path -eq $exe) {Stop-Process -Id $process.Id}}
$account=Start-Process $exe -ArgumentList @('10.50.65.3',("$($runtime.accountId)")) -WorkingDirectory $PSScriptRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $PSScriptRoot 'account-alias.log') -RedirectStandardError (Join-Path $PSScriptRoot 'account-alias-error.log')
Start-Sleep -Seconds 2
if ($account.HasExited) {throw 'Alias account fixture failed to start.'}
$runtime.address='10.50.65.3';$runtime.processes=@($runtime.processes | Where-Object name -ne 'account')+@(@{name='account';pid=$account.Id;path=$exe;startUtc=$account.StartTime.ToUniversalTime().ToString('o')})
$runtime | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $PSScriptRoot 'native-runtime.json')
$client=$config.clientDirectory;$path=Join-Path $client 'Server.dat';$encoding=[Text.Encoding]::GetEncoding(28591)
Copy-Item -LiteralPath $path -Destination (Join-Path $PSScriptRoot 'Server.dat.before-alias')
$text=$encoding.GetString([IO.File]::ReadAllBytes($path));$text=[regex]::Replace($text,'(?m)^(Ip\d+=)[^\r\n]*',{param($match) $match.Groups[1].Value+'10.50.65.3'});[IO.File]::WriteAllBytes($path,$encoding.GetBytes($text))
foreach ($process in @(Get-Process Conquer -ErrorAction SilentlyContinue)) {if ($process.Path -eq (Join-Path $client 'Conquer.exe')) {Stop-Process -Id $process.Id}}
Write-Host 'Same-VM alias is absent from the exact legacy hostname enumeration. Starting original client without a loader.'
Start-Process (Join-Path $client 'Conquer.exe') -ArgumentList 'blacknull' -WorkingDirectory $client
