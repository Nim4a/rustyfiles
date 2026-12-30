; Dusty files — per-user installer (no admin rights needed).
; Built in CI from the collected publish\ folder. ISCC /DAppVersion=<ver> overrides the version.
#ifndef AppVersion
  #define AppVersion "1.1.0"
#endif
#define MyAppName "Dusty files"
#define MyAppExeName "DustyFiles.exe"
#define MyAppPublisher "Nim4a"

[Setup]
AppId={{9C7E4A20-5B3D-4F1E-8A6C-2D9E0F1A3B5C}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\DustyFiles
DefaultGroupName={#MyAppName}
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=DustyFiles-{#AppVersion}-win-x64-setup
Compression=lzma2/max
SolidCompression=yes
SetupIconFile=..\crates\rf-app\assets\rustyfiles.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
ArchitecturesInstallIn64BitMode=x64compatible
WizardStyle=modern
DisableProgramGroupPage=yes
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Files]
Source: "..\publish\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent