param(
    [string]$Version = '0.4.0',
    [string]$Binary = 'dist/RMRP-helper-windows-x86_64.exe',
    [string]$Output = 'dist'
)
$ErrorActionPreference = 'Stop'
$compiler = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
$tool = Get-Item $compiler
if ($tool.VersionInfo.FileMajorPart -ne 6) { throw 'Expected Inno Setup 6' }
Write-Host "ISCC $($tool.VersionInfo.FileVersion) SHA256 $((Get-FileHash $compiler).Hash)"
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid version' }
$exe = (Resolve-Path $Binary).Path
if ((& $exe --version) -ne "RMRP-helper $Version" -or $LASTEXITCODE) { throw 'Wrong payload version' }
$dest = (Resolve-Path $Output).Path
$name = 'RMRP-helper-windows-x86_64-Setup.exe'
$setup = Join-Path $dest $name
if (Test-Path $setup) { throw 'Output already exists' }
& $compiler "/DVersion=$Version" "/DBinary=$exe" "/O$dest" "$PSScriptRoot\setup.iss"
if ($LASTEXITCODE -or !(Test-Path $setup)) { throw 'ISCC failed' }
"$((Get-FileHash $setup -Algorithm SHA256).Hash.ToLowerInvariant())  $name" |
    Set-Content -Encoding ascii "$setup.sha256"
