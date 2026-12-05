[CmdletBinding()]
param(
    [ValidateSet('Smoke','Probe','Movement','Dialog','Creation','Items')][string]$Action='Smoke',
    [ValidateSet('shop','equipment','warehouse','attributes','items','actions')][string]$ItemPhase='shop',
    [string]$AccountEndpoint='127.0.0.1:9958',
    [string]$GameEndpoint='127.0.0.1:5816',
    [Parameter(Mandatory=$true)][string]$OutputPath,
    [Nullable[ushort]]$TargetX,
    [uint32]$NpcId=10080,
    [string]$CharacterName='RustAuditArcher',
    [ushort]$Body=2002,
    [ushort]$Profession=40,
    [Nullable[ushort]]$TargetY
)
. (Join-Path $PSScriptRoot 'common.ps1')
if ($Action -eq 'Items' -and ($PSBoundParameters.ContainsKey('AccountEndpoint') -or $PSBoundParameters.ContainsKey('GameEndpoint'))) {throw 'Items uses only the dedicated fixture ports 39958/35816; endpoint overrides are not accepted.'}
if ($Action -eq 'Movement' -and ($null -eq $TargetX -or $null -eq $TargetY)) {throw 'Movement requires -TargetX and -TargetY; check an adjacent target collision first.'}
$output=Resolve-ProjectPath $OutputPath
if (-not $output.StartsWith((Resolve-ProjectPath 'private-validation')+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase) -or (Test-Path -LiteralPath $output)) {throw 'Use a new private-validation report file.'}
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $output) | Out-Null
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
$tool=Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe'
if ($Action -eq 'Smoke') {& $tool network-smoke $script:Repository $output}
elseif ($Action -eq 'Items') {& $tool lab-item-probe $script:Repository $output $ItemPhase}
elseif ($Action -eq 'Creation') {& $tool lab-create-probe $script:Repository $AccountEndpoint $GameEndpoint $output $CharacterName "$Body" "$Profession"}
elseif ($Action -eq 'Dialog') {& $tool lab-dialog-probe $script:Repository $AccountEndpoint $GameEndpoint $output "$NpcId"}
elseif ($Action -eq 'Movement') {& $tool lab-movement-probe $script:Repository $AccountEndpoint $GameEndpoint $output "$TargetX" "$TargetY"}
else {& $tool lab-session-probe $script:Repository $AccountEndpoint $GameEndpoint $output}
if ($LASTEXITCODE -ne 0) {throw 'Network verification failed; inspect the diagnostic report if one was produced.'}
