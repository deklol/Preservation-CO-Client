[CmdletBinding()]
param(
    [ValidateSet('Verify','Generate')][string]$Action = 'Verify',
    [string]$InputPath = 'tools/protocol/vectors.json',
    [Parameter(Mandatory=$true)][string]$OutputPath
)
. (Join-Path $PSScriptRoot 'common.ps1')
$output = Resolve-ProjectPath $OutputPath
$privateRoot = (Resolve-ProjectPath 'private-validation') + [IO.Path]::DirectorySeparatorChar
if (-not $output.StartsWith($privateRoot,[StringComparison]::OrdinalIgnoreCase) -or (Test-Path -LiteralPath $output)) {
    throw 'Use a new private-validation output file.'
}
$parent = Split-Path -Parent $output
New-Item -ItemType Directory -Force -Path $parent | Out-Null
if ($Action -eq 'Generate') {
    $name = [IO.Path]::GetFileName($output)
    Invoke-Container @('run','--rm','--network','none','--mount',"type=bind,source=$script:Repository,target=/workspace,readonly",'--mount',"type=bind,source=$parent,target=/output",$script:RustImage,'python3','/workspace/tools/protocol/generate_vectors.py','/workspace',('/output/'+$name))
} else {
    $inputFile = Resolve-ProjectPath $InputPath -MustExist
    & (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
    & (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') verify-protocol-vectors $script:Repository $inputFile $output
    if ($LASTEXITCODE -ne 0) { throw 'Independent protocol-vector verification failed.' }
}
