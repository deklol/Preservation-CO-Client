[CmdletBinding()]param()
$ErrorActionPreference='Stop'
if (-not $PSScriptRoot.StartsWith('C:\Users\Public\Documents\ConquerLab\5065-',[StringComparison]::OrdinalIgnoreCase)) { throw 'Prepared guest directory required.' }
$client=Join-Path $PSScriptRoot 'client'
$game=Join-Path $client 'Conquer.exe'
$stream=[IO.File]::OpenRead($game);$sha=[Security.Cryptography.SHA256]::Create()
try { $digest=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant() } finally { $stream.Dispose();$sha.Dispose() }
if ($digest -ne '97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89') { throw 'Original executable identity mismatch.' }
$existing=@(Get-Process Conquer -ErrorAction SilentlyContinue | Where-Object Path -eq $game)
if ($existing.Count) { Write-Host 'Prepared original client is already running.';return }
Write-Host 'Launching verified original client in the console graphics session. Realm Lab5065; admin / admin.'
Start-Process $game -ArgumentList 'blacknull' -WorkingDirectory $client
