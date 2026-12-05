[CmdletBinding()]
param([ValidateSet('Start','Status','Stop')][string]$Action='Status',[string]$LabPath='private-validation/server-lab/interactive01',
 [ValidatePattern('^preservation-co-[a-z0-9-]+$')][string]$BackendContainerName='preservation-co-interactive',
 [ValidatePattern('^preservation-co-[a-z0-9-]+$')][string]$ContainerName='preservation-co-port-bridge',
 [ValidatePattern('^preservation-co-[a-z0-9-]+$')][string]$LoopbackNetworkName='preservation-co-lab-loopback',
 [ValidateRange(1,65535)][int]$AccountPort=19958,[ValidateRange(1,65535)][int]$GamePort=15816,[switch]$NoCapture,[switch]$NoServerClock)
. (Join-Path $PSScriptRoot 'common.ps1')
$name=$ContainerName;$internal='preservation-co-lab-private';$loopback=$LoopbackNetworkName
if ($Action -eq 'Status') { Invoke-Container @('ps','-a','--filter',"name=^/$name`$",'--format','{{.ID}} {{.Status}} {{.Ports}}');return }
if ($Action -eq 'Stop') { Invoke-Container @('stop','--time','5',$name);return }
$existing=& $script:Engine ps -a --filter "name=^/$name`$" --format '{{.ID}}'
if ($LASTEXITCODE -ne 0 -or $existing) { throw 'Inspect/preserve the existing bridge container first.' }
$backend=(& $script:Engine inspect $BackendContainerName | ConvertFrom-Json)[0]
if ($LASTEXITCODE -ne 0 -or -not $backend.State.Running -or $backend.Config.Labels.'preservation.client.lab' -ne 'interactive' -or @($backend.NetworkSettings.Networks.PSObject.Properties).Count -ne 1) { throw 'Expected running legacy backend on its sole internal network.' }
$network=(& $script:Engine network inspect $internal | ConvertFrom-Json)[0]
if (-not $network.Internal -or $network.Labels.'preservation.client.lab' -ne 'interactive') { throw 'Dedicated internal backend network required.' }
$address=$backend.NetworkSettings.Networks.PSObject.Properties[$internal].Value.IPAddress
if ($address -notmatch '^(10\.|172\.(1[6-9]|2[0-9]|3[01])\.|192\.168\.)[0-9.]+$') { throw 'Expected private backend IPv4.' }
$lab=Resolve-ProjectPath $LabPath -MustExist
$bin=Join-Path $lab 'bin/port-bridge';New-Item -ItemType Directory -Force $bin | Out-Null
$evidence=Join-Path $lab ('game-wire-'+[Guid]::NewGuid().ToString('N'));New-Item -ItemType Directory $evidence | Out-Null
$run=Get-RustArguments
Invoke-Container ($run+@($script:RustImage,'cargo','build','--locked','-p','client-tools','--target','x86_64-unknown-linux-gnu'))
Invoke-Container ($run+@('--mount',"type=bind,source=$bin,target=/artifacts",$script:RustImage,'cp','/build/target/x86_64-unknown-linux-gnu/debug/client-tools','/artifacts/client-tools'))
$networks=& $script:Engine network ls --filter "name=^$loopback`$" --format '{{.Name}}'
if (-not $networks) { Invoke-Container @('network','create','--label','preservation.client.lab=loopback-proxy',$loopback) }
$details=(& $script:Engine network inspect $loopback | ConvertFrom-Json)[0]
if ($details.Internal -or $details.Labels.'preservation.client.lab' -ne 'loopback-proxy' -or @($details.Containers.PSObject.Properties).Count -ne 0) { throw 'Expected a dedicated empty loopback publishing network.' }
Invoke-Container @('run','-d','--name',$name,'--label','preservation.client.lab=loopback-proxy','--network',$loopback,
 '--publish',"127.0.0.1:${AccountPort}:9958",'--publish',"127.0.0.1:${GamePort}:5816",'--read-only','--cap-drop','ALL','--security-opt','no-new-privileges',
 '--sysctl','net.ipv4.ip_forward=0','--pids-limit','64','--memory','128m','--cpus','1',
 '--env',('LAB_CAPTURE_GAME='+[int](-not $NoCapture)),'--env',('LAB_SERVER_CLOCK='+[int](-not $NoServerClock)),'--mount',"type=bind,source=$evidence,target=/evidence",'--mount',"type=bind,source=$bin,target=/proxy,readonly",'--entrypoint','/proxy/client-tools','preservation-co-server-lab:interactive','lab-port-bridge',$address)
Invoke-Container @('network','connect',$internal,$name)
$actual=(& $script:Engine inspect $name | ConvertFrom-Json)[0]
foreach ($mapping in @(@{key='9958/tcp';port="$AccountPort"},@{key='5816/tcp';port="$GamePort"})) {
 $binding=@($actual.NetworkSettings.Ports.PSObject.Properties[$mapping.key].Value)
 if ($binding.Count -ne 1 -or $binding[0].HostIp -ne '127.0.0.1' -or $binding[0].HostPort -ne $mapping.port) { throw 'Actual loopback port binding is missing or unexpected.' }
}
Write-Output "Actual Docker loopback publishing verified: $AccountPort -> auth, $GamePort -> game. Backend remains internal-only."
