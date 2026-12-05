# Runs only in the prepared same-VM lab; leaves server processes unchanged.
[CmdletBinding()]param([switch]$Trace,[switch]$Capture,[switch]$PrepareOnly)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
Start-Transcript -Path (Join-Path $PSScriptRoot 'session.log') -Append | Out-Null
try {
 $config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
 $runtime=Get-Content (Join-Path $root 'native-runtime.json') -Raw | ConvertFrom-Json
 $transfer=Get-Content (Join-Path $PSScriptRoot 'transfer.json') -Raw | ConvertFrom-Json
 if (-not $runtime.accountReady -or -not $runtime.gameReady -or $config.clientDirectory -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\5065-[a-f0-9]{12}\\client$') {throw 'Native reference server must already be ready.'}
 foreach ($item in @($transfer.files)) {
  if ($item.name -notin @('reference-launcher.exe','reference_hook.dll')) {throw 'Unexpected hook transfer file.'}
  if ((Get-FileHash (Join-Path $PSScriptRoot $item.name) -Algorithm SHA256).Hash.ToLowerInvariant() -ne $item.sha256) {throw 'Hook transfer identity mismatch.'}
 }
 if (@($transfer.files).Count -ne 2) {throw 'Incomplete hook transfer.'}
 foreach ($endpoint in @(@{address='127.0.0.1';port=9958},@{address=$config.address;port=5816})) {
  $tcp=New-Object Net.Sockets.TcpClient
  try {$pending=$tcp.BeginConnect($endpoint.address,$endpoint.port,$null,$null);if (-not $pending.AsyncWaitHandle.WaitOne(2000)) {throw 'Native account/game endpoint is unavailable.'};$tcp.EndConnect($pending)} finally {$tcp.Close()}
 }
 $client=$config.clientDirectory
 foreach ($process in @(Get-Process Conquer -ErrorAction SilentlyContinue | Where-Object {-not $PrepareOnly})) {
  if ($process.Path -eq (Join-Path $client 'Conquer.exe')) {Stop-Process -Id $process.Id}
 }
 $list=Join-Path $client 'Server.dat';$backup=Join-Path $PSScriptRoot 'Server.dat.before-hook'
 if (-not (Test-Path $backup)) {Copy-Item -LiteralPath $list -Destination $backup}
 $encoding=[Text.Encoding]::GetEncoding(28591)
 $text=$encoding.GetString([IO.File]::ReadAllBytes($list))
 if ([regex]::Matches($text,'(?m)^Ip\d+=').Count -ne 84) {throw 'Expected the frozen dynamic server hierarchy.'}
 # TEST-NET address is only a placeholder for the original self-IP guard.
 # The hook changes the actual connect destination to 127.0.0.1, not this file's hierarchy.
 $prepared=[regex]::Replace($text,'(?m)^(Ip\d+=)[^\r\n]*',{param($match) $match.Groups[1].Value+'192.0.2.1'})
 if ($prepared -ne $text) {
  Copy-Item -LiteralPath $list -Destination (Join-Path $PSScriptRoot ('Server.dat.before-routing-'+[Guid]::NewGuid().ToString('N')))
  [IO.File]::WriteAllBytes($list,$encoding.GetBytes($prepared))
 }
 $launcher=Join-Path $PSScriptRoot 'reference-launcher.exe'
 if (-not $PrepareOnly) {
  if ($Capture) { & $launcher --capture-client $client } elseif ($Trace) { & $launcher --trace-client $client } else { & $launcher --client $client }
  if ($LASTEXITCODE -ne 0) {throw 'Rust reference launcher failed; inspect session.log.'}
  if ($Capture) { & (Join-Path $PSScriptRoot 'protocol-export.ps1') }
 }
 $shell=New-Object -ComObject WScript.Shell
 $shortcut=$shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'Lab Client.lnk'))
 $shortcut.TargetPath=$launcher;$shortcut.Arguments='--client "'+$client+'"';$shortcut.WorkingDirectory=$client;$shortcut.Save()
 if ($PrepareOnly) {Write-Host 'Working local routing prepared; Lab Client shortcut retained. Existing client processes were not stopped or launched.'}
 else {Write-Host 'Rust reference hook installed. Select Lab5065; admin / admin.'}
} catch {
 Write-Host ('ERROR: '+$_.Exception.Message)
 if ($backup -and (Test-Path $backup)) {Copy-Item -LiteralPath $backup -Destination $list -Force}
 throw
} finally {Stop-Transcript | Out-Null}
