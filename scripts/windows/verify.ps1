[CmdletBinding()]
param(
    [ValidateSet('All','Tests','Format','BuildWindows','BuildLinux','BuildTools','WindowsCheck','CheckAssets','AuditAssets','AuditDat','CheckReferences')]
    [string]$Action = 'Tests',
    [string]$AssetsPath = 'assets/5065',
    [ValidateSet('Debug','Release')][string]$Configuration = 'Debug',
    [Nullable[uint32]]$Map,
    [switch]$BuildImage
)
. (Join-Path $PSScriptRoot 'common.ps1')
if ($BuildImage) { Invoke-Container @('build','-f',(Join-Path $script:Repository 'tools/Dockerfile.rust'),'-t',$script:RustImage,$script:Repository) }
$run = Get-RustArguments -WritableSource:($Action -eq 'Format')
function Invoke-Cargo([string[]]$CargoArgs) { Invoke-Container ($run + @($script:RustImage,'cargo') + $CargoArgs) }
if ($Action -eq 'Format') { Invoke-Cargo @('fmt','--all'); return }
if ($Action -in @('BuildWindows','BuildLinux','BuildTools')) {
    $target = 'x86_64-pc-windows-gnu'; $platform = 'windows-x64'
    $package = 'conquer-sandbox'; $binary = 'conquer-sandbox.exe'
    if ($Action -eq 'BuildLinux') { $target = 'x86_64-unknown-linux-gnu'; $platform = 'linux-x64'; $binary = 'conquer-sandbox' }
    if ($Action -eq 'BuildTools') { $package = 'client-tools'; $binary = 'client-tools.exe' }
    $profile = $Configuration.ToLowerInvariant()
    $cargoArgs = @('build','--locked','-p',$package,'--target',$target)
    if ($Configuration -eq 'Release') { $cargoArgs += '--release' }
    Invoke-Cargo $cargoArgs
    $relative = "dist/$platform/$profile"
    if ($Action -eq 'BuildTools') { $relative = 'dist/tools/windows-x64' }
    $destination = Resolve-ProjectPath $relative
    New-Item -ItemType Directory -Force -Path $destination | Out-Null
    Invoke-Container ($run + @('--mount',"type=bind,source=$destination,target=/artifacts",$script:RustImage,'cp',"/build/target/$target/$profile/$binary","/artifacts/$binary"))
    Write-Output (Join-Path $destination $binary)
    return
}
if ($Action -in @('Tests','All')) {
    Invoke-Cargo @('fmt','--all','--','--check')
    Invoke-Cargo @('test','--workspace','--locked')
    Invoke-Cargo @('clippy','--workspace','--all-targets','--locked','--','-D','warnings')
}
if ($Action -in @('WindowsCheck','All')) { Invoke-Cargo @('check','--workspace','--all-targets','--locked','--target','x86_64-pc-windows-msvc') }
if ($Action -in @('CheckReferences','All')) { Invoke-Cargo @('run','--locked','-p','client-tools','--','check-references','/workspace') }
if ($Action -in @('CheckAssets','AuditAssets','AuditDat','All')) {
    $assets = Resolve-ProjectPath $AssetsPath -MustExist
    $containerAssets = '/workspace' + $assets.Substring($script:Repository.Length).Replace('\','/')
    if ($Action -in @('AuditAssets','All')) {
        $audit = @('run','--locked','-p','client-tools','--','audit-assets',$containerAssets)
        if ($null -ne $Map) { $audit += @('--map',"$Map") }
        Invoke-Cargo $audit
    }
    if ($Action -in @('AuditDat','All')) { Invoke-Cargo @('run','--locked','-p','client-tools','--','audit-dat',$containerAssets) }
    if ($Action -in @('CheckAssets','All')) {
        foreach ($body in 1..4) { Invoke-Cargo @('run','--locked','-p','conquer-sandbox','--','--assets',$containerAssets,'--body',"$body",'--check-assets') }
    }
}
