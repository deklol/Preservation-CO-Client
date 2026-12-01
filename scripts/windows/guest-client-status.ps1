# Run only inside the prepared disposable reference VM.
[CmdletBinding()]
param([switch]$RepairControls)
$ErrorActionPreference='Stop'
if (-not $PSScriptRoot.StartsWith('C:\Users\Public\Documents\ConquerLab\5065-',[StringComparison]::OrdinalIgnoreCase)) { throw 'Run only inside the prepared reference guest directory.' }
$config=Get-Content -Raw (Join-Path $PSScriptRoot 'guest-config.json') | ConvertFrom-Json
if ($config.schema -ne 1 -or -not $config.networkDisconnected) { throw 'Expected the isolated reference-guest profile.' }
$client=Join-Path $PSScriptRoot 'client'
if ($RepairControls) {
    if ([Environment]::Is64BitOperatingSystem) { throw 'This dependency repair is scoped to the 32-bit reference guest.' }
    $identity=[Security.Principal.WindowsIdentity]::GetCurrent()
    $principal=New-Object Security.Principal.WindowsPrincipal($identity)
    if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        Start-Process powershell.exe -Verb RunAs -ArgumentList @('-NoProfile','-NoExit','-ExecutionPolicy','Bypass','-File',('"'+$PSCommandPath+'"'),'-RepairControls')
        return
    }
    $expected=@{
        'Conquer.exe'='97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89'
        'Flash.ocx'='94058fe5343d8d76d313998e1db44a0bedd47184b132fa6c3ace021cb665d703'
        'zftqat\TABCTL32.OCX'='d10a197fd53e65dc910ca4aed86cb674c613ff14ce6436d1a445bb27a7a499e0'
        'zftqat\MSINET.OCX'='e55627932120be87c7950383a75a5712b0ff2c00b8d18169195ad35bc2502fc2'
    }
    foreach ($name in $expected.Keys) {
        $stream=[IO.File]::OpenRead((Join-Path $client $name)); $sha=[Security.Cryptography.SHA256]::Create()
        try { $digest=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant() }
        finally { $stream.Dispose(); $sha.Dispose() }
        if ($digest -ne $expected[$name]) { throw "Reference identity mismatch: $name" }
    }
    foreach ($process in @(Get-Process -Name Conquer,TQAT -ErrorAction SilentlyContinue)) {
        if ($process.Path -eq (Join-Path $client 'Conquer.exe') -or $process.Path -eq (Join-Path $client 'zftqat\TQAT.exe')) { Stop-Process -Id $process.Id }
    }
    foreach ($name in @('zftqat\TABCTL32.OCX','zftqat\MSINET.OCX','Flash.ocx')) {
        Write-Host "Registering bundled reference control in disposable guest: $name"
        $registration=Start-Process (Join-Path $env:WINDIR 'System32\regsvr32.exe') -ArgumentList @('/s',('"'+(Join-Path $client $name)+'"')) -Wait -PassThru
        Add-Content (Join-Path $PSScriptRoot 'control-registration.log') "$name exit=$($registration.ExitCode)"
        if ($registration.ExitCode -ne 0) { throw "Control registration failed: $name" }
    }
    Start-Process (Join-Path $client 'Conquer.exe') -ArgumentList 'blacknull' -WorkingDirectory $client
    Start-Sleep -Seconds 10
}
Write-Host 'Original-client process status:'
Get-Process -Name Conquer,TQAT -ErrorAction SilentlyContinue |
    Select-Object Id,ProcessName,Responding,MainWindowTitle,MainWindowHandle,CPU |
    Format-List | Out-Host
Write-Host 'Recent bootstrap output:'
Get-Content -LiteralPath (Join-Path $PSScriptRoot 'client-bootstrap.log') -Tail 12 | Out-Host
Write-Host 'Application-local Flash manifest present:' (Test-Path (Join-Path $client 'Conquer.exe.manifest'))
$flash=[Microsoft.Win32.Registry]::ClassesRoot.OpenSubKey('CLSID\{D27CDB6E-AE6D-11CF-96B8-444553540000}\InprocServer32')
if ($flash) { try { Write-Host 'Current registered Flash control:' $flash.GetValue('') } finally { $flash.Dispose() } }
if (Test-Path (Join-Path $PSScriptRoot 'control-registration.log')) { Get-Content (Join-Path $PSScriptRoot 'control-registration.log') | Out-Host }
