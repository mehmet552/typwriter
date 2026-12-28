#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif
#ifndef MyStageDir
  #define MyStageDir "..\..\stage\typwriter-portable"
#endif
#ifndef MyOutputDir
  #define MyOutputDir "..\..\dist"
#endif
#ifndef MyIconFile
  #define MyIconFile "..\..\stage\typwriter-portable\typwriter.ico"
#endif

[Setup]
AppId={{8D6B4B5F-6F4A-4C61-9B18-7F9A3D0E2C51}
AppName=Typwriter
AppVersion={#MyAppVersion}
AppPublisher=Mehmet
AppPublisherURL=https://github.com/mehmet552/typwriter
AppSupportURL=https://github.com/mehmet552/typwriter/issues
AppUpdatesURL=https://github.com/mehmet552/typwriter/releases
DefaultDirName={autopf}\Typwriter
DefaultGroupName=Typwriter
AllowNoIcons=yes
LicenseFile=..\..\LICENSE
OutputDir={#MyOutputDir}
OutputBaseFilename=typwriter-{#MyAppVersion}-windows-x64-setup
SetupIconFile={#MyIconFile}
UninstallDisplayIcon={app}\typwriter.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#MyStageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Typwriter"; Filename: "{app}\typwriter.exe"; IconFilename: "{app}\typwriter.ico"
Name: "{group}\{cm:UninstallProgram,Typwriter}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Typwriter"; Filename: "{app}\typwriter.exe"; IconFilename: "{app}\typwriter.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\typwriter.exe"; Description: "{cm:LaunchProgram,Typwriter}"; Flags: nowait postinstall skipifsilent
