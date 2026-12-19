#define AppName "VASS"
#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif
#ifndef AppArchitecture
  #define AppArchitecture "x64"
#endif
#ifndef AllowedArchitecture
  #define AllowedArchitecture "x64compatible"
#endif
#ifndef BinaryPath
  #define BinaryPath "..\\..\\target\\x86_64-pc-windows-msvc\\release\\vass.exe"
#endif

[Setup]
AppId={{A45A4C27-CA7E-4E51-93A2-4D9A0D6B6A11}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=VASS Contributors
DefaultDirName={autopf}\VASS
DefaultGroupName=VASS
DisableProgramGroupPage=yes
OutputDir=..\..\dist
OutputBaseFilename=VASS-{#AppVersion}-windows-{#AppArchitecture}-setup
SetupArchitecture=x64
ArchitecturesAllowed={#AllowedArchitecture}
ArchitecturesInstallIn64BitMode={#AllowedArchitecture}
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\vass.exe

[Files]
Source: "{#BinaryPath}"; DestDir: "{app}"; Flags: ignoreversion

[Tasks]
Name: "addtopath"; Description: "Add VASS to the system PATH"; Flags: checkedonce

[Code]
const
  EnvironmentKey = 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment';

function NormalizePathEntry(const Value: String): String;
begin
  Result := Trim(Value);
  while (Length(Result) > 3) and (Result[Length(Result)] = '\') do
    Delete(Result, Length(Result), 1);
end;

function PathContainsEntry(const PathValue, Entry: String): Boolean;
var
  StartAt, Position: Integer;
  Token: String;
begin
  Result := False;
  StartAt := 1;
  while StartAt <= Length(PathValue) do
  begin
    Position := StartAt;
    while (Position <= Length(PathValue)) and (PathValue[Position] <> ';') do
      Position := Position + 1;
    Token := NormalizePathEntry(Copy(PathValue, StartAt, Position - StartAt));
    if CompareText(Token, NormalizePathEntry(Entry)) = 0 then
    begin
      Result := True;
      Exit;
    end;
    StartAt := Position + 1;
  end;
end;

function PathWithoutEntry(const PathValue, Entry: String): String;
var
  StartAt, Position: Integer;
  Token: String;
begin
  Result := '';
  StartAt := 1;
  while StartAt <= Length(PathValue) do
  begin
    Position := StartAt;
    while (Position <= Length(PathValue)) and (PathValue[Position] <> ';') do
      Position := Position + 1;
    Token := Trim(Copy(PathValue, StartAt, Position - StartAt));
    if (Token <> '') and
       (CompareText(NormalizePathEntry(Token), NormalizePathEntry(Entry)) <> 0) then
    begin
      if Result <> '' then
        Result := Result + ';';
      Result := Result + Token;
    end;
    StartAt := Position + 1;
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  ExistingPath, InstallDir, NewPath: String;
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
  begin
    InstallDir := ExpandConstant('{app}');
    if RegQueryStringValue(HKEY_LOCAL_MACHINE, EnvironmentKey, 'Path', ExistingPath) then
    begin
      if not PathContainsEntry(ExistingPath, InstallDir) then
      begin
        NewPath := ExistingPath;
        if (NewPath <> '') and (NewPath[Length(NewPath)] <> ';') then
          NewPath := NewPath + ';';
        NewPath := NewPath + InstallDir;
        if not RegWriteExpandStringValue(HKEY_LOCAL_MACHINE, EnvironmentKey, 'Path', NewPath) then
          RaiseException('Could not add VASS to the system PATH.');
      end;
    end
    else
    begin
      if not RegWriteExpandStringValue(HKEY_LOCAL_MACHINE, EnvironmentKey, 'Path', InstallDir) then
        RaiseException('Could not create the system PATH entry for VASS.');
    end;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ExistingPath, NewPath, InstallDir: String;
begin
  if CurUninstallStep = usUninstall then
  begin
    InstallDir := ExpandConstant('{app}');
    if RegQueryStringValue(HKEY_LOCAL_MACHINE, EnvironmentKey, 'Path', ExistingPath) then
    begin
      NewPath := PathWithoutEntry(ExistingPath, InstallDir);
      if NewPath <> ExistingPath then
        RegWriteExpandStringValue(HKEY_LOCAL_MACHINE, EnvironmentKey, 'Path', NewPath);
    end;
  end;
end;
