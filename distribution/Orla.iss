#ifndef OrlaVersion
#error Ver required
#endif
[Setup]
AppId=DesignStudio.Orla
AppName=Orla
AppVersion={#OrlaVersion}
VersionInfoVersion={#OrlaVersion}.0
AppPublisher=Design Studio
AppPublisherURL=https://github.com/designstudio/Orla
AppUpdatesURL=https://github.com/designstudio/Orla/releases
DefaultDirName={localappdata}\Programs\Orla
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
SetupIconFile=..\crates\shell\res\orla.ico
UninstallDisplayIcon={app}\Orla.exe
OutputBaseFilename=Orla-Setup-{#OrlaVersion}-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=no
RestartApplications=no
UsePreviousTasks=no
[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
[CustomMessages]
brazilianportuguese.Login=Iniciar o Orla com o Windows
english.Login=Start Orla with Windows
brazilianportuguese.Start=Executar o Orla
english.Start=Launch Orla
[Tasks]
Name: "login"; Description: "{cm:Login}"; Flags: unchecked; Check: Fresh
[Files]
Source: "..\target\fast\smooth-desktop.exe"; DestDir: "{app}"; DestName: "Orla.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs
Source: "..\docs\ORLA.md"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{userprograms}\Orla"; Filename: "{app}\Orla.exe"
[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Orla"; ValueData: """{app}\Orla.exe"""; Tasks: login
[Run]
Filename: "{app}\Orla.exe"; Description: "{cm:Start}"; Flags: nowait postinstall skipifsilent
[UninstallDelete]
Type: files; Name: "{app}\Orla.new.exe"
Type: files; Name: "{app}\Orla.old.exe"
[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  Approved = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';
function Fresh: Boolean;
begin
  Result := not RegValueExists(HKCU, RunKey, 'Orla') and not RegValueExists(HKCU, RunKey, 'Smooth Islands');
end;
function QuitOrla(ProgramFile: String): Boolean;
var
  Code: Integer;
begin

  Result := True;
  if FileExists(ProgramFile) then begin
    Result := Exec(ProgramFile, '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0);
    Sleep(2600);
  end;
end;
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Old, NewVer: Int64;
begin
  Result := '';
  if GetPackedVersion(ExpandConstant('{app}\Orla.exe'), Old) and StrToVersion('{#OrlaVersion}.0', NewVer) and (Old > NewVer) then begin
    Result := 'Orla ' + VersionToStr(Old) + ' > {#OrlaVersion}';
    exit;
  end;
  ExtractTemporaryFile('Orla.exe');
  if not QuitOrla(ExpandConstant('{tmp}\Orla.exe')) then Result := 'Orla --quit';
end;
procedure CurStepChanged(Step: TSetupStep);
var
  Data: AnsiString;
begin
  if Step = ssPostInstall then begin
    if not Fresh then begin
      if RegValueExists(HKCU, RunKey, 'Smooth Islands') then begin
        if RegQueryBinaryValue(HKCU, Approved, 'Smooth Islands', Data) then
          RegWriteBinaryValue(HKCU, Approved, 'Orla', Data);
        RegDeleteValue(HKCU, Approved, 'Smooth Islands');
        RegDeleteValue(HKCU, RunKey, 'Smooth Islands');
      end;
      RegWriteStringValue(HKCU, RunKey, 'Orla', '"' + ExpandConstant('{app}\Orla.exe') + '"');
    end;
  end;
end;
function InitializeUninstall(): Boolean;
begin
  Result := QuitOrla(ExpandConstant('{app}\Orla.exe'));
end;
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Path: String;
begin
  if Step = usUninstall then
    if RegQueryStringValue(HKCU, RunKey, 'Orla', Path) and
        (CompareText(Path, '"' + ExpandConstant('{app}\Orla.exe') + '"') = 0) then begin
      RegDeleteValue(HKCU, RunKey, 'Orla');
      RegDeleteValue(HKCU, Approved, 'Orla');
    end;
end;
