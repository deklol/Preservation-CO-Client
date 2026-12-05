# Run only inside the disposable Windows reference VM. No host paths or credentials.
[CmdletBinding()]
param()
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
$log=Join-Path $root 'client-bootstrap.log'
function Write-ProgressLog([string]$Message) {
    Write-Host $Message
    Add-Content -LiteralPath $log -Value $Message
}
try {
    $config=Get-Content -Raw (Join-Path $root 'guest-config.json') | ConvertFrom-Json
    if ($config.schema -ne 1 -or -not $config.networkDisconnected) { throw 'Expected an explicitly isolated reference VM profile.' }
    $archive=Join-Path $root 'client.zip'
    Write-ProgressLog 'Verifying original-client payload SHA-256...'
    $stream=[IO.File]::OpenRead($archive); $sha=[Security.Cryptography.SHA256]::Create()
    try { $digest=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant() }
    finally { $stream.Dispose(); $sha.Dispose() }
    if ($digest -ne $config.archiveSha256) { throw 'Transferred client ZIP checksum mismatch.' }
    $client=Join-Path $root 'client'
    if (Test-Path -LiteralPath $client) { throw 'Client working directory already exists; preserve it before another extraction.' }
    Write-ProgressLog 'Extracting verified original client into a new working directory...'
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [IO.Compression.ZipFile]::ExtractToDirectory($archive,$client)
    $stream=[IO.File]::OpenRead((Join-Path $client 'Conquer.exe')); $sha=[Security.Cryptography.SHA256]::Create()
    try { $digest=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant() }
    finally { $stream.Dispose(); $sha.Dispose() }
    if ($digest -ne '97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89') { throw 'Original executable identity mismatch.' }
    $flashKey=[Microsoft.Win32.Registry]::ClassesRoot.OpenSubKey('CLSID\{D27CDB6E-AE6D-11CF-96B8-444553540000}\InprocServer32')
    if ($flashKey) {
        try { Write-ProgressLog ('Registered Flash ActiveX control: '+$flashKey.GetValue('')) }
        finally { $flashKey.Dispose() }
    } else { Write-ProgressLog 'Flash ActiveX registration not found; a standalone Flash player is a separate component.' }
    Write-ProgressLog 'Launching original Conquer.exe blacknull. No login credentials have been supplied.'
    $game=Start-Process -FilePath (Join-Path $client 'Conquer.exe') -ArgumentList 'blacknull' -WorkingDirectory $client -PassThru
    Write-ProgressLog "Original client PID: $($game.Id)"
    $game.WaitForExit()
    Write-ProgressLog "Original client exited: $($game.ExitCode)"
} catch {
    Write-ProgressLog ('ERROR: '+$_.Exception.Message)
    throw
}
