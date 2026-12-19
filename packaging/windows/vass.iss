#define AppName "VASS"
#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif
#ifndef BinaryPath
  #define BinaryPath "..\\..\\target\\x86_64-pc-windows-msvc\\release\\vass.exe"
#endif

[Setup]
AppId={{A45A4C27-CA7E-4E51-93A2-4D9A0D6B6A11}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=VASS Contributors
DefaultDirName={autopf}\\VASS
DefaultGroupName=VASS
DisableProgramGroupPage=yes
OutputDir=..\\..\\dist
OutputBaseFilename=VASS-{#AppVersion}-windows-x64-setup
ArchitecturesInstallIn64BitMode=x64
ArchitecturesAllowed=x64
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\\vass.exe

[Files]
Source: "{#BinaryPath}"; DestDir: "{app}"; Flags: ignoreversion

[Tasks]
Name: "addtopath"; Description: "Add VASS to the system PATH"; Flags: checkedonce

[Registry]
Root: HKLM; Subkey: "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Check: IsTaskSelected('addtopath'); Flags: preservestringtype

[Code]
function NeedRestart(): Boolean;
begin
  Result := False;
end;
