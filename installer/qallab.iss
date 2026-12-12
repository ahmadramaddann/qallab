; Built by .github/workflows/release.yml:  ISCC /DVersion=x.y.z installer\qallab.iss
; It never touches %APPDATA%\qallab, where the user's files are.
#ifndef Version
  #define Version "0.0.0"
#endif

[Setup]
AppId={{8E5C3B1A-6F0D-4C7E-9B2A-4D1F7A0C9E53}
AppName=Qallab
AppVersion={#Version}
AppPublisher=Qallab contributors
DefaultDirName={autopf}\Qallab
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.14393
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=qallab-{#Version}-setup
Compression=lzma2
SolidCompression=yes
AppMutex=Local\Qallab
CloseApplications=yes
UninstallDisplayIcon={app}\qallab.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
#if FileExists(CompilerPath + "Languages\Arabic.isl")
Name: "arabic"; MessagesFile: "compiler:Languages\Arabic.isl"
#endif

[Files]
Source: "..\target\release\qallab.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\suggestions\common.txt"; DestDir: "{app}\suggestions"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Qallab"; Filename: "{app}\qallab.exe"

[Registry]
; The program writes this itself when "Start with Windows" is ticked.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Qallab"; Flags: uninsdeletevalue dontcreatekey

[Run]
; Block all outbound traffic from the program, whatever it might try.
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""Qallab block"""; Flags: runhidden
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""Qallab block"" dir=out action=block program=""{app}\qallab.exe"" enable=yes"; Flags: runhidden
Filename: "{app}\qallab.exe"; Description: "{cm:LaunchProgram,Qallab}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
; Without /f this asks the program to close, which it does.
Filename: "{sys}\taskkill.exe"; Parameters: "/im qallab.exe"; Flags: runhidden; RunOnceId: "CloseQallab"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""Qallab block"""; Flags: runhidden; RunOnceId: "RemoveRule"
