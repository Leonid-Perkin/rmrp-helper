#if Ver < EncodeVer(6, 0, 0) || Ver >= EncodeVer(7, 0, 0)
  #error Inno Setup 6 is required
#endif
#ifndef Version
  #error Version is required
#endif
[Setup]
AppId={{23039368-0183-4AB1-B0A2-33A42DE6BA89}
AppName=RMRP Helper
AppVersion={#Version}
AppVerName=RMRP Helper {#Version} Preview
AppPublisher=Леонид Перкин
AppPublisherURL=https://github.com/Leonid-Perkin/rmrp-helper
AppSupportURL=https://github.com/Leonid-Perkin/rmrp-helper/issues
AppUpdatesURL=https://github.com/Leonid-Perkin/rmrp-helper/releases
VersionInfoVersion={#Version}.0
VersionInfoDescription=Установка RMRP Helper Preview
VersionInfoCompany=Леонид Перкин
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\RMRP Helper
DisableDirPage=no
DisableProgramGroupPage=yes
DefaultGroupName=RMRP Helper
SetupIconFile=..\..\app.ico
UninstallDisplayIcon={app}\RMRP-helper.ico
WizardStyle=modern
OutputBaseFilename=RMRP-helper-windows-x86_64-Setup
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
CloseApplicationsFilter=RMRP-helper.exe
RestartApplications=no
UsePreviousAppDir=yes
UsePreviousTasks=yes

[Languages]
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "Создать ярлык на рабочем столе"; Flags: unchecked

[Files]
Source: "{#Binary}"; DestDir: "{app}"; DestName: "RMRP-helper.exe"; Flags: ignoreversion
Source: "..\..\app.ico"; DestDir: "{app}"; DestName: "RMRP-helper.ico"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\RMRP Helper"; Filename: "{app}\RMRP-helper.exe"; IconFilename: "{app}\RMRP-helper.ico"; WorkingDir: "{app}"
Name: "{userdesktop}\RMRP Helper"; Filename: "{app}\RMRP-helper.exe"; IconFilename: "{app}\RMRP-helper.ico"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\RMRP-helper.exe"; Description: "Запустить RMRP Helper"; Flags: nowait postinstall skipifsilent unchecked
