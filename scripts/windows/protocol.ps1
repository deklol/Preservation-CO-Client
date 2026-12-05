[CmdletBinding()]param([Parameter(Mandatory=$true)][string]$InputPath,[Parameter(Mandatory=$true)][Alias('OutputDirectory')][string]$OutputPath,[ValidateSet('Greeting','Frames','Packet')][string]$Action='Greeting',[ValidateSet('client','server')][string]$Sender,[ValidateSet('account-ack','admission','creation','user-info','walk','action')][string]$Profile)
. (Join-Path $PSScriptRoot 'common.ps1')
$inputFile=Resolve-ProjectPath $InputPath -MustExist
$output=Resolve-ProjectPath $OutputPath
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
$tool=Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe'
if ($Profile -and $Action -ne 'Packet') {throw '-Profile is only valid with Packet.'}
if ($Action -eq 'Packet') {
 if (-not $Profile -or $Sender) {throw 'Packet requires -Profile and excludes -Sender; supply one plaintext packet without its footer.'}
 & $tool inspect-packet $script:Repository $Profile $inputFile $output
} elseif ($Action -eq 'Frames') {
 if (-not $Sender) {throw '-Sender client|server is required for decrypted frames.'}
 & $tool verify-frames $script:Repository $Sender $inputFile $output
} else {
 if ($Sender) {throw '-Sender is only valid with Frames.'}
 & $tool verify-protocol $script:Repository $inputFile $output
}
if ($LASTEXITCODE -ne 0) {throw 'Protocol evidence is incomplete or invalid; inspect retained diagnostic report.'}
