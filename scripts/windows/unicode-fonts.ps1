[CmdletBinding()]
param()
. (Join-Path $PSScriptRoot 'common.ps1')
function Get-FontHash([string]$Path) {
    $stream=[IO.File]::OpenRead($Path);$algorithm=[Security.Cryptography.SHA256]::Create()
    try { return [BitConverter]::ToString($algorithm.ComputeHash($stream)).Replace('-','').ToLowerInvariant() }
    finally {$stream.Dispose();$algorithm.Dispose()}
}
$fonts=Resolve-ProjectPath 'assets/fonts'
New-Item -ItemType Directory -Force -Path $fonts | Out-Null
foreach($line in Get-Content -LiteralPath (Join-Path $script:Repository 'tools/fonts/manifest.tsv')) {
    $name,$url,$hash=$line.Split("`t")
    $destination=Join-Path $fonts $name
    if(Test-Path -LiteralPath $destination) {
        if((Get-FontHash $destination) -ine $hash){throw "Existing font input differs: $name"}
        continue
    }
    $temporary=$destination+'.download'
    if(-not (Test-Path -LiteralPath $temporary)) {
        Invoke-Container @('run','--rm','--mount',"type=bind,source=$fonts,target=/fonts",$script:RustImage,'curl','--fail','--location','--max-filesize','16777216','--output',('/fonts/'+$name+'.download'),$url)
    }
    if((Get-FontHash $temporary) -ine $hash){throw "Downloaded font input differs; preserved for inspection: $name"}
    Move-Item -LiteralPath $temporary -Destination $destination -ErrorAction Stop
}
Write-Output 'Verified local Noto Color Emoji v2.051 and OFL license in assets/fonts.'
