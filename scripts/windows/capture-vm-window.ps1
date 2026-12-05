# Capture only the named VM Connection window, including its enhanced session.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$VmName,
    [string]$OutputDirectory='private-validation/hyper-v/win81'
)
$ErrorActionPreference='Stop'
$repository=[IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
if (-not [IO.Path]::IsPathRooted($OutputDirectory)) { $OutputDirectory=Join-Path $repository $OutputDirectory }
$output=[IO.Path]::GetFullPath($OutputDirectory)
if (-not $output.StartsWith((Join-Path $repository 'private-validation')+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase)) { throw 'Use a private-validation subdirectory.' }
$windows=@(Get-Process vmconnect -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle.StartsWith($VmName+' on ',[StringComparison]::OrdinalIgnoreCase) })
if ($windows.Count -ne 1) { throw 'Expected exactly one visible VM Connection window for the named guest.' }
Add-Type -AssemblyName System.Drawing
if (-not ('ReferenceVmWindowCapture' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class ReferenceVmWindowCapture {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left,Top,Right,Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window,out Rect rect);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window,IntPtr dc,uint flags);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);
}
'@
}
$window=$windows[0]
if ([ReferenceVmWindowCapture]::IsIconic($window.MainWindowHandle)) { throw 'Restore the VM Connection window before capturing.' }
$rect=New-Object ReferenceVmWindowCapture+Rect
if (-not [ReferenceVmWindowCapture]::GetWindowRect($window.MainWindowHandle,[ref]$rect)) { throw 'Cannot read VM window bounds.' }
$width=$rect.Right-$rect.Left; $height=$rect.Bottom-$rect.Top
if ($width -lt 16 -or $height -lt 16 -or $width -gt 8192 -or $height -gt 8192) { throw 'Unexpected VM window dimensions.' }
New-Item -ItemType Directory -Force -Path $output | Out-Null
$path=Join-Path $output ('vm-enhanced-window-'+[Guid]::NewGuid().ToString('N')+'.png')
$bitmap=New-Object Drawing.Bitmap($width,$height)
$graphics=[Drawing.Graphics]::FromImage($bitmap)
try {
    $dc=$graphics.GetHdc()
    try { if (-not [ReferenceVmWindowCapture]::PrintWindow($window.MainWindowHandle,$dc,2)) { throw 'VM window capture failed; no desktop-wide fallback is used.' } }
    finally { $graphics.ReleaseHdc($dc) }
    $bitmap.Save($path,[Drawing.Imaging.ImageFormat]::Png)
} finally { $graphics.Dispose(); $bitmap.Dispose() }
[ordered]@{schema=1;vmName=$VmName;windowTitle=$window.MainWindowTitle;processId=$window.Id;png=$path;width=$width;height=$height;guestInputSent=$false} |
    ConvertTo-Json | Set-Content -LiteralPath (Join-Path $output 'vm-enhanced-capture.json')
Write-Output $path
