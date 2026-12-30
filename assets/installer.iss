; Makes dist\Pixel Valley Setup.exe: for one person, without an administrator.
; Needs /DVersion=x.y.z and the program built.
[Setup]
AppId=com.joaomelorodrigues.pixelvalley
AppName=Pixel Valley
AppVersion={#Version}
AppPublisher=Joao Rodrigues
AppPublisherURL=https://github.com/joaomelorodrigues/pixel-valley
DefaultDirName={localappdata}\Programs\Pixel Valley
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
MinVersion=10.0.19045
SetupIconFile=icon.ico
UninstallDisplayIcon={app}\Pixel Valley.exe
AppMutex=PixelValleyIsRunning
CloseApplications=force
WizardStyle=modern
SolidCompression=yes
OutputDir=..\dist
OutputBaseFilename=Pixel Valley {#Version} Setup

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\pixel-valley.exe"; DestDir: "{app}"; DestName: "Pixel Valley.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Pixel Valley"; Filename: "{app}\Pixel Valley.exe"

[Run]
Filename: "{app}\Pixel Valley.exe"; Description: "Open Pixel Valley"; Flags: nowait postinstall skipifsilent

[Registry]
Root: HKCU; Subkey: "Software\Pixel Valley"; Flags: uninsdeletekey dontcreatekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "Pixel Valley"; Flags: uninsdeletevalue dontcreatekey
