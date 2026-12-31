; Makes dist\Rust Wallpapers Setup.exe: for one person, without an administrator.
; Needs /DVersion=x.y.z and the program built.
[Setup]
AppId=com.joaomelorodrigues.rustwallpapers
AppName=Rust Wallpapers
AppVersion={#Version}
AppPublisher=Joao Rodrigues
AppPublisherURL=https://github.com/joaomelorodrigues/rust-wallpapers
DefaultDirName={localappdata}\Programs\Rust Wallpapers
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
MinVersion=10.0.19045
SetupIconFile=icon.ico
UninstallDisplayIcon={app}\Rust Wallpapers.exe
AppMutex=RustWallpapersIsRunning
CloseApplications=force
WizardStyle=modern
SolidCompression=yes
OutputDir=..\dist
OutputBaseFilename=Rust Wallpapers {#Version} Setup

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\rust-wallpapers.exe"; DestDir: "{app}"; DestName: "Rust Wallpapers.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Rust Wallpapers"; Filename: "{app}\Rust Wallpapers.exe"

[Run]
Filename: "{app}\Rust Wallpapers.exe"; Description: "Open Rust Wallpapers"; Flags: nowait postinstall skipifsilent

[Registry]
Root: HKCU; Subkey: "Software\Rust Wallpapers"; Flags: uninsdeletekey dontcreatekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "Rust Wallpapers"; Flags: uninsdeletevalue dontcreatekey
