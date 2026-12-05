$ErrorActionPreference = 'Stop'
$script:Repository = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$script:RustImage = 'preservation-co-rust:1.95.0'
$script:Engine = $env:CONTAINER_ENGINE
if (-not $script:Engine) { $script:Engine = 'docker' }
if ($script:Engine -notin @('docker','podman')) { throw 'CONTAINER_ENGINE must be docker or podman.' }
function Resolve-ProjectPath([string]$Path, [switch]$MustExist) {
    if (-not [IO.Path]::IsPathRooted($Path)) { $Path = Join-Path $script:Repository $Path }
    $resolved = [IO.Path]::GetFullPath($Path)
    if ($MustExist) { $resolved = (Resolve-Path -LiteralPath $resolved).Path }
    if (-not $resolved.StartsWith($script:Repository + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Use repository-local paths. Import external inputs with import-references.ps1 first.'
    }
    return $resolved
}
function Invoke-Container([string[]]$Arguments) {
    & $script:Engine @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Container command failed with exit code $LASTEXITCODE." }
}
function Get-RustArguments([switch]$WritableSource) {
    $source = "type=bind,source=$script:Repository,target=/workspace,readonly"
    if ($WritableSource) { $source = "type=bind,source=$script:Repository,target=/workspace" }
    return @('run','--rm','--mount',$source,
        '--mount','type=volume,source=preservation-co-5065-cargo,target=/usr/local/cargo/registry',
        '--mount','type=volume,source=preservation-co-5065-target,target=/build/target')
}
