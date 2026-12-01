# Posts input only to the identified RDP input child. Never uses global SendKeys.
[CmdletBinding()]
param([string]$VmName='Win8.1Pro32bit',
    [Parameter(Mandatory)][ValidateSet('OpenRun','Desktop','RunSetup','UacYes','Enter','Tab','Admin','GmName','Click')][string]$Action,
    [ValidateRange(0,4096)][int]$X,[ValidateRange(0,4096)][int]$Y)
$ErrorActionPreference='Stop'
$repo=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$windows=@(Get-Process vmconnect | Where-Object { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle.StartsWith($VmName+' on ',[StringComparison]::OrdinalIgnoreCase) })
if ($windows.Count -ne 1) { throw 'Expected exactly one named VM Connection window.' }
if (-not ('ScopedRdpInput' -as [type])) {
Add-Type -TypeDefinition @'
using System;using System.Text;using System.Collections.Generic;using System.Runtime.InteropServices;
public static class ScopedRdpInput {
 public delegate bool Callback(IntPtr h,IntPtr p);
 [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr h,Callback c,IntPtr p);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h,StringBuilder s,int n);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
 [DllImport("user32.dll",SetLastError=true)] public static extern bool PostMessage(IntPtr h,uint message,IntPtr w,IntPtr l);
 [DllImport("user32.dll")] public static extern uint MapVirtualKey(uint key,uint kind);
 [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left,Top,Right,Bottom; }
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h,out Rect r);
 [StructLayout(LayoutKind.Sequential)] public struct Point { public int X,Y; }
 [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h,ref Point p);
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
 public static IntPtr Find(IntPtr parent,uint expected) {
  var found=new List<IntPtr>();Callback cb=(h,p)=>{var s=new StringBuilder(128);GetClassName(h,s,128);uint id;GetWindowThreadProcessId(h,out id);if(s.ToString()=="IHWindowClass" && id==expected)found.Add(h);return true;};
  EnumChildWindows(parent,cb,IntPtr.Zero);if(found.Count!=1)throw new Exception("Expected one RDP input handler in the exact VM process");return found[0];
 }
 public static void Key(IntPtr h,int key,bool down) {
  uint scan=MapVirtualKey((uint)key,0);uint bits=1|(scan<<16);if(key==91)bits|=1u<<24;if(!down)bits|=0xc0000000;
  if(!PostMessage(h,down?0x100u:0x101u,(IntPtr)key,new IntPtr(unchecked((int)bits))))throw new Exception("Scoped key post failed");
 }
 public static void Press(IntPtr h,int key){Key(h,key,true);Key(h,key,false);}
 public static void Text(IntPtr h,string value){foreach(char ch in value){int key;bool shift=false;if(ch>='a'&&ch<='z')key=ch-32;else if(ch>='0'&&ch<='9')key=ch;else switch(ch){case ' ':key=32;break;case '\\':key=220;break;case '.':key=190;break;case '-':key=189;break;case ':':key=186;shift=true;break;case '"':key=222;shift=true;break;case '[':key=219;break;case ']':key=221;break;default:throw new Exception("Unsupported scoped input character");}if(shift)Key(h,16,true);Press(h,key);if(shift)Key(h,16,false);}}
 public static void Click(IntPtr h,int x,int y){Rect r;if(!GetClientRect(h,out r)||x<0||y<0||x>=r.Right||y>=r.Bottom)throw new Exception("Click outside guest input viewport");var point=new Point{X=x,Y=y};if(!ClientToScreen(h,ref point)||!SetCursorPos(point.X,point.Y))throw new Exception("Cannot position VM pointer");var pos=(IntPtr)((y<<16)|x);if(!PostMessage(h,0x200,IntPtr.Zero,pos)||!PostMessage(h,0x201,(IntPtr)1,pos)||!PostMessage(h,0x202,IntPtr.Zero,pos))throw new Exception("Scoped mouse post failed");}
}
'@
}
$window=$windows[0];$target=[ScopedRdpInput]::Find($window.MainWindowHandle,[uint32]$window.Id)
switch ($Action) {
 'Desktop' { [ScopedRdpInput]::Key($target,91,$true);[ScopedRdpInput]::Press($target,68);[ScopedRdpInput]::Key($target,91,$false) }
 'OpenRun' { [ScopedRdpInput]::Key($target,91,$true);[ScopedRdpInput]::Press($target,82);[ScopedRdpInput]::Key($target,91,$false) }
 'RunSetup' {
    $transfer=Get-Content (Join-Path $repo 'private-validation/hyper-v/win81/vm-transfer.json') -Raw | ConvertFrom-Json
    if ($transfer.vmName -ne $VmName -or $transfer.guestDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\5065-[a-f0-9]{12}$') { throw 'Expected saved guest identity.' }
    $command='powershell.exe -noprofile -noexit -executionpolicy bypass -file "'+$transfer.guestDirectory.ToLowerInvariant()+'\connect-private-lab.ps1"'
    [ScopedRdpInput]::Text($target,$command);[ScopedRdpInput]::Press($target,13)
 }
 'UacYes' { [ScopedRdpInput]::Key($target,18,$true);[ScopedRdpInput]::Press($target,89);[ScopedRdpInput]::Key($target,18,$false) }
 'Enter' { [ScopedRdpInput]::Press($target,13) }
 'Tab' { [ScopedRdpInput]::Press($target,9) }
 'Admin' { [ScopedRdpInput]::Text($target,'admin') }
 'GmName' { [ScopedRdpInput]::Text($target,'[gm]admin') }
 'Click' { [ScopedRdpInput]::Click($target,$X,$Y) }
}
Start-Sleep -Seconds 3
& (Join-Path $PSScriptRoot 'capture-vm-window.ps1') -VmName $VmName
