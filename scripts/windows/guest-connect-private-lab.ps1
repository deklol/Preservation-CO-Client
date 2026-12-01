# Run in the enhanced reference session, not the separate Hyper-V console.
[CmdletBinding()]param([switch]$UseConsole)
$ErrorActionPreference='Stop'
if (-not $PSScriptRoot.StartsWith('C:\Users\Public\Documents\ConquerLab\5065-',[StringComparison]::OrdinalIgnoreCase)) { throw 'Prepared reference guest directory required.' }
$identity=[Security.Principal.WindowsIdentity]::GetCurrent()
$principal=New-Object Security.Principal.WindowsPrincipal($identity)
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    $arguments=@('-NoProfile','-NoExit','-ExecutionPolicy','Bypass','-File',('"'+$PSCommandPath+'"'))
    if ($UseConsole) { $arguments+='-UseConsole' }
    Start-Process powershell.exe -Verb RunAs -ArgumentList $arguments
    return
}
$profile=Get-Content (Join-Path $PSScriptRoot 'private-network.json') -Raw | ConvertFrom-Json
if ($profile.schema -ne 1 -or $profile.guestAddress -ne '10.50.65.2' -or $profile.serverAddress -ne '10.50.65.1') { throw 'Unexpected lab network profile.' }
$adapter=@(Get-NetAdapter | Where-Object { $_.MacAddress.Replace('-','') -eq $profile.macAddress })
if ($adapter.Count -ne 1) { throw 'Expected the exact transferred Hyper-V adapter MAC.' }
$index=$adapter[0].ifIndex
$client=Join-Path $PSScriptRoot 'client'
$serverList=Join-Path $client 'Server.dat'
$backup=Join-Path $PSScriptRoot 'Server.dat.before-private-network'
if (-not (Test-Path $backup)) {
    Copy-Item -LiteralPath $serverList -Destination $backup
    Get-NetIPConfiguration -InterfaceIndex $index | Format-List | Out-File (Join-Path $PSScriptRoot 'network-before.txt')
}
Set-NetIPInterface -InterfaceIndex $index -AddressFamily IPv4 -Dhcp Disabled
Get-NetIPAddress -InterfaceIndex $index -AddressFamily IPv4 -ErrorAction SilentlyContinue | Where-Object IPAddress -ne '10.50.65.2' | Remove-NetIPAddress -Confirm:$false
if (-not (Get-NetIPAddress -InterfaceIndex $index -IPAddress '10.50.65.2' -ErrorAction SilentlyContinue)) { New-NetIPAddress -InterfaceIndex $index -IPAddress '10.50.65.2' -PrefixLength 24 | Out-Null }
Get-NetRoute -InterfaceIndex $index -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue | Remove-NetRoute -Confirm:$false
Set-DnsClientServerAddress -InterfaceIndex $index -ResetServerAddresses
for ($attempt=0;$attempt -lt 20;$attempt++) {
    $address=Get-NetIPAddress -InterfaceIndex $index -IPAddress '10.50.65.2'
    if ($address.AddressState.ToString() -eq 'Preferred') { break }
    Start-Sleep -Milliseconds 500
}
$adapter | Format-Table Name,Status,MacAddress | Out-Host
Get-NetIPAddress -InterfaceIndex $index -AddressFamily IPv4 | Format-Table IPAddress,PrefixLength,AddressState | Out-Host
Get-NetRoute -InterfaceIndex $index -AddressFamily IPv4 | Format-Table DestinationPrefix,NextHop | Out-Host
$encoding=[Text.Encoding]::GetEncoding(28591)
$text=$encoding.GetString([IO.File]::ReadAllBytes($serverList))
if ([regex]::Matches($text,'(?m)^Ip\d+=(127\.0\.0\.1|10\.50\.65\.1)\r?$').Count -lt 1) { throw 'Expected the prepared private server list.' }
# Use a script block to avoid replacement-number ambiguity ($110...).
$text=[regex]::Replace($text,'(?m)^(Ip\d+=)[^\r\n]*',{param($match) $match.Groups[1].Value+'10.50.65.1'})
[IO.File]::WriteAllBytes($serverList,$encoding.GetBytes($text))
foreach ($process in @(Get-Process -Name Conquer -ErrorAction SilentlyContinue)) { if ($process.Path -eq (Join-Path $client 'Conquer.exe')) { Stop-Process -Id $process.Id } }
foreach ($port in @(9958,5816)) {
    $tcp=New-Object Net.Sockets.TcpClient
    try { $pending=$tcp.BeginConnect('10.50.65.1',$port,$null,$null);if (-not $pending.AsyncWaitHandle.WaitOne(5000)) { throw "Port $port timeout" };$tcp.EndConnect($pending);Write-Host "Private server port $port reachable" } finally { $tcp.Close() }
}
Write-Host 'Realm Lab5065. Requested player login: admin / admin. GM verification pending.'
if ($UseConsole) {
    $session=(Get-Process -Id $PID).SessionId
    Write-Host "Transferring this signed-in session $session to the VM console before legacy graphics initialization."
    & (Join-Path $env:WINDIR 'System32\tscon.exe') $session /dest:console
    if ($LASTEXITCODE -ne 0) { throw 'Console session transfer failed; original client was not started.' }
    Start-Sleep -Seconds 4
}
Start-Process (Join-Path $client 'Conquer.exe') -ArgumentList 'blacknull' -WorkingDirectory $client
