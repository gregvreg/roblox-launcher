; Installateur Windows (Inno Setup 6). Compilé par .github/workflows/release.yml :
;   iscc /DAppVersion=0.4.0 installer\setup.iss
; Installation par utilisateur, sans droits admin : la mise à jour depuis l'app passe sans fenêtre UAC.
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
AppId={{8E3C2B71-4F2A-4D8E-9A3C-5B1F7D6E2A90}
AppName=Roblox Launcher
AppVersion={#AppVersion}
AppPublisher=gregvreg
AppPublisherURL=https://github.com/gregvreg/roblox-launcher
DefaultDirName={localappdata}\Programs\Roblox Launcher
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\target\release
OutputBaseFilename=roblox-launcher-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\roblox-launcher.exe
UninstallDisplayName=Roblox Launcher

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\release\roblox-launcher.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Roblox Launcher"; Filename: "{app}\roblox-launcher.exe"
Name: "{autodesktop}\Roblox Launcher"; Filename: "{app}\roblox-launcher.exe"; Tasks: desktopicon

[Run]
; Sans "skipifsilent" : après une mise à jour silencieuse, l'app se relance toute seule.
Filename: "{app}\roblox-launcher.exe"; Description: "{cm:LaunchProgram,Roblox Launcher}"; Flags: nowait postinstall
