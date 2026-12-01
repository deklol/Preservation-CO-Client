# Read-only diagnostics, without passwords or raw packet dumps.
[CmdletBinding()]param([switch]$Probe)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest root required.'}
Write-Host 'Hook session:'
Get-Content -LiteralPath (Join-Path $PSScriptRoot 'session.log') -Tail 10 | Out-Host
Write-Host 'Native account fixture:'
foreach ($name in @('account.log','account-error.log','account-alias.log','account-alias-error.log')) {
 $file=Join-Path $root $name
 if (Test-Path $file) {Write-Host $name;Get-Content -LiteralPath $file -Tail 8 | Out-Host}
}
Write-Host 'Client process:'
foreach ($file in @(Get-ChildItem -LiteralPath $PSScriptRoot -Filter 'game-trace-*.log' | Sort-Object LastWriteTime -Descending | Select-Object -First 1)) {
 Write-Host 'Game socket counters (no payload):';Get-Content -LiteralPath $file.FullName -Tail 8 | Out-Host
}
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
Get-Process Conquer -ErrorAction SilentlyContinue | Where-Object Path -eq (Join-Path $config.clientDirectory 'Conquer.exe') | Select-Object Id,Responding,CPU,MainWindowTitle | Format-List | Out-Host
Write-Host 'Game endpoint TCP state:'
Get-NetTCPConnection -ErrorAction SilentlyContinue | Where-Object {$_.LocalPort -eq 5816 -or $_.RemotePort -eq 5816} | Select-Object LocalAddress,LocalPort,RemoteAddress,RemotePort,State,OwningProcess | Format-Table -AutoSize | Out-Host
if ($Probe) {
Write-Host 'Native greeting probes (bounded, no login):'
foreach ($address in @('127.0.0.1','10.50.65.2')) {
 $tcp=New-Object Net.Sockets.TcpClient
 try {
  $pending=$tcp.BeginConnect($address,5816,$null,$null)
  if (-not $pending.AsyncWaitHandle.WaitOne(2000)) {throw 'connect timeout'}
  $tcp.EndConnect($pending);$tcp.ReceiveTimeout=2000
  $stream=$tcp.GetStream();$buffer=New-Object byte[] 1024
  $bytes=$stream.Read($buffer,0,$buffer.Length)
  Write-Host ($address+': connected; greeting bytes='+$bytes)
 } catch {Write-Host ($address+': '+$_.Exception.Message)} finally {$tcp.Close()}
}
}
