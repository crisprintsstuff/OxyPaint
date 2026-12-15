[Setup]
AppId=OxyPaint
AppName=OxyPaint
AppVersion={#AppVersion}
AppPublisher=crisprintsstuff
DefaultDirName={localappdata}\Programs\OxyPaint
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\OxyPaint.exe
OutputDir=..\..\dist
OutputBaseFilename=OxyPaint-{#AppVersion}-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "..\..\target\release\oxypaint.exe"; DestDir: "{app}"; DestName: "OxyPaint.exe"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\OxyPaint"; Filename: "{app}\OxyPaint.exe"; WorkingDir: "{userdocs}"
