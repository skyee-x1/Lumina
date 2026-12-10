; Inno Setup script - builds Lumina-Setup.exe
; Compile with:  iscc /DMyAppVersion=0.1.0 /DMpvDll=libmpv-2.dll installer\lumina.iss

#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif
#ifndef MpvDll
  #define MpvDll "libmpv-2.dll"
#endif

[Setup]
AppId={{6F1C6E52-9B1D-4C77-8E0B-5A3D2C9A7B41}
AppName=Lumina
AppVersion={#MyAppVersion}
AppPublisher=Lumina
DefaultDirName={autopf}\Lumina
DefaultGroupName=Lumina
UninstallDisplayIcon={app}\lumina.exe
SetupIconFile=..\assets\icon.ico
OutputDir=..\dist
OutputBaseFilename=Lumina-Setup
Compression=lzma2/ultra64
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Per-user install by default (no admin prompt); the user can choose "all users".
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
WizardStyle=modern
DisableProgramGroupPage=yes

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Shortcuts:"
Name: "assoc"; Description: "Show Lumina in ""Open with"" for media files (MP4, MKV, MP3, FLAC...)"; GroupDescription: "File types:"

[Files]
Source: "..\dist\app\lumina.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\app\{#MpvDll}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Lumina"; Filename: "{app}\lumina.exe"
Name: "{autodesktop}\Lumina"; Filename: "{app}\lumina.exe"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\Lumina.Media"; ValueType: string; ValueName: ""; ValueData: "Media file"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\Lumina.Media\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\lumina.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.mp4\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.mkv\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.avi\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.mov\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.webm\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.mp3\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.wav\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.flac\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.m4a\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.ogg\OpenWithProgids"; ValueType: string; ValueName: "Lumina.Media"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc

[Run]
Filename: "{app}\lumina.exe"; Description: "Launch Lumina"; Flags: nowait postinstall skipifsilent
