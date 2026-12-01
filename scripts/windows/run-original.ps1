[CmdletBinding()]
param(
    [string]$LabPath='private-validation/server-lab/run02',
    [switch]$PrepareOnly
)
. (Join-Path $PSScriptRoot 'common.ps1')
$lab=Resolve-ProjectPath $LabPath -MustExist
if (-not (Test-Path -LiteralPath (Join-Path $lab 'CLIENT-PREPARED.json'))) { throw 'Prepare and verify a disposable client copy first.' }
$client=Join-Path $lab 'client'
$baseline=Get-Content -Raw (Resolve-ProjectPath 'private-validation/baselines/5065-original.json' -MustExist) | ConvertFrom-Json
foreach ($name in @('Conquer.exe','Flash.ocx')) {
    $stream=[IO.File]::OpenRead((Join-Path $client $name)); $sha=[Security.Cryptography.SHA256]::Create()
    try { $digest=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant() }
    finally { $stream.Dispose(); $sha.Dispose() }
    if ($digest -ne $baseline.files.PSObject.Properties[$name].Value.sha256) { throw "Prepared $name differs from the frozen reference." }
}
$template=Resolve-ProjectPath 'tools/original-client/Conquer.exe.manifest' -MustExist
$destination=Join-Path $client 'Conquer.exe.manifest'
if (Test-Path -LiteralPath $destination) {
    if ([IO.File]::ReadAllText($destination) -ne [IO.File]::ReadAllText($template)) { throw 'Preserve or relocate the existing custom application manifest first.' }
} else { Copy-Item -LiteralPath $template -Destination $destination }
Write-Output 'Prepared application-local Flash activation for the original reference client; no registry registration was performed.'
if ($PrepareOnly) { return }
$game=Start-Process -FilePath (Join-Path $client 'Conquer.exe') -ArgumentList 'blacknull' -WorkingDirectory $client -WindowStyle Normal -PassThru
Write-Output "Original Windows client PID $($game.Id). The network-none server lab is not host-accessible."
