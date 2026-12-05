[CmdletBinding()]
param(
    [ValidateSet('Smoke','Probe','Movement','Dialog','Creation','Items','Combat')][string]$Action='Smoke',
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
if ($Action -eq 'Combat') {
    if($PSBoundParameters.ContainsKey('AccountEndpoint') -or $PSBoundParameters.ContainsKey('GameEndpoint')){throw 'Combat uses only the separate disposable fixture ports 49958/45816.'}
    $backend=(& $script:Engine inspect preservation-co-actors-combat-01 | ConvertFrom-Json)[0]
    if($LASTEXITCODE -ne 0 -or -not $backend.State.Running){throw 'Start the separate actors-combat-01 backend first.'}
    $mount=@($backend.Mounts | Where-Object {$_.Destination -eq '/lab'})
    if($mount.Count -ne 1 -or $mount[0].Source -notmatch 'private-validation[\\/]server-lab[\\/]actors-combat-01$'){throw 'Unexpected combat fixture mount.'}
    foreach($pair in @(@('9958/tcp','127.0.0.1:49958'),@('5816/tcp','127.0.0.1:45816'))){$binding=& $script:Engine port preservation-co-actors-combat-bridge-01 $pair[0];if($LASTEXITCODE -ne 0 -or ($binding -join '') -ne $pair[1]){throw 'Unexpected combat fixture port binding.'}}
}
if ($Action -eq 'Movement' -and ($null -eq $TargetX -or $null -eq $TargetY)) {throw 'Movement requires -TargetX and -TargetY; check an adjacent target collision first.'}
$output=Resolve-ProjectPath $OutputPath
if (-not $output.StartsWith((Resolve-ProjectPath 'private-validation')+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase) -or (Test-Path -LiteralPath $output)) {throw 'Use a new private-validation report file.'}
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $output) | Out-Null
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
$tool=Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe'
if ($Action -eq 'Smoke') {& $tool network-smoke $script:Repository $output}
elseif ($Action -eq 'Combat') {& $tool lab-combat-probe $script:Repository $output}
elseif ($Action -eq 'Items') {& $tool lab-item-probe $script:Repository $output $ItemPhase}
elseif ($Action -eq 'Creation') {& $tool lab-create-probe $script:Repository $AccountEndpoint $GameEndpoint $output $CharacterName "$Body" "$Profession"}
elseif ($Action -eq 'Dialog') {& $tool lab-dialog-probe $script:Repository $AccountEndpoint $GameEndpoint $output "$NpcId"}
elseif ($Action -eq 'Movement') {& $tool lab-movement-probe $script:Repository $AccountEndpoint $GameEndpoint $output "$TargetX" "$TargetY"}
else {& $tool lab-session-probe $script:Repository $AccountEndpoint $GameEndpoint $output}
if ($LASTEXITCODE -ne 0) {throw 'Network verification failed; inspect the diagnostic report if one was produced.'}
