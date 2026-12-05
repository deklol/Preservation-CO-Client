[CmdletBinding()]param(
 [Parameter(Mandatory)][string]$InputPath,
 [Parameter(Mandatory)][string]$OutputDirectory,
 [ValidateRange(1,30)][int]$Interval=5,
 [switch]$BuildImage
)
. (Join-Path $PSScriptRoot 'common.ps1')
$image='preservation-co-video:bookworm'
if ($BuildImage) {Invoke-Container @('build','-f',(Join-Path $script:Repository 'tools/video/Dockerfile'),'-t',$image,$script:Repository)}
$inputFile=Get-Item -LiteralPath (Resolve-ProjectPath $InputPath -MustExist)
if ($inputFile.PSIsContainer -or $inputFile.Extension -ne '.mp4') {throw 'Choose a repository-local MP4 reference.'}
$output=Resolve-ProjectPath $OutputDirectory
if (-not $output.StartsWith((Join-Path $script:Repository 'private-validation')+[IO.Path]::DirectorySeparatorChar,[StringComparison]::OrdinalIgnoreCase) -or (Test-Path $output)) {throw 'Choose a new private-validation output directory.'}
New-Item -ItemType Directory -Path $output | Out-Null
$run=@('run','--rm','--network','none','--mount',"type=bind,source=$($inputFile.DirectoryName),target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",$image)
$metadata=& $script:Engine @run ffprobe -v error -show_entries 'format=duration:stream=codec_type,codec_name,width,height,r_frame_rate,sample_rate,channels' -of json ('/input/'+$inputFile.Name)
if ($LASTEXITCODE -ne 0) {throw 'Recording inspection failed.'}
[IO.File]::WriteAllText((Join-Path $output 'metadata.json'),($metadata -join "`n"),[Text.UTF8Encoding]::new($false))
Invoke-Container ($run+@('ffmpeg','-hide_banner','-loglevel','error','-nostdin','-n','-i',('/input/'+$inputFile.Name),'-an','-vf',("fps=1/${Interval},scale=1280:-2"),'-frames:v','240','/evidence/frame-%04d.jpg'))
Invoke-Container ($run+@('ffmpeg','-hide_banner','-loglevel','error','-nostdin','-n','-framerate','1','-i','/evidence/frame-%04d.jpg','-vf','scale=320:-2,tile=4x4','-fps_mode','vfr','/evidence/contact-%02d.jpg'))
Write-Output "Reference frames/contact sheets: $output (sampled every $Interval seconds, maximum 240 frames)."
