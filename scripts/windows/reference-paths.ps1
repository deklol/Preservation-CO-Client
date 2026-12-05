# Optional convenience variables, all derived from the repository.
$projectRoot = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))
$env:CLIENT_ASSETS = Join-Path $projectRoot 'assets/5065'
$env:CLIENT_REFERENCE_ROOT = Join-Path $projectRoot 'references/conquer'
$env:CLIENT_TQ_SERVER = Join-Path $env:CLIENT_REFERENCE_ROOT 'TQServer'
$env:CLIENT_EMULATORS = Join-Path $env:CLIENT_REFERENCE_ROOT 'emulators'
$env:CLIENT_LOADER_ARCHIVE = Join-Path $env:CLIENT_REFERENCE_ROOT 'Loader.rar'
$env:FELIXCO_REFERENCE_ROOT = Join-Path $projectRoot 'references/felixco'
