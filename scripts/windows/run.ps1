[CmdletBinding()]
param(
    [string]$AssetsPath = 'assets/5065',
    [ValidateSet('Debug','Release')][string]$Configuration = 'Debug',
    [uint32]$Map = 1002,
    [ValidateRange(1,4)][int]$Body = 3,
    [switch]$CheckAssets,
    [switch]$Scene,
    [switch]$HelpOnly
)
. (Join-Path $PSScriptRoot 'common.ps1')
$executable = Resolve-ProjectPath "dist/windows-x64/$($Configuration.ToLowerInvariant())/conquer-sandbox.exe" -MustExist
$clientArgs = @('--help')
if (-not $HelpOnly) {
    $assets = Resolve-ProjectPath $AssetsPath -MustExist
    $clientArgs = @('--assets',$assets,'--map',"$Map",'--body',"$Body")
    if ($CheckAssets) { $clientArgs += '--check-assets' }
    if ($Scene) { $clientArgs += '--scene' }
}
& $executable @clientArgs
if ($LASTEXITCODE -ne 0) { throw "Client exited with code $LASTEXITCODE." }
