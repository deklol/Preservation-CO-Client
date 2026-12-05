# Read-only inspection of the disposable reference guest's legacy ANSI locale.
[CmdletBinding()]param()
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
if ($root -notmatch '^C:\\Users\\Public\\Documents\\ConquerLab\\native-server-[a-f0-9]{12}$') {throw 'Prepared native guest directory required.'}
$locale=Get-WinSystemLocale
Write-Host ('Legacy system locale: '+$locale.Name+'; process ANSI code page: '+[Text.Encoding]::Default.CodePage)
Write-Host ('SimSun installed: '+(Test-Path (Join-Path $env:WINDIR 'Fonts\simsun.ttc')))
Write-Host ('Microsoft YaHei installed: '+(Test-Path (Join-Path $env:WINDIR 'Fonts\msyh.ttc')))
