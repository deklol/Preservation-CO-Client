[CmdletBinding()]param([switch]$BuildImage)
. (Join-Path $PSScriptRoot 'common.ps1')
$image='preservation-co-lab-rust:1.77.2-x86'
if ($BuildImage) { Invoke-Container @('build','-f',(Join-Path $script:Repository 'tools/server-lab/Dockerfile.windows-x86'),'-t',$image,$script:Repository) }
$output=Resolve-ProjectPath 'dist/tools/windows-x86/reference-hook'
New-Item -ItemType Directory -Force $output | Out-Null
$run=@('run','--rm','--network','none','--mount',"type=bind,source=$script:Repository,target=/workspace,readonly",'--mount','type=volume,source=preservation-co-reference-hook-target,target=/build/target','--env','CARGO_TARGET_DIR=/build/target')
Invoke-Container ($run+@($image,'cargo','test','--locked','--manifest-path','tools/reference-hook/Cargo.toml'))
foreach ($name in @('Conquer.exe','Net.dll')) {
 Invoke-Container ($run+@($image,'cargo','run','--locked','--manifest-path','tools/reference-hook/Cargo.toml','--','--inspect',('assets/5065/'+$name)))
}
Invoke-Container ($run+@($image,'cargo','build','--locked','--release','--target','i686-pc-windows-gnu','--manifest-path','tools/reference-hook/Cargo.toml'))
Invoke-Container ($run+@('--mount',"type=bind,source=$output,target=/artifacts",$image,'cp','/build/target/i686-pc-windows-gnu/release/reference-launcher.exe','/build/target/i686-pc-windows-gnu/release/reference_hook.dll','/artifacts/'))
Write-Output "Built reference launcher/hook in $output. Run reference-launcher.exe --smoke before guest deployment."
