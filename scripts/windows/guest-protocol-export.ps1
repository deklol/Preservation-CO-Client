# Transfers only the bounded wire journal and its counter/provenance log.
[CmdletBinding()]param()
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$' -or (Split-Path -Leaf $PSScriptRoot) -notmatch '^reference-hook-[a-f0-9]{32}$') {throw 'Prepared private hook directory required.'}
$upload=Get-Content (Join-Path $root 'snapshot-upload.json') -Raw | ConvertFrom-Json
if ($upload.host -ne '10.50.65.1' -or $upload.port -ne 9866 -or $upload.token -notmatch '^[a-f0-9]{64}$') {throw 'Unexpected private upload profile.'}
function Hash([string]$Path) {
 $stream=[IO.File]::OpenRead($Path);$sha=[Security.Cryptography.SHA256]::Create()
 try {return ([BitConverter]::ToString($sha.ComputeHash($stream))).Replace('-','').ToLowerInvariant()} finally {$stream.Dispose();$sha.Dispose()}
}
$captures=@(Get-ChildItem -LiteralPath $PSScriptRoot -Filter 'game-wire-*.bin' -File)
if ($captures.Count -ne 1 -or $captures[0].Length -lt 8 -or $captures[0].Length -gt 2097160) {throw 'Expected exactly one bounded capture from this fresh hook transfer.'}
$wire=$captures[0];$id=$wire.BaseName.Substring(10)
if ($id -notmatch '^\d+$') {throw 'Unexpected wire file name.'}
$trace=Join-Path $PSScriptRoot ('game-trace-'+$id+'.log')
if ((Get-Item $trace).Length -gt 65536 -or (Get-Content $trace -Raw) -notmatch 'wire_bytes=\d+ wire_dropped=0 account_bytes_excluded=true') {throw 'Incomplete or dropped capture; preserve local evidence, do not certify.'}
$work=Join-Path $PSScriptRoot 'protocol-export';New-Item -ItemType Directory $work | Out-Null
Copy-Item $wire.FullName (Join-Path $work 'wire.bin');Copy-Item $trace (Join-Path $work 'trace.log')
$config=Get-Content (Join-Path $root 'native-config.json') -Raw | ConvertFrom-Json
@{schema=1;accountTrafficCaptured=$false;clientSha256=(Hash (Join-Path $config.clientDirectory 'Conquer.exe'));serverSha256=(Hash (Join-Path $root 'server\GameServer\MsgServer.exe'));hookSha256=(Hash (Join-Path $PSScriptRoot 'reference_hook.dll'));capturedUtc=[DateTime]::UtcNow.ToString('o');wireSha256=(Hash (Join-Path $work 'wire.bin'));traceSha256=(Hash (Join-Path $work 'trace.log'))} | ConvertTo-Json | Set-Content -Encoding ASCII (Join-Path $work 'manifest.json')
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive=Join-Path $PSScriptRoot 'protocol.zip';[IO.Compression.ZipFile]::CreateFromDirectory($work,$archive)
$sha=Hash $archive;$size=(Get-Item $archive).Length
$socket=New-Object Net.Sockets.TcpClient
try {
 $socket.Connect($upload.host,[int]$upload.port);$socket.ReceiveTimeout=15000;$socket.SendTimeout=15000
 $network=$socket.GetStream();$header=[Text.Encoding]::ASCII.GetBytes("NATIVE-SNAPSHOT1`n"+$upload.token+"`n"+$size+"`n"+$sha+"`n");$network.Write($header,0,$header.Length)
 $file=[IO.File]::OpenRead($archive);try {$file.CopyTo($network)}finally{$file.Dispose()}
 $reader=New-Object IO.StreamReader($network);$ack=$reader.ReadLine()
 if ($ack -ne ('OK '+$sha)) {throw 'Private receiver acknowledgement mismatch.'}
 Write-Host ('Protocol capture transferred and verified: '+$size+' bytes; '+$sha)
} finally {$socket.Close()}
