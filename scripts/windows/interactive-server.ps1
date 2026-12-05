[CmdletBinding()]
param([ValidateSet('Start','Status','Stop')][string]$Action='Status',[string]$LabPath='private-validation/server-lab/interactive01',[ValidatePattern('^preservation-co-[a-z0-9-]+$')][string]$ContainerName='preservation-co-interactive',[switch]$UseBuiltTools,[uint32]$CreationAccountId=0)
. (Join-Path $PSScriptRoot 'common.ps1')
$name=$ContainerName
if($CreationAccountId -ne 0 -and -not $name.StartsWith('preservation-co-creation-')) {throw 'Creation fixtures require a separate preservation-co-creation-* container.'}
$network='preservation-co-lab-private'
if ($Action -eq 'Status') { Invoke-Container @('ps','-a','--filter',"name=^/$name`$",'--format','{{.ID}} {{.Status}} {{.Ports}}');return }
if ($Action -eq 'Stop') { Invoke-Container @('stop','--time','10',$name);return }
$lab=Resolve-ProjectPath $LabPath
if($CreationAccountId -ne 0 -and (Test-Path -LiteralPath $lab)) {throw 'Creation checks require a new lab directory, never a shared prepared runtime.'}
$existing=& $script:Engine ps -a --filter "name=^/$name`$" --format '{{.ID}}'
if ($LASTEXITCODE -ne 0 -or $existing) { throw 'Named interactive container already exists or Docker lookup failed; inspect it before starting another.' }
if (-not $UseBuiltTools) { & (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools }
if (-not (Test-Path (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe'))) { throw 'Build the Windows utilities first.' }
if (-not (Test-Path (Join-Path $lab 'PREPARED.json'))) {
    & (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') prepare-server-lab $script:Repository $lab
    if ($LASTEXITCODE -ne 0) { throw 'Private server preparation failed.' }
}
$bin=Join-Path $lab 'bin';New-Item -ItemType Directory -Force $bin | Out-Null
$run=Get-RustArguments
Invoke-Container ($run+@($script:RustImage,'cargo','build','--locked','-p','client-tools','--target','x86_64-unknown-linux-gnu'))
Invoke-Container ($run+@('--mount',"type=bind,source=$bin,target=/artifacts",$script:RustImage,'cp','/build/target/x86_64-unknown-linux-gnu/debug/client-tools','/artifacts/client-tools'))
$image='preservation-co-server-lab:interactive'
Invoke-Container @('build','-f',(Join-Path $script:Repository 'tools/server-lab/Dockerfile'),'-t',$image,$script:Repository)
$networks=& $script:Engine network ls --filter "name=^$network`$" --format '{{.Name}}'
if ($LASTEXITCODE -ne 0) { throw 'Docker network lookup failed.' }
if (-not $networks) { Invoke-Container @('network','create','--internal','--label','preservation.client.lab=interactive',$network) }
$details=(& $script:Engine network inspect $network | ConvertFrom-Json)[0]
if ($LASTEXITCODE -ne 0 -or -not $details.Internal -or $details.Labels.'preservation.client.lab' -ne 'interactive') { throw 'Expected the dedicated internal-only Docker network.' }
Invoke-Container @('run','-d','--name',$name,'--label','preservation.client.lab=interactive','--network',$network,
    '--cap-drop','ALL','--security-opt','no-new-privileges',
    '--pids-limit','512','--memory','3g','--cpus','2','--env','LAB_REDIRECT_IP=10.50.65.1','--env',"LAB_CREATION_ACCOUNT_ID=$CreationAccountId",
    '--mount',"type=bind,source=$lab,target=/lab",$image,'interactive')
Write-Output 'Internal backend starting. Check logs, then use private-port-bridge for verified host-loopback access.'
