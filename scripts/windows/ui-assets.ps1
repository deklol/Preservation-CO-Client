[CmdletBinding()]param()
. (Join-Path $PSScriptRoot 'common.ps1')
& (Join-Path $PSScriptRoot 'verify.ps1') -Action BuildTools
& (Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe') prepare-ui-assets $script:Repository
if ($LASTEXITCODE -ne 0) {throw 'Native UI artwork preparation failed.'}
$tool=Join-Path $script:Repository 'dist/tools/windows-x64/client-tools.exe'
$folders=@(& $tool prepare-ui-assets $script:Repository --frame-folders)
if ($LASTEXITCODE -ne 0) {throw 'UI frame folder plan failed.'}
$source=Resolve-ProjectPath 'assets/5065/data/main/flash' -MustExist
$output=Resolve-ProjectPath 'assets/ui/5065' -MustExist
$log=Join-Path $output 'prepare-frames.log'
foreach($folder in @('')+$folders) {
 $target=if($folder){'/evidence/movie-frames/'+$folder}else{'/evidence/movie-frames'}
 $movieSource=if($folder){'/input/'+$folder}else{'/input'}
 Invoke-Container @('run','--rm','--network','none','--memory','2g','--cpus','2','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$source,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-ignorebackground','-onerror','abort','-select','1','-export','frame',$target,$movieSource) *>> $log
}
$mainSource=Resolve-ProjectPath 'assets/5065/data/main' -MustExist
Invoke-Container @('run','--rm','--network','none','--memory','2g','--cpus','2','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$mainSource,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-ignorebackground','-onerror','abort','-selectid','287,302,335,348','-select','287:1,2,3,302:1,2,3,335:1,2,3,348:1,2,3','-export','sprite','/evidence/components','/input/role.dat') *>> $log
Invoke-Container @('run','--rm','--network','none','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$source,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-onerror','abort','-export','movie','/evidence/logo-video','/input/logo.swf') *>> $log
Invoke-Container @('run','--rm','--network','none','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$output,target=/evidence",'preservation-co-video:bookworm','ffmpeg','-hide_banner','-loglevel','error','-nostdin','-y','-i','/evidence/logo-video/1.flv','-frames:v','1','/evidence/logo-native.png') *>> $log
Invoke-Container @('run','--rm','--network','none','--memory','2g','--cpus','2','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$mainSource,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-ignorebackground','-onerror','abort','-selectid','274,284,300,306,311,336,343,350','-export','button','/evidence/login-buttons','/input/start.dat') *>> $log
Invoke-Container @('run','--rm','--network','none','--memory','2g','--cpus','2','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$mainSource,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-ignorebackground','-onerror','abort','-exportTimeout','120','-selectid','68,111,150','-select','68:1-13,111:1-22,150:1-292','-export','sprite','/evidence/effects','/input/role.dat') *>> $log
Invoke-Container @('run','--rm','--network','none','--memory','2g','--cpus','2','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$mainSource,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-ignorebackground','-onerror','abort','-selectid','84,179','-select','84:1-34,179:1-47','-export','sprite','/evidence/server-effects','/input/start.dat') *>> $log
Invoke-Container @('run','--rm','--network','none','--memory','2g','--cpus','2','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$source,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-ignorebackground','-onerror','abort','-selectid','51','-select','51:1-28','-export','sprite','/evidence/region-effects','/input/rsDragon.swf') *>> $log
Invoke-Container @('run','--rm','--network','none','--memory','2g','--cpus','2','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$source,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-ignorebackground','-onerror','abort','-selectid','60','-select','60:1-25','-export','sprite','/evidence/group-fire','/input/Group1.swf') *>> $log
Invoke-Container @('run','--rm','--network','none','--memory','2g','--cpus','2','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$mainSource,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-ignorebackground','-onerror','abort','-selectid','21','-select','21:1-18','-export','sprite','/evidence/login-birds','/input/start.dat') *>> $log
& $tool prepare-ui-assets $script:Repository --finish-effects
if ($LASTEXITCODE -ne 0) {throw 'Loading animation preparation failed.'}
Invoke-Container @('run','--rm','--network','none','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$source,target=/input,readonly",'--mount',"type=bind,source=$output,target=/evidence",'preservation-co-flash:26.6.0','-onerror','abort','-export','movie','/evidence/intro-video','/input/loginFlash.swf') *>> $log
New-Item -ItemType Directory -Force -Path (Join-Path $output 'intro-movie') | Out-Null
Invoke-Container @('run','--rm','--network','none','--cap-drop','ALL','--security-opt','no-new-privileges','--mount',"type=bind,source=$output,target=/evidence",'preservation-co-video:bookworm','ffmpeg','-hide_banner','-loglevel','error','-nostdin','-y','-i','/evidence/intro-video/1.flv','-frames:v','25','/evidence/intro-movie/%d.png') *>> $log
& $tool prepare-ui-assets $script:Repository --finish-intro
if ($LASTEXITCODE -ne 0) {throw 'Original login intro preparation failed.'}
& $tool prepare-ui-assets $script:Repository --seal-frames
if ($LASTEXITCODE -ne 0) {throw 'UI frame provenance verification failed.'}
