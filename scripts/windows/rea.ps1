[CmdletBinding()]
param(
    [string]$BinaryPath = 'assets/5065/Conquer.exe',
    [ValidateSet('Image','Docs','Version','Analyze','Imports','Search','Trace','Decompile','Function','Xrefs')][string]$Action = 'Analyze',
    [string]$Query,
    [string]$OutputDirectory = 'private-validation/rea',
    [string]$Image = 'preservation-co-rea:7.0.0',
    [string]$DocsDirectory = 'references/tool-docs/rea/7.0.0'
)
. (Join-Path $PSScriptRoot 'common.ps1')
function Get-ReaArchive([string]$Name,[string]$Url) {
    $archive=Resolve-ProjectPath ('references/tool-downloads/'+$Name)
    if (-not (Test-Path -LiteralPath $archive)) {
        $directory=Split-Path -Parent $archive
        New-Item -ItemType Directory -Force -Path $directory | Out-Null
        Invoke-Container @('run','--rm','--mount',"type=bind,source=$directory,target=/downloads",$script:RustImage,'curl','--fail','--location','--retry','2','--output',('/downloads/'+$Name+'.download'),$Url)
        Move-Item -LiteralPath ($archive+'.download') -Destination $archive
    }
}
if ($Action -in @('Image','Docs')) {Get-ReaArchive 'rea-agents-7.0.0.tgz' 'https://registry.npmjs.org/rea-agents/-/rea-agents-7.0.0.tgz'}
if ($Action -eq 'Version') {Invoke-Container @('run','--rm','--network','none',$Image,'--version');return}
if ($Action -eq 'Docs') {
    Get-ReaArchive 'rea-agents-7.0.0-source.tar.gz' 'https://codeload.github.com/morluto/rea/tar.gz/refs/tags/rea-agents-7.0.0'
    $cache=Resolve-ProjectPath 'references/tool-downloads' -MustExist
    $docs=Resolve-ProjectPath $DocsDirectory
    New-Item -ItemType Directory -Force -Path $docs | Out-Null
    Invoke-Container @('run','--rm','--network','none','--memory','1g','--entrypoint','node','--mount',("type=bind,source="+(Join-Path $script:Repository 'tools/rea')+",target=/tool,readonly"),'--mount',"type=bind,source=$cache,target=/cache,readonly",'--mount',"type=bind,source=$docs,target=/mirror",$Image,'/tool/sync-docs.mjs','/cache','/mirror')
    return
}
if ($Action -eq 'Image') {
    $archive = Resolve-ProjectPath 'references/tool-downloads/ghidra_12.2.zip'
    if (-not (Test-Path -LiteralPath $archive)) {
        $directory = Split-Path -Parent $archive
        New-Item -ItemType Directory -Force -Path $directory | Out-Null
        Invoke-Container @('run','--rm','--mount',"type=bind,source=$directory,target=/downloads",$script:RustImage,
            'curl','--fail','--location','--output','/downloads/ghidra_12.2.zip',
            'https://github.com/NationalSecurityAgency/ghidra/releases/download/Ghidra_12.2_build/ghidra_12.2_PUBLIC_20261016.zip')
    }
    Invoke-Container @('build','-f',(Join-Path $script:Repository 'tools/rea/Dockerfile'),'-t',$Image,$script:Repository)
    return
}
if ($Action -in @('Search','Trace','Decompile','Function','Xrefs') -and -not $Query) { throw "-Query is required for $Action." }
$binary = Get-Item -LiteralPath (Resolve-ProjectPath $BinaryPath -MustExist)
if ($binary.PSIsContainer) { throw '-BinaryPath must name a file.' }
$outputPath = Resolve-ProjectPath $OutputDirectory
New-Item -ItemType Directory -Force -Path $outputPath | Out-Null
$stream = $binary.OpenRead(); $hasher = [Security.Cryptography.SHA256]::Create()
try { $digest = ([BitConverter]::ToString($hasher.ComputeHash($stream))).Replace('-','').ToLowerInvariant() }
finally { $stream.Dispose(); $hasher.Dispose() }
$version=& $script:Engine run --rm --network none $Image --version
if ($LASTEXITCODE -ne 0 -or ($version -join ' ') -notmatch '(?<!\d)7\.0\.0(?!\d)') {throw 'Expected REA 7.0.0. Rebuild with -Action Image.'}
$imageIdentity=& $script:Engine image inspect --format '{{.Id}}' $Image
$imageIdentity=($imageIdentity -join '').Trim().Replace('sha256:','')
if ($LASTEXITCODE -ne 0 -or $imageIdentity -notmatch '^[a-f0-9]{64}$') {throw 'Could not identify the exact REA image.'}
$key = ($binary.Name -replace '[^a-zA-Z0-9_.-]','_') + "-$digest-rea7.0.0-"+$imageIdentity.Substring(0,12)
$target = "/target/$($binary.Name)"
$reaArgs = switch ($Action) {
    'Analyze' { @('analyze',$target) }
    'Imports' { @('inspect-pe-imports',$target) }
    'Search' { @('search',$target,'--pattern',$Query) }
    'Trace' { @('trace',$target,'--query',$Query) }
    'Decompile' { @('decompile',$target,'--procedure',$Query) }
    'Function' { @('function',$target,$Query) }
    'Xrefs' { @('xrefs',$target,$Query) }
}
if ($Action -ne 'Imports') { $reaArgs += @('--provider','ghidra','--snapshot',"/evidence/$key.snapshot.json") }
if ($Action -in @('Decompile','Function','Trace')) { $reaArgs += @('--detail','complete') }
$reaArgs += '--json'
$arguments = @('run','--rm','--network','none',
    '--mount',"type=bind,source=$($binary.DirectoryName),target=/target,readonly",
    '--mount',"type=bind,source=$outputPath,target=/evidence",$Image) + $reaArgs
$result = & $script:Engine @arguments
$code = $LASTEXITCODE
$destination = Join-Path $outputPath "$key-$Action-$([Guid]::NewGuid().ToString('N')).json"
[IO.File]::WriteAllText($destination,($result -join "`n"),[Text.UTF8Encoding]::new($false))
if ($code -ne 0) { throw "REA failed; saved output: $destination" }
$validator=Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe'
if (-not (Test-Path $validator)) {& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools}
& $validator validate-evidence $destination
if ($LASTEXITCODE -ne 0) { throw "REA returned invalid/error evidence: $destination" }
Write-Output $destination
