# GUI input only inside the prepared guest, targeting its verified reference client.
[CmdletBinding()]param([ValidateSet('Login','Command','Click')][string]$Action='Login',[string]$Text,[int]$X,[int]$Y)
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest directory required.'}
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
$client=Join-Path $config.clientDirectory 'Conquer.exe'
if ($config.clientDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\5065-[a-f0-9]{12}\\client$') {throw 'Unexpected client directory.'}
$processes=@(Get-Process Conquer -ErrorAction SilentlyContinue | Where-Object {$_.Path -eq $client -and $_.SessionId -eq (Get-Process -Id $PID).SessionId})
if ($processes.Count -ne 1) {throw 'Expected exactly one prepared reference client in this guest session.'}
$stream=[IO.File]::OpenRead($client);$sha=[Security.Cryptography.SHA256]::Create()
try {$hash=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$sha.Dispose()}
if ($hash -ne '97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89') {throw 'Unexpected reference executable.'}
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class ReferenceInput {
 [StructLayout(LayoutKind.Sequential)] public struct Point {public int X,Y;}
 [StructLayout(LayoutKind.Sequential)] public struct Rect {public int Left,Top,Right,Bottom;}
 [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr window,out Rect rect);
 [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr window,ref Point point);
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
 [DllImport("user32.dll")] public static extern void mouse_event(uint flags,uint dx,uint dy,uint data,UIntPtr extra);
 [DllImport("user32.dll")] public static extern void keybd_event(byte key,byte scan,uint flags,UIntPtr extra);
}
'@
$window=$processes[0].MainWindowHandle
if ($window -eq [IntPtr]::Zero) {throw 'The reference client has no main window.'}
[void][ReferenceInput]::SetForegroundWindow($window)
Start-Sleep -Milliseconds 600
if ([ReferenceInput]::GetForegroundWindow() -ne $window) {throw 'Could not focus the prepared reference client; no input sent.'}
$rect=New-Object ReferenceInput+Rect
[void][ReferenceInput]::GetClientRect($window,[ref]$rect)
function Focus-Check {if ([ReferenceInput]::GetForegroundWindow() -ne $window) {throw 'Reference-client focus changed; input stopped.'}}
function Key([byte]$Code) {
 Focus-Check
 [ReferenceInput]::keybd_event($Code,0,0,[UIntPtr]::Zero)
 try {Start-Sleep -Milliseconds 120} finally {[ReferenceInput]::keybd_event($Code,0,2,[UIntPtr]::Zero)}
 Start-Sleep -Milliseconds 80
}
function Click([int]$Horizontal,[int]$Vertical) {
 Focus-Check
 if ($Horizontal -lt 0 -or $Horizontal -ge $rect.Right -or $Vertical -lt 0 -or $Vertical -ge $rect.Bottom) {throw 'Click outside the reference client.'}
 $point=New-Object ReferenceInput+Point;$point.X=$Horizontal;$point.Y=$Vertical
 [void][ReferenceInput]::ClientToScreen($window,[ref]$point)
 [void][ReferenceInput]::SetCursorPos($point.X,$point.Y)
 Start-Sleep -Milliseconds 250
 [ReferenceInput]::mouse_event(2,0,0,0,[UIntPtr]::Zero)
 try {Start-Sleep -Milliseconds 180} finally {[ReferenceInput]::mouse_event(4,0,0,0,[UIntPtr]::Zero)}
 Start-Sleep -Milliseconds 350
}
function Type-Game([string]$Value) {
 foreach ($character in $Value.ToCharArray()) {
  $shift=$character -cmatch '[A-Z]'
  if ($character -match '[a-zA-Z0-9]') {$code=[byte][char]([string]$character).ToUpperInvariant()}
  elseif ($character -eq '/') {$code=191}
  elseif ($character -eq ' ') {$code=32}
  elseif ($character -eq '[') {$code=219}
  elseif ($character -eq ']') {$code=221}
  else {throw 'Unsupported reference input character.'}
  if ($shift) {[ReferenceInput]::keybd_event(16,0,0,[UIntPtr]::Zero)}
  try {Key $code} finally {if ($shift) {[ReferenceInput]::keybd_event(16,0,2,[UIntPtr]::Zero)}}
 }
}
switch ($Action) {
 'Login' {
  if ($rect.Right -ne 1024 -or $rect.Bottom -ne 768) {throw 'Expected the observed 1024x768 original login.'}
  # Dismiss the observed login validation modal, then interact with the unchanged Flash UI.
  Click 510 428
  Click 135 199
  Click 510 230
  foreach ($row in @(655,683)) {
   Click 530 $row
   [ReferenceInput]::keybd_event(17,0,0,[UIntPtr]::Zero)
   try {Key 65} finally {[ReferenceInput]::keybd_event(17,0,2,[UIntPtr]::Zero)}
   Type-Game 'admin'
  }
  Click 716 723
 }
 'Command' {
  if ($Text -notmatch '^/[a-zA-Z0-9 \[\]]{1,254}$') {throw 'Expected one bounded private-lab command.'}
  # World mode tracks its own DirectInput cursor. Enter focuses chat without
  # assuming that the Windows cursor and the game cursor have the same position.
  Key 13
  Start-Sleep -Milliseconds 300
  Type-Game $Text
  Key 13
 }
 'Click' {Click $X $Y}
}
Write-Host ('Prepared reference input completed: '+$Action)
