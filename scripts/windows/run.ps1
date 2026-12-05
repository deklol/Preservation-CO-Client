[CmdletBinding()]
param(
    [string]$AssetsPath = 'assets/5065',
    [ValidateSet('Debug','Release')][string]$Configuration = 'Debug',
    [uint32]$Map = 1002,
    [ValidateRange(1,4)][int]$Body = 3,
    [switch]$CheckAssets,
    [string]$CheckLoginIntro,
    [switch]$ExperimentalUnicode,
    [string]$CheckUnicode,
    [string]$CheckOnlineWorld,
    [string]$CheckActorAssets,
    [string]$CheckWorldUi,
    [string]$UiOutput,
    [string]$CheckOnlineWarmup,
    [string]$ExportNpcDialog,
    [switch]$Scene,
    [switch]$Offline,
    [switch]$Online,
    [string]$ServerCatalog,
    [switch]$HelpOnly
)
. (Join-Path $PSScriptRoot 'common.ps1')
$executable = Resolve-ProjectPath "dist/windows-x64/$($Configuration.ToLowerInvariant())/conquer-sandbox.exe" -MustExist
$clientArgs = @('--help')
if (-not $HelpOnly) {
    $assets = Resolve-ProjectPath $AssetsPath -MustExist
    $clientArgs = @('--assets',$assets,'--map',"$Map",'--body',"$Body")
    if ($CheckAssets) { $clientArgs += '--check-assets' }
    if ($CheckLoginIntro) { $clientArgs += @('--check-login-intro',(Resolve-ProjectPath $CheckLoginIntro)) }
    if ($ExperimentalUnicode) { $clientArgs += '--experimental-unicode' }
    if ($CheckUnicode) {
        if (-not $ExperimentalUnicode) {throw '-CheckUnicode requires -ExperimentalUnicode.'}
        $clientArgs += @('--check-unicode',(Resolve-ProjectPath $CheckUnicode))
    }
    if ($CheckOnlineWorld) { $clientArgs += @('--check-online-world',(Resolve-ProjectPath $CheckOnlineWorld -MustExist)) }
    if($CheckActorAssets){
        if($CheckWorldUi -or -not $UiOutput){throw '-CheckActorAssets needs -UiOutput and excludes -CheckWorldUi.'}
        $clientArgs += @('--check-actor-assets',(Resolve-ProjectPath $CheckActorAssets -MustExist),(Resolve-ProjectPath $UiOutput))
    }
    if ($CheckWorldUi) {
        if (-not $UiOutput) {throw '-CheckWorldUi requires -UiOutput with a new output directory.'}
        $clientArgs += @('--check-world-ui',(Resolve-ProjectPath $CheckWorldUi -MustExist),(Resolve-ProjectPath $UiOutput))
    } elseif ($UiOutput -and -not $CheckActorAssets) {throw '-UiOutput requires -CheckWorldUi or -CheckActorAssets.'}
    if ($CheckOnlineWarmup) { $clientArgs += @('--check-online-warmup',(Resolve-ProjectPath $CheckOnlineWarmup)) }
    if ($ExportNpcDialog) { $clientArgs += @('--export-npc-dialog',(Resolve-ProjectPath $ExportNpcDialog)) }
    if ($Scene) { $clientArgs += '--scene' }
    if ($Offline) { $clientArgs += '--offline' }
    if ($Online) { $clientArgs += '--online' }
    if ($ServerCatalog) { $clientArgs += @('--server-catalog',(Resolve-ProjectPath $ServerCatalog -MustExist)) }
}
# GUI executables are asynchronous with PowerShell's call operator. Wait
# explicitly; quote each literal argument for paths containing spaces.
$quotedArgs = @($clientArgs | ForEach-Object { '"' + ([regex]::Replace(([regex]::Replace($_,'(\\*)"','$1$1\"')),'(\\+)$','$1$1')) + '"' })
$process = Start-Process -FilePath $executable -ArgumentList $quotedArgs -WorkingDirectory $script:Repository -WindowStyle Normal -Wait -PassThru
if ($process.ExitCode -ne 0) { throw "Client exited with code $($process.ExitCode)." }
