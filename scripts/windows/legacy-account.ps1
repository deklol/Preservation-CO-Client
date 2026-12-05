[CmdletBinding()]param([switch]$BuildImage)
. (Join-Path $PSScriptRoot 'common.ps1')
$image='preservation-co-lab-rust:1.77.2-x86'
if ($BuildImage) { Invoke-Container @('build','-f',(Join-Path $script:Repository 'tools/server-lab/Dockerfile.windows-x86'),'-t',$image,$script:Repository) }
$output=Resolve-ProjectPath 'dist/tools/windows-x86';New-Item -ItemType Directory -Force $output | Out-Null
$run=@('run','--rm','--network','none','--mount',"type=bind,source=$script:Repository,target=/workspace,readonly",'--mount','type=volume,source=preservation-co-legacy-account-target,target=/build/target','--env','CARGO_TARGET_DIR=/build/target')
Invoke-Container ($run+@($image,'cargo','test','--locked','--manifest-path','tools/legacy-account/Cargo.toml'))
Invoke-Container ($run+@($image,'cargo','build','--locked','--release','--target','i686-pc-windows-gnu','--manifest-path','tools/legacy-account/Cargo.toml'))
Invoke-Container ($run+@('--mount',"type=bind,source=$output,target=/artifacts",$image,'cp','/build/target/i686-pc-windows-gnu/release/legacy-account.exe','/artifacts/legacy-account.exe'))
Write-Output (Join-Path $output 'legacy-account.exe')
