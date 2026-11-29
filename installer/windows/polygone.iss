#ifndef MyAppVersion
  #define MyAppVersion "2.2.0-beta.1"
#endif

#define MyAppName "Polygone Network"
#define MyAppPublisher "Polygone Network"
#define MyAppURL "https://github.com/lvs0/Polygone-Network"

[Setup]
AppId={{7F3B9E64-4C2D-4A18-9B6A-5D0E2C1A8F31}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={localappdata}\Programs\Polygone
DefaultGroupName={#MyAppName}
UninstallDisplayIcon={app}\polygone.exe
OutputDir=..\..\dist
OutputBaseFilename=polygone-{#MyAppVersion}-windows-x86_64
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
ChangesEnvironment=yes

[Files]
Source: "..\..\target\x86_64-pc-windows-msvc\release\polygone.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\x86_64-pc-windows-msvc\release\polygone-gateway.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\target\x86_64-pc-windows-msvc\release\polygone-node.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\web\*"; DestDir: "{app}\web"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Polygone"; Filename: "{app}\polygone.exe"
Name: "{group}\Polygone Gateway"; Filename: "{app}\polygone-gateway.exe"; Parameters: "--help"
Name: "{group}\Polygone Node"; Filename: "{app}\polygone-node.exe"; Parameters: "--help"
Name: "{group}\Désinstaller Polygone"; Filename: "{uninstallexe}"

[Code]
const
  EnvironmentKey = 'Environment';
  PathValue = 'Path';

procedure AddToUserPath(const Dir: string);
var
  OldPath, NewPath: string;
begin
  if RegQueryStringValue(HKEY_CURRENT_USER, EnvironmentKey, PathValue, OldPath) then
  begin
    if Pos(Uppercase(Dir), Uppercase(OldPath)) > 0 then
      Exit;
    if OldPath = '' then
      NewPath := Dir
    else
      NewPath := OldPath + ';' + Dir;
  end
  else
    NewPath := Dir;
  RegWriteStringValue(HKEY_CURRENT_USER, EnvironmentKey, PathValue, NewPath);
end;

procedure RemoveFromUserPath(const Dir: string);
var
  OldPath, NewPath: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvironmentKey, PathValue, OldPath) then
    Exit;
  if Pos(Uppercase(Dir), Uppercase(OldPath)) = 0 then
    Exit;
  NewPath := OldPath;
  StringChangeEx(NewPath, Dir + ';', '', True);
  StringChangeEx(NewPath, ';' + Dir, '', True);
  StringChangeEx(NewPath, Dir, '', True);
  RegWriteStringValue(HKEY_CURRENT_USER, EnvironmentKey, PathValue, NewPath);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    AddToUserPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromUserPath(ExpandConstant('{app}'));
end;
