[CmdletBinding()]
param(
    [ValidateSet('Image','Inspect')][string]$Action='Inspect',
    [string]$MoviePath='assets/5065/data/main/start.dat',
    [string]$OutputDirectory='private-validation/flash',
    [ValidatePattern('^[0-9,-]+$')][string]$Frames='1,2,5,15,30',
    [ValidatePattern('^$|^[0-9]+(,[0-9]+)*$')][string]$Sprites=''
)
. (Join-Path $PSScriptRoot 'common.ps1')
$image='preservation-co-flash:26.6.0'
if ($Action -eq 'Image') {
    $archive=Resolve-ProjectPath 'references/tool-downloads/ffdec_26.6.0.zip'
    if (-not (Test-Path -LiteralPath $archive)) {
        $directory=Split-Path -Parent $archive
        New-Item -ItemType Directory -Force -Path $directory | Out-Null
        Invoke-Container @('run','--rm','--mount',"type=bind,source=$directory,target=/downloads",$script:RustImage,
            'curl','--fail','--location','--output','/downloads/ffdec_26.6.0.zip',
            'https://github.com/jindrapetrik/jpexs-decompiler/releases/download/version26.6.0/ffdec_26.6.0.zip')
    }
    Invoke-Container @('build','-f',(Join-Path $script:Repository 'tools/flash/Dockerfile'),'-t',$image,$script:Repository)
    return
}
$movie=Get-Item -LiteralPath (Resolve-ProjectPath $MoviePath -MustExist)
if ($movie.PSIsContainer) { throw '-MoviePath must be a file.' }
$stream=$movie.OpenRead(); $sha=[Security.Cryptography.SHA256]::Create()
try { $digest=([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant() }
finally { $stream.Dispose(); $sha.Dispose() }
$root=Resolve-ProjectPath $OutputDirectory
$output=Join-Path $root "$($movie.BaseName)-$($digest.Substring(0,12))-$([Guid]::NewGuid().ToString('N').Substring(0,8))"
New-Item -ItemType Directory -Path $output -Force | Out-Null
$run=@('run','--rm','--network','none','--cap-drop','ALL','--security-opt','no-new-privileges','--memory','2g','--cpus','2',
    '--mount',"type=bind,source=$($movie.DirectoryName),target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",$image)
$inputFile="/input/$($movie.Name)"
Invoke-Container ($run+@('-onerror','abort','-timeout','30','-exportTimeout','120','-select',$Frames,'-export','script,text,image,frame,button','/evidence/export',$inputFile)) *> (Join-Path $output 'export.log')
Invoke-Container ($run+@('-swf2xml',$inputFile,'/evidence/movie.xml')) *> (Join-Path $output 'xml.log')
if ($Sprites) {
    # JPEXS 26.6.0 dereferences null for the documented all: prefix; explicit IDs work.
    $selection=($Sprites.Split(',') | ForEach-Object { "$($_):$Frames" }) -join ','
    Invoke-Container ($run+@('-onerror','abort','-exportTimeout','120','-selectid',$Sprites,'-select',$selection,'-export','sprite','/evidence/components',$inputFile)) *> (Join-Path $output 'sprites.log')
}
$info=@{schema=1;source=$MoviePath;sha256=$digest;bytes=$movie.Length;tool='JPEXS 26.6.0';frames=$Frames;sprites=$Sprites;actionscriptExecuted=$false}
[IO.File]::WriteAllText((Join-Path $output 'input.json'),($info | ConvertTo-Json),[Text.UTF8Encoding]::new($false))
Write-Output $output
