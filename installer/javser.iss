#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#define AppName "Javser"
#define AppPublisher "Javser Project"
#define AppExeName "javser.exe"

[Setup]
AppId={{B62D6B48-5B21-4D45-9D0E-6F7D1C6B9A31}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={localappdata}\Programs\Javser
DefaultGroupName=Javser
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
MinVersion=10.0
OutputDir=output
OutputBaseFilename=JavserSetup
SetupIconFile=
UninstallDisplayIcon={app}\{#AppExeName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ChangesEnvironment=yes
CloseApplications= no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "addtopath"; Description: "Add Javser to the current user's PATH"; Flags: checkedonce
Name: "fileassoc"; Description: "Open .jv and .jvs files with Javser"; Flags: checkedonce

[Files]
Source: "dist\javser.exe"; DestDir: "{app}"; Flags: ignoreversion

[Registry]
; Add the install directory to the current user's PATH without replacing other entries.
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Flags: preservestringtype; Check: IsTaskSelected('addtopath') and NeedsAddPath(ExpandConstant('{app}'))

; Register both the new .jv extension and the existing .jvs extension.
Root: HKCU; Subkey: "Software\Classes\.jv"; ValueType: string; ValueName: ""; ValueData: "Javser.Source"; Flags: uninsdeletevalue; Check: IsTaskSelected('fileassoc')
Root: HKCU; Subkey: "Software\Classes\.jvs"; ValueType: string; ValueName: ""; ValueData: "Javser.Source"; Flags: uninsdeletevalue; Check: IsTaskSelected('fileassoc')
Root: HKCU; Subkey: "Software\Classes\Javser.Source"; ValueType: string; ValueName: ""; ValueData: "Javser source file"; Flags: uninsdeletekey; Check: IsTaskSelected('fileassoc')
Root: HKCU; Subkey: "Software\Classes\Javser.Source\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#AppExeName},0"; Check: IsTaskSelected('fileassoc')
Root: HKCU; Subkey: "Software\Classes\Javser.Source\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExeName}"" run ""%1"""; Check: IsTaskSelected('fileassoc')

[Code]
function NeedsAddPath(Param: string): Boolean;
var
  ExistingPath: string;
  NormalizedExisting: string;
  NormalizedParam: string;
begin
  Result := True;
  if RegQueryStringValue(HKCU, 'Environment', 'Path', ExistingPath) then
  begin
    NormalizedExisting := ';' + Lowercase(ExistingPath) + ';';
    NormalizedParam := ';' + Lowercase(Param) + ';';
    Result := Pos(NormalizedParam, NormalizedExisting) = 0;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ExistingPath: string;
  AppPath: string;
begin
  if CurUninstallStep = usUninstall then
  begin
    AppPath := ExpandConstant('{app}');
    if RegQueryStringValue(HKCU, 'Environment', 'Path', ExistingPath) then
    begin
      StringChangeEx(ExistingPath, ';' + AppPath, '', True);
      StringChangeEx(ExistingPath, AppPath + ';', '', True);
      if CompareText(ExistingPath, AppPath) = 0 then
        ExistingPath := '';
      RegWriteExpandStringValue(HKCU, 'Environment', 'Path', ExistingPath);
    end;
  end;
end;
