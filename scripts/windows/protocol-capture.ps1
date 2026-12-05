# Explicit original-client experiment, not a rewritten-client launch.
[CmdletBinding()]param([ValidateSet('Start','Status','Stop')][string]$Action='Status',[switch]$Login)
$ErrorActionPreference='Stop'
if ($Login -and $Action -ne 'Start') {throw '-Login is only valid with Start.'}
if ($Action -eq 'Start') {
 & (Join-Path $PSScriptRoot 'stage-reference-hook.ps1')
}
& (Join-Path $PSScriptRoot 'export-native-server.ps1') -Action $Action -Kind Protocol
if ($Login) {
 Start-Sleep -Seconds 10
 & (Join-Path $PSScriptRoot 'control-private-vm.ps1') -Action NativeUiLogin
}
