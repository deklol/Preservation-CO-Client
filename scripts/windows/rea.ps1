[CmdletBinding()]
param(
    [string]$BinaryPath = 'assets/5065/Conquer.exe',
    [ValidateSet('Image','Analyze','Imports','Search','Trace','Decompile')][string]$Action = 'Analyze',
    [string]$Query,
    [string]$OutputDirectory = 'private-validation/rea',
    [string]$Image = 'preservation-co-rea:6.10.1'
)
. (Join-Path $PSScriptRoot 'common.ps1')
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
if ($Action -in @('Search','Trace','Decompile') -and -not $Query) { throw "-Query is required for $Action." }
$binary = Get-Item -LiteralPath (Resolve-ProjectPath $BinaryPath -MustExist)
if ($binary.PSIsContainer) { throw '-BinaryPath must name a file.' }
$outputPath = Resolve-ProjectPath $OutputDirectory
New-Item -ItemType Directory -Force -Path $outputPath | Out-Null
$stream = $binary.OpenRead(); $hasher = [Security.Cryptography.SHA256]::Create()
try { $digest = ([BitConverter]::ToString($hasher.ComputeHash($stream))).Replace('-','').ToLowerInvariant() }
finally { $stream.Dispose(); $hasher.Dispose() }
$key = ($binary.Name -replace '[^a-zA-Z0-9_.-]','_') + "-$digest"
$target = "/target/$($binary.Name)"
$reaArgs = switch ($Action) {
    'Analyze' { @('analyze',$target) }
    'Imports' { @('inspect-pe-imports',$target) }
    'Search' { @('search',$target,'--pattern',$Query) }
    'Trace' { @('trace',$target,'--query',$Query) }
    'Decompile' { @('decompile',$target,'--procedure',$Query) }
}
if ($Action -ne 'Imports') { $reaArgs += @('--provider','ghidra','--snapshot',"/evidence/$key.snapshot.json") }
$reaArgs += '--json'
$arguments = @('run','--rm','--network','none',
    '--mount',"type=bind,source=$($binary.DirectoryName),target=/target,readonly",
    '--mount',"type=bind,source=$outputPath,target=/evidence",$Image) + $reaArgs
$result = & $script:Engine @arguments
$code = $LASTEXITCODE
$destination = Join-Path $outputPath "$key-$Action-$([Guid]::NewGuid().ToString('N')).json"
[IO.File]::WriteAllText($destination,($result -join "`n"),[Text.UTF8Encoding]::new($false))
if ($code -ne 0) { throw "REA failed; saved output: $destination" }
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
& (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') validate-evidence $destination
if ($LASTEXITCODE -ne 0) { throw "REA returned invalid/error evidence: $destination" }
Write-Output $destination
