# Only disposable GitHub-hosted runners. Never clean a user's installation or data.
$ErrorActionPreference = 'Stop'
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or !$IsWindows) { throw 'Requires hosted Windows runner' }
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{23039368-0183-4AB1-B0A2-33A42DE6BA89}_is1'
$menu = Join-Path ([Environment]::GetFolderPath('Programs')) 'RMRP Helper.lnk'
$desktop = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'RMRP Helper.lnk'
$data = Join-Path $env:APPDATA 'rmrp-helper\data'
$state = Join-Path $env:APPDATA 'RMRP-helper 0.1.0 — Preview\data'
$work = Join-Path $env:RUNNER_TEMP ([guid]::NewGuid().ToString())
$dir = Join-Path $work 'Приложения с пробелами\RMRP Helper'
$exe = Join-Path $dir 'RMRP-helper.exe'
$setup = (Resolve-Path 'dist/RMRP-helper-windows-x86_64-Setup.exe').Path
foreach ($p in @($key,$menu,$desktop,$data,$state,$work)) {
    if (Test-Path -LiteralPath $p) { throw "Non-empty test environment: $p" }
}
New-Item -ItemType Directory -Path $work | Out-Null
function Invoke-Wizard([string]$File, [string]$Options) {
    $proc = Start-Process -FilePath $File -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- $Options" -Wait -PassThru
    if ($proc.ExitCode -ne 0) { throw "Setup/uninstall failed: $($proc.ExitCode)" }
}
function Assert-Installation([string]$Version, [bool]$Shortcut) {
    $info = Get-ItemProperty -LiteralPath $key
    if ($info.DisplayVersion -ne $Version -or $info.Publisher -ne 'Леонид Перкин' -or
        $info.InstallLocation.TrimEnd('\') -ne $dir -or !(Test-Path ($info.DisplayIcon.Split(',')[0].Trim('"')))) {
        throw 'Invalid installed programs metadata'
    }
    if ((Test-Path $desktop) -ne $Shortcut) { throw 'Unexpected desktop shortcut state' }
    # WScript.Shell may return an ANSI/8.3 target. Read the Unicode shell property.
    $shell = New-Object -ComObject Shell.Application
    foreach ($link in @($menu,$desktop)) {
        if ($link -eq $desktop -and !$Shortcut) { continue }
        if (!(Test-Path -LiteralPath $link)) { throw "Missing shortcut $link" }
        $folder = $shell.Namespace((Split-Path -Parent $link))
        $item = $folder.ParseName((Split-Path -Leaf $link))
        $target = [Environment]::ExpandEnvironmentVariables($item.ExtendedProperty('System.Link.TargetParsingPath'))
        Write-Host "Shell shortcut $link -> $target"
        if ($target -ne $exe -or !(Test-Path -LiteralPath $target -PathType Leaf)) {
            throw "Wrong shortcut target '$target', expected '$exe'"
        }
    }
    if ((& $exe --version) -ne "RMRP-helper $Version" -or $LASTEXITCODE) { throw 'Wrong installed version' }
    & $exe --self-check
    if ($LASTEXITCODE) { throw 'Installed self-check failed' }
    Write-Host "Verified $Version, files, registry, menu and desktop=$Shortcut at $dir"
}
function Remove-TestInstallation {
    $uninstaller = (Get-ItemProperty -LiteralPath $key).UninstallString.Trim('"')
    if ((Split-Path $uninstaller) -ne $dir) { throw 'Unexpected uninstaller path' }
    Invoke-Wizard $uninstaller ''
    Start-Sleep -Seconds 2
    foreach ($p in @($key,$menu,$desktop,$dir)) {
        if (Test-Path -LiteralPath $p) { throw "Uninstall residue: $p" }
    }
    Write-Host 'Uninstalled without program, registry or shortcut residue'
}
# The old release was portable only. Wrap its verified payload for an upgrade fixture.
$old = Join-Path $work 'previous.exe'
Invoke-WebRequest 'https://github.com/Leonid-Perkin/rmrp-helper/releases/download/v0.3.0/RMRP-helper-windows-x86_64.exe' -OutFile $old
if ((Get-FileHash $old).Hash -ne '4103972d121c63c26eba71d8d5a143d1843f2868121ae1bf1201404d3a03f1a3') { throw 'Wrong fixture hash' }
& "$PSScriptRoot\build.ps1" -Version 0.3.0 -Binary $old -Output $work
Invoke-Wizard (Join-Path $work 'RMRP-helper-windows-x86_64-Setup.exe') "/DIR=`"$dir`""
Assert-Installation '0.3.0' $false
New-Item -ItemType Directory -Path $data,$state | Out-Null
$db = Join-Path $data 'rmrp.sqlite3'
$ron = Join-Path $state 'app.ron'
python -c "import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); c.execute('CREATE TABLE fixture(id INTEGER)'); c.commit()" $db
if ($LASTEXITCODE) { throw 'Fixture creation failed' }
'{"appearance":"(profiles:[(name:\"Тест\")],favorites:[(stable_id:\"a74b8475-c303-5907-a936-f387ef4982d3\")],templates:[(title:\"Пример\",text:\"RP\")])"}' | Set-Content -Encoding utf8 $ron
$before = (Get-FileHash $db,$ron).Hash -join ','
function Assert-Data {
    if (((Get-FileHash $db,$ron).Hash -join ',') -ne $before) { throw 'User data changed' }
    Write-Host 'SQLite and app.ron preserved byte-for-byte'
}
Invoke-Wizard $setup '/TASKS=desktopicon'
Assert-Installation '0.4.0' $true
Assert-Data
Invoke-Wizard $setup ''
Assert-Installation '0.4.0' $true
Assert-Data
if ((Get-FileHash $exe).Hash -ne (Get-FileHash 'dist/RMRP-helper-windows-x86_64.exe').Hash) { throw 'Payload differs from portable' }
Remove-TestInstallation
Assert-Data
Invoke-Wizard $setup "/DIR=`"$dir`""
Assert-Installation '0.4.0' $false
Assert-Data
# Try a native window only after preservation checks, with disposable fixtures.
$stderr = Join-Path $work 'window-error.log'
$app = Start-Process -FilePath $exe -PassThru -RedirectStandardError $stderr -RedirectStandardOutput (Join-Path $work 'window-output.log')
$detected = $false
for ($i=0; $i -lt 30 -and !$app.HasExited; $i++) {
    Start-Sleep -Milliseconds 500
    $app.Refresh()
    if ($app.MainWindowTitle -like 'RMRP-helper 0.4.0*') {
        $detected = $true
        Write-Host "Native window detected: $($app.MainWindowTitle)"
        break
    }
}
if (!$app.HasExited) {
    if (!$app.CloseMainWindow() -or !$app.WaitForExit(15000)) { throw 'Window did not close normally' }
    if (!$detected -or $app.ExitCode -ne 0) { throw 'No verified main window or abnormal exit' }
} else {
    $app.WaitForExit()
    $diagnostic = Get-Content -LiteralPath $stderr -Raw
    Write-Host "Window startup exited $($app.ExitCode): $diagnostic"
    # Do not silently classify a crash, invalid installation or panic as a headless runner.
    if (!$diagnostic -or $diagnostic -match 'panicked at' -or
        $app.ExitCode -ne 1 -or
        $diagnostic.Trim() -notmatch '^Error: (OpenGL\(PainterError\("egui_glow requires opengl 2\.0\+\. *"\)\)|NoGlutinConfigs\(.*\))$') {
        throw 'Unexpected GUI startup failure'
    }
    Write-Warning 'No suitable OpenGL configuration on runner. Interactive GUI unverified.'
}
$before = (Get-FileHash $db,$ron).Hash -join ','
Remove-TestInstallation
Assert-Data
