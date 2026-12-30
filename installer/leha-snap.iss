; LEHA Snap Windows Installer Script (Inno Setup 6)
; Copyright (c) 2026 Le Ha - Licensed under Apache License 2.0

#define MyAppName "LEHA Snap"
#define MyAppVersion "1.3.4"
#define MyAppPublisher "Le Ha"
#define MyAppURL "https://github.com/leha-os/leha-snap"
#define MyAppExeName "leha-snap.exe"

[Setup]
AppId={{E68D9A52-7D3B-4E11-B9A1-5C4F91E20100}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
AppCopyright=Copyright (c) 2026 Le Ha
DefaultDirName={autopf}\LEHA Snap
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=LEHA-Snap-Setup-{#MyAppVersion}
SetupIconFile=..\assets\branding\leha-snap.ico
WizardImageFile=..\assets\branding\installer-banner-100.bmp,..\assets\branding\installer-banner-150.bmp,..\assets\branding\installer-banner-200.bmp,..\assets\branding\installer-banner-250.bmp
WizardSmallImageFile=..\assets\branding\installer-small-100.bmp,..\assets\branding\installer-small-150.bmp,..\assets\branding\installer-small-200.bmp,..\assets\branding\installer-small-250.bmp
WizardImageStretch=yes
WizardStyle=modern
Compression=lzma2/ultra64
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
UninstallDisplayIcon={app}\{#MyAppExeName}
VersionInfoVersion={#MyAppVersion}.0
VersionInfoCompany=LEHA
VersionInfoDescription=LEHA Snap Setup
VersionInfoCopyright=Copyright (c) 2026 Le Ha
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "autostart"; Description: "Launch LEHA Snap automatically when Windows starts (Recommended)"; GroupDescription: "Startup:"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LEHA-Snap-Studio.html"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\NOTICE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion

Source: "..\INSTALL-VI-OCR.bat"; DestDir: "{app}"; Flags: ignoreversion

Source: "..\scripts\install-vi-ocr.ps1"; DestDir: "{app}\scripts"; Flags: ignoreversion
Source: "..\assets\branding\leha-snap.ico"; DestDir: "{app}\assets\branding"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\assets\branding\leha-snap.ico"
Name: "{group}\{#MyAppName} Studio (Offline Web)"; Filename: "{app}\LEHA-Snap-Studio.html"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\assets\branding\leha-snap.ico"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "LEHASnap"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
