; SudutWork Commercial Installer Script (Inno Setup 6)
; Build locally: powershell -ExecutionPolicy Bypass -File scripts\release.ps1

#define MyAppName "SudutWork"
#define MyAppVersion "0.3.9"
#define MyAppPublisher "RareCeh.Dev"
#define MyAppExeName "sudutwork.exe"
#define MyTaskName "SudutWorkAutoStart"

[Setup]
AppId={{8F6A9D14-4C3B-4E91-9A2E-71D5B308E2C1}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
VersionInfoVersion={#MyAppVersion}.0
VersionInfoCompany={#MyAppPublisher}
VersionInfoCopyright=Copyright (c) 2026 {#MyAppPublisher}
VersionInfoProductName={#MyAppName}
VersionInfoDescription={#MyAppName} Network Monitor Setup
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
MinVersion=10.0.15063
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
OutputDir=..\dist
OutputBaseFilename=SudutWork_Setup_{#MyAppVersion}
SetupIconFile=..\assets\sudutwork.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName} ({#MyAppPublisher})
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=force

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &Desktop shortcut"; GroupDescription: "Additional icons:"
Name: "autostart"; Description: "Start {#MyAppName} automatically at Windows logon (no daily UAC + live per-app speed)"; GroupDescription: "Startup:"

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; Point directly to sudutwork.exe so double-clicking always launches or brings up the floating window
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
; Register native Windows Interactive Highest logon task (--background starts silently in taskbar)
Filename: "{sys}\schtasks.exe"; \
  Parameters: "/Create /F /TN ""{#MyTaskName}"" /TR ""\""{app}\{#MyAppExeName}\"" --background"" /SC ONLOGON /RL HIGHEST"; \
  Tasks: autostart; Flags: runhidden waituntilterminated; StatusMsg: "Configuring SudutWork auto-start..."

; Launch SudutWork directly elevated (same token as Setup, zero extra UAC) so live ETW per-app works immediately
Filename: "{app}\{#MyAppExeName}"; \
  Description: "Launch {#MyAppName} now"; Flags: nowait postinstall skipifsilent runascurrentuser

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM {#MyAppExeName}"; Flags: runhidden; RunOnceId: "KillSudutWork"
Filename: "{sys}\schtasks.exe"; Parameters: "/Delete /TN ""{#MyTaskName}"" /F"; Flags: runhidden; RunOnceId: "RemoveSudutWorkTask"
