; PDH Cut's Windows installer.
;
; Built by build-app.yml with Inno Setup from the staged folder the .msi
; is also made of, so the two ship the same files; this is the one a
; person double-clicks, and it puts PDH Cut in the Start menu and can take
; it out again. Everything it needs is handed in on the command line:
;
;   iscc /DVersion=0.2.13 /DArch=x64compatible /DSuffix=x86_64 ^
;        /DStage=C:\...\stage\PDH-Cut-0.2.13-windows-x86_64 /DOut=C:\...\stage ^
;        assets\windows\pdh-cut.iss
;
; Arch is Inno's own word for the machine: x64compatible for the x86_64
; build (which also installs on ARM PCs, under emulation), arm64 for the
; native one. Suffix is the bundle's word for it, which names the file.

#ifndef Version
  #error Version is required
#endif
#ifndef Arch
  #error Arch is required: x64compatible or arm64
#endif
#ifndef Suffix
  #error Suffix is required: x86_64 or aarch64
#endif
#ifndef Stage
  #error Stage is required: the staged folder to install
#endif
#ifndef Out
  #define Out "."
#endif
#ifndef PayloadBytes
  #define _StagePayloadBytes 0
  #define _FindHandle FindFirst(AddBackslash(Stage) + "*", 0)
  #define _FindOk 1
  #sub _AddStageFile
    #define _FileName FindGetFileName(_FindHandle)
    #if _FileName != "." && _FileName != ".."
      #define _FileSize FileSize(AddBackslash(Stage) + _FileName)
      #if _FileSize > 0
        #expr _StagePayloadBytes = _StagePayloadBytes + _FileSize
      #endif
    #endif
  #endsub
  #if _FindHandle
    #for {_FindOk = 1; _FindOk; _FindOk = FindNext(_FindHandle)} _AddStageFile
    #expr FindClose(_FindHandle)
  #endif
  #define PayloadBytes Str(_StagePayloadBytes)
  #undef _StagePayloadBytes
  #undef _FindHandle
  #undef _FindOk
#endif

[Setup]
; One id for the life of the product, so an install over an older one is
; an upgrade and not a second copy.
AppId={{A4A40E66-369F-4241-8A98-E5744CB4D152}
AppName=PDH Cut
AppVersion={#Version}
AppVerName=PDH Cut {#Version}
AppPublisher=Pham Duc Hieu
AppPublisherURL=https://phamduchieu.site
AppSupportURL=https://github.com/phamduchieu3112/pdh-cut/issues
AppUpdatesURL=https://github.com/phamduchieu3112/pdh-cut/releases
DefaultDirName={autopf}\PDH Cut
DefaultGroupName=PDH Cut
DisableDirPage=no
AllowRootDirectory=no
DisableProgramGroupPage=yes
LicenseFile=..\..\LICENSE
OutputDir={#Out}
OutputBaseFilename=PDH-Cut-{#Version}-windows-{#Suffix}-setup
SetupIconFile=..\icons\pdh-cut.ico
UninstallDisplayIcon={app}\pdh-cut.ico
UninstallDisplayName=PDH Cut
CloseApplications=yes
RestartApplications=no
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
WizardSizePercent=145,125
WizardImageFile=installer-wizard-side.bmp
WizardSmallImageFile=installer-wizard-small.bmp
WizardImageStretch=no
ArchitecturesAllowed={#Arch}
ArchitecturesInstallIn64BitMode={#Arch}
; For the user alone unless they ask for the machine: no prompt for an
; administrator to install a video editor into one's own account.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
; Follow Windows' display language when the setup speaks it, and ask only
; when it does not.
ShowLanguageDialog=auto

[Languages]
; Every language the app ships. Inno Setup carries the official
; translations. The ones it keeps as unofficial - Chinese, Persian,
; Croatian, Bengali, Hindi, Indonesian, Urdu, Vietnamese - and the ones
; made official lately - Korean, Arabic and Thai, which an older compiler
; lacks - are vendored in languages/ from the Inno Setup 6.7.1 tree
; (https://github.com/jrsoftware/issrc/tree/is-6_7_1/Files/Languages),
; verbatim, so the setup offers them whatever the compiler on the build
; machine ships (#277). Some are in an older format, which the compiler
; still reads with the newer messages in English and a warning for each:
; Traditional Chinese 6.1, Urdu 6.1, Indonesian 6.4, and Bengali and Hindi
; 5.5.3, whose obsolete title and copyright font sizes it ignores.
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "italian"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "chinesesimplified"; MessagesFile: "languages\ChineseSimplified.isl"
Name: "chinesetraditional"; MessagesFile: "languages\ChineseTraditional.isl"
Name: "korean"; MessagesFile: "languages\Korean.isl"
Name: "croatian"; MessagesFile: "languages\Croatian.isl"
Name: "hungarian"; MessagesFile: "compiler:Languages\Hungarian.isl"
Name: "farsi"; MessagesFile: "languages\Farsi.isl"
Name: "dutch"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "hebrew"; MessagesFile: "compiler:Languages\Hebrew.isl"
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "ukrainian"; MessagesFile: "compiler:Languages\Ukrainian.isl"
Name: "arabic"; MessagesFile: "languages\Arabic.isl"
Name: "thai"; MessagesFile: "languages\Thai.isl"
Name: "bengali"; MessagesFile: "languages\Bengali.islu"
Name: "hindi"; MessagesFile: "languages\Hindi.islu"
Name: "indonesian"; MessagesFile: "languages\Indonesian.isl"
Name: "urdu"; MessagesFile: "languages\Urdu.isl"
Name: "vietnamese"; MessagesFile: "languages\Vietnamese.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Stage}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\icons\pdh-cut.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "installer-logo.bmp"; Flags: dontcopy
Source: "installer-progress.bmp"; Flags: dontcopy

[Icons]
Name: "{autoprograms}\PDH Cut"; Filename: "{app}\pdh-cut.exe"; IconFilename: "{app}\pdh-cut.ico"
; The way in when a graphics driver draws the window as coloured squares:
; it turns off Settings > General > Draw on the GPU, which that window hides.
Name: "{autoprograms}\PDH Cut (safe graphics)"; Filename: "{app}\pdh-cut.exe"; Parameters: "--software"; IconFilename: "{app}\pdh-cut.ico"
Name: "{autodesktop}\PDH Cut"; Filename: "{app}\pdh-cut.exe"; IconFilename: "{app}\pdh-cut.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\pdh-cut.exe"; Description: "{cm:LaunchProgram,PDH Cut}"; Flags: nowait postinstall skipifsilent

[CustomMessages]
; English defaults (also used as fallback for all other languages);
; the vendored translations stay verbatim.
RemoveLocalData=Remove PDH Cut's downloaded models, caches and logs as well?%n%n%1%n%nYour settings are kept.
RemoveLocalDataFailed=Could not remove all of PDH Cut's local data:%n%n%1%n%nSome files may be in use. You can delete this folder manually.
FixedDriveSpace=Available space on local fixed drives
DriveSpaceLine=%1   %2 GB free
DriveSpaceLineDisallowed=%1   %2 GB free (not allowed)
DriveSpaceUnavailable=No fixed-drive space information is available.
DriveCNotAllowed=Installing to drive C: is not allowed. Please choose a folder on another drive (for example, D:\PDH Cut).
InstallPathTooLong=Choose a shorter installation folder. The complete folder path can be at most %1 characters.
EstimatedRemaining=%1 min %2 sec

vietnamese.RemoveLocalData=Bạn có muốn xóa cả mô hình đã tải, bộ nhớ đệm và nhật ký của PDH Cut không?%n%n%1%n%nCài đặt của bạn vẫn được giữ lại.
vietnamese.RemoveLocalDataFailed=Không thể xóa toàn bộ dữ liệu cục bộ của PDH Cut:%n%n%1%n%nMột số tệp có thể đang được sử dụng. Bạn có thể xóa thủ công thư mục này.
vietnamese.FixedDriveSpace=Dung lượng còn trống trên các ổ đĩa cố định
vietnamese.DriveSpaceLine=%1   còn %2 GB
vietnamese.DriveSpaceLineDisallowed=%1   còn %2 GB (không được dùng)
vietnamese.DriveSpaceUnavailable=Không đọc được dung lượng của ổ đĩa cố định.
vietnamese.DriveCNotAllowed=Không được phép cài đặt vào ổ C:. Vui lòng chọn thư mục trên ổ đĩa khác (ví dụ: D:\PDH Cut).
vietnamese.InstallPathTooLong=Hãy chọn thư mục cài đặt ngắn hơn. Đường dẫn thư mục tối đa %1 ký tự.
vietnamese.EstimatedRemaining=%1 phút %2 giây

[Code]
const
  DriveFixed = 3;
  BytesPerGB = 1000000000.0;
  MaxInstallDirChars = 180;
  Ink = $00271811;
  Slate = $00554837;
  BrandGreen = $00436616;
  TrackColor = $00EBE7E5;

var
  DriveInfo: TNewMemo;
  ProgressCard, ProgressTrack, ProgressFill: TPanel;
  ProgressLogo, ProgressGradient: TBitmapImage;
  BrandLabel, SpeedLabel, SizeLabel: TNewStaticText;
  LastSampleAt: Int64;
  LastSampleMB, SpeedMB: Extended;
  InstallMB: Extended;

function WinDriveType(Root: String): LongWord;
  external 'GetDriveTypeW@kernel32.dll stdcall';
function UptimeMillis: Int64;
  external 'GetTickCount64@kernel32.dll stdcall';
function ProcessId: LongWord;
  external 'GetCurrentProcessId@kernel32.dll stdcall';
function CreateProbeFile(Name: String; Access, ShareMode, Security, Creation, Flags, Template: LongWord): LongWord;
  external 'CreateFileW@kernel32.dll stdcall';
function CloseProbeFile(Handle: LongWord): Boolean;
  external 'CloseHandle@kernel32.dll stdcall';
function RoundRegion(Left, Top, Right, Bottom, CornerWidth, CornerHeight: Integer): LongWord;
  external 'CreateRoundRectRgn@gdi32.dll stdcall';
function SetControlRegion(Window, Region: LongWord; Redraw: Boolean): Integer;
  external 'SetWindowRgn@user32.dll stdcall';
function DeleteRegion(Region: LongWord): Boolean;
  external 'DeleteObject@gdi32.dll stdcall';

function Decimal1(Value: Extended): String;
var
  Tenths: Int64;
  Separator: String;
begin
  Tenths := Round(Value * 10);
  Separator := '.';
  if ActiveLanguage = 'vietnamese' then Separator := ',';
  Result := IntToStr(Tenths div 10) + Separator + IntToStr(Tenths mod 10);
end;

function IsDriveC(Path: String): Boolean;
var
  Normalized: String;
begin
  Normalized := Trim(Path);
  if Copy(Normalized, 1, 4) = '\\?\' then
    Delete(Normalized, 1, 4);
  Result := UpperCase(ExtractFileDrive(Normalized)) = 'C:';
end;

function CanWriteInstallPath(Root: String): Boolean;
var
  ProbeDirectory, ProbePath: String;
  Handle: LongWord;
begin
  ProbeDirectory := AddBackslash(Root);
  if DirExists(ProbeDirectory + 'PDH Cut') then
    ProbeDirectory := ProbeDirectory + 'PDH Cut\';
  ProbePath := ProbeDirectory + '.pdh-cut-install-' + IntToStr(ProcessId) + '-' + IntToStr(UptimeMillis) + '.tmp';
  { CREATE_NEW and FILE_FLAG_DELETE_ON_CLOSE leave existing files alone and remove the probe automatically. }
  Handle := CreateProbeFile(ProbePath, $40000000, 0, 0, 1, $04000100, 0);
  Result := Handle <> $FFFFFFFF;
  if Result then CloseProbeFile(Handle);
end;

procedure FindInstallDrive;
var
  Drive, DriveCount: Integer;
  Root, SuggestedRoot, FreeLabel: String;
  FreeBytes, TotalBytes, BestBytes: Int64;
  AutoSelect: Boolean;
begin
  AutoSelect := ((WizardForm.PrevAppDir = '') or IsDriveC(WizardForm.PrevAppDir)) and
    (ExpandConstant('{param:DIR|}') = '') and (ExpandConstant('{param:LOADINF|}') = '');
  SuggestedRoot := '';
  FreeLabel := '';
  BestBytes := -1;
  DriveCount := 0;
  for Drive := Ord('C') to Ord('Z') do begin
    Root := Chr(Drive) + ':\';
    if WinDriveType(Root) <> DriveFixed then Continue;
    if not GetSpaceOnDisk64(Root, FreeBytes, TotalBytes) then Continue;
    DriveCount := DriveCount + 1;
    if FreeLabel <> '' then FreeLabel := FreeLabel + #13#10;
    if IsDriveC(Root) then
      FreeLabel := FreeLabel + FmtMessage(CustomMessage('DriveSpaceLineDisallowed'), [
        ExtractFileDrive(Root), Decimal1(FreeBytes / BytesPerGB)])
    else
      FreeLabel := FreeLabel + FmtMessage(CustomMessage('DriveSpaceLine'), [
        ExtractFileDrive(Root), Decimal1(FreeBytes / BytesPerGB)]);
    if AutoSelect and (not IsDriveC(Root)) and ((SuggestedRoot = '') or (FreeBytes > BestBytes)) then begin
      if CanWriteInstallPath(Root) then begin
        SuggestedRoot := Root;
        BestBytes := FreeBytes;
      end;
    end;
  end;
  if FreeLabel = '' then FreeLabel := CustomMessage('DriveSpaceUnavailable');
  DriveInfo.Text := FreeLabel;
  if DriveCount > 4 then
    DriveInfo.ScrollBars := ssVertical
  else
    DriveInfo.ScrollBars := ssNone;
  if SuggestedRoot <> '' then WizardForm.DirEdit.Text := SuggestedRoot + 'PDH Cut';
  Log('PDH Cut initial destination: ' + WizardDirValue);
end;

function FlatPanel(ParentControl: TWinControl; Color: TColor): TPanel;
begin
  Result := TPanel.Create(WizardForm);
  Result.Parent := ParentControl;
  Result.BevelOuter := bvNone;
  Result.BevelInner := bvNone;
  Result.ParentBackground := False;
  Result.StyleElements := [];
  Result.Color := Color;
end;

function FlatLabel(ParentControl: TWinControl; Color: TColor; Size: Integer): TNewStaticText;
begin
  Result := TNewStaticText.Create(WizardForm);
  Result.Parent := ParentControl;
  Result.AutoSize := False;
  Result.Font.Name := 'Segoe UI';
  Result.Font.Size := Size;
  Result.Font.Color := Color;
  Result.ShowAccelChar := False;
end;

procedure ClipToPill(Control: TPanel);
var
  Region: LongWord;
  Curve: Integer;
begin
  Curve := Control.Height;
  if Control.Width < Curve then Curve := Control.Width;
  Region := RoundRegion(0, 0, Control.Width + 1, Control.Height + 1, Curve, Curve);
  if (Region <> 0) and (SetControlRegion(Control.Handle, Region, True) = 0) then DeleteRegion(Region);
end;

procedure LayoutProgress;
var
  W, H, LogoWidth, LogoHeight, Margin, FooterY: Integer;
begin
  W := WizardForm.ClientWidth;
  H := WizardForm.ClientHeight;
  Margin := ScaleX(24);
  FooterY := H - ScaleY(39);
  LogoWidth := ScaleX(112);
  LogoHeight := ScaleY(112);
  ProgressCard.SetBounds(0, 0, W, H);
  ProgressLogo.SetBounds((W - LogoWidth) div 2, (H - LogoHeight) div 2 - ScaleY(20), LogoWidth, LogoHeight);
  BrandLabel.SetBounds(Margin, ProgressLogo.Top + LogoHeight + ScaleY(9), W - Margin * 2, ScaleY(30));
  ProgressTrack.SetBounds(Margin, FooterY - ScaleY(14), W - Margin * 2, ScaleY(7));
  ProgressGradient.SetBounds(0, 0, ProgressTrack.Width, ProgressTrack.Height);
  SpeedLabel.SetBounds(Margin, FooterY, W div 3 - Margin, ScaleY(23));
  SizeLabel.SetBounds(W div 3, FooterY, W - W div 3 - Margin, ScaleY(23));
  ClipToPill(ProgressTrack);
end;

procedure InitializeWizard;
var
  DriveHeading: TNewStaticText;
begin
  WizardForm.Color := clWhite;
  WizardForm.MainPanel.Color := clWhite;
  WizardForm.Bevel.Visible := False;
  WizardForm.Bevel1.Visible := False;
  WizardForm.BorderIcons := [biSystemMenu, biMinimize];
  WizardForm.PageNameLabel.Font.Color := BrandGreen;
  WizardForm.FinishedHeadingLabel.Font.Color := BrandGreen;
  WizardForm.LicenseMemo.Color := clWhite;
  WizardForm.TasksList.Color := clWhite;
  WizardForm.ReadyMemo.Color := clWhite;

  DriveHeading := FlatLabel(WizardForm.DirEdit.Parent, Ink, 10);
  DriveHeading.Caption := CustomMessage('FixedDriveSpace');
  DriveHeading.Font.Style := [fsBold];
  DriveHeading.SetBounds(WizardForm.DirEdit.Left, WizardForm.DirEdit.Top + WizardForm.DirEdit.Height + ScaleY(16),
    WizardForm.DirEdit.Width, ScaleY(19));
  DriveInfo := TNewMemo.Create(WizardForm);
  DriveInfo.Parent := WizardForm.DirEdit.Parent;
  DriveInfo.Color := clWhite;
  DriveInfo.ReadOnly := True;
  DriveInfo.BorderStyle := bsNone;
  DriveInfo.ScrollBars := ssNone;
  DriveInfo.SetBounds(DriveHeading.Left, DriveHeading.Top + DriveHeading.Height + ScaleY(3),
    DriveHeading.Width, ScaleY(80));
  FindInstallDrive;

  ProgressCard := FlatPanel(WizardForm, clWhite);
  ProgressCard.Visible := False;
  ProgressLogo := TBitmapImage.Create(WizardForm);
  ProgressLogo.Parent := ProgressCard;
  ProgressLogo.Stretch := True;
  ExtractTemporaryFile('installer-logo.bmp');
  ProgressLogo.Bitmap.LoadFromFile(ExpandConstant('{tmp}\installer-logo.bmp'));
  BrandLabel := FlatLabel(ProgressCard, Ink, 20);
  BrandLabel.Font.Name := 'Segoe UI Semibold';
  BrandLabel.Alignment := taCenter;
  BrandLabel.Caption := 'PDH Cut';
  SpeedLabel := FlatLabel(ProgressCard, Slate, 10);
  SizeLabel := FlatLabel(ProgressCard, Slate, 10);
  SizeLabel.Alignment := taRightJustify;
  ProgressTrack := FlatPanel(ProgressCard, TrackColor);
  ProgressFill := FlatPanel(ProgressTrack, $00E9A50E);
  ProgressFill.Visible := False;
  ProgressGradient := TBitmapImage.Create(WizardForm);
  ProgressGradient.Parent := ProgressFill;
  ProgressGradient.Stretch := True;
  ExtractTemporaryFile('installer-progress.bmp');
  ProgressGradient.Bitmap.LoadFromFile(ExpandConstant('{tmp}\installer-progress.bmp'));
  InstallMB := StrToInt64Def('{#PayloadBytes}', 0) / 1000000.0;
  LayoutProgress;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if ProgressCard = nil then Exit;
  ProgressCard.Visible := CurPageID = wpInstalling;
  if ProgressCard.Visible then begin
    LayoutProgress;
    ProgressCard.BringToFront;
    LastSampleAt := UptimeMillis;
    LastSampleMB := 0;
    SpeedMB := 0;
    SpeedLabel.Caption := '— MB/s';
    if InstallMB > 0 then
      SizeLabel.Caption := Decimal1(0) + ' MB / ' + Decimal1(InstallMB) + ' MB'
    else
      SizeLabel.Caption := '0%';
  end;
end;

procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
var
  Fraction, ExtractedMB, MeasuredSpeed: Extended;
  NowAt, Elapsed: Int64;
  FillWidth, SecondsLeft: Integer;
  Stats: String;
begin
  if (ProgressCard = nil) or (MaxProgress <= 0) then Exit;
  if ProgressTrack.Width <> WizardForm.ClientWidth - ScaleX(24) * 2 then LayoutProgress;
  Fraction := (CurProgress * 1.0) / MaxProgress;
  if Fraction < 0.0 then Fraction := 0.0;
  if Fraction > 1.0 then Fraction := 1.0;
  FillWidth := Round(Fraction * ProgressTrack.Width);
  if (FillWidth > 0) and ((ProgressFill.Width <> FillWidth) or (not ProgressFill.Visible)) then begin
    ProgressFill.SetBounds(0, 0, FillWidth, ProgressTrack.Height);
    ProgressGradient.Width := FillWidth;
    ClipToPill(ProgressFill);
    ProgressFill.Visible := True;
  end;
  NowAt := UptimeMillis;
  Elapsed := NowAt - LastSampleAt;
  if (Elapsed < 250) and (CurProgress < MaxProgress) then Exit;
  if InstallMB <= 0 then begin
    LastSampleAt := NowAt;
    SpeedLabel.Caption := '— MB/s';
    SizeLabel.Caption := IntToStr(Round(Fraction * 100)) + '%';
    Exit;
  end;
  ExtractedMB := Fraction * InstallMB;
  if Elapsed > 0 then begin
    MeasuredSpeed := 1000 * (ExtractedMB - LastSampleMB) / Elapsed;
    if SpeedMB <= 0 then SpeedMB := MeasuredSpeed
    else SpeedMB := 0.76 * SpeedMB + 0.24 * MeasuredSpeed;
  end;
  LastSampleAt := NowAt;
  LastSampleMB := ExtractedMB;
  Stats := Decimal1(ExtractedMB) + ' MB / ' + Decimal1(InstallMB) + ' MB';
  if SpeedMB > 0.05 then begin
    SpeedLabel.Caption := Decimal1(SpeedMB) + ' MB/s';
    SecondsLeft := Round((InstallMB - ExtractedMB) / SpeedMB);
    if SecondsLeft < 0 then SecondsLeft := 0;
    Stats := Stats + ' · ' + FmtMessage(CustomMessage('EstimatedRemaining'), [
      IntToStr(SecondsLeft div 60), IntToStr(SecondsLeft mod 60)]);
  end;
  SizeLabel.Caption := Stats;
end;

function InstallPathError: String;
begin
  Result := '';
  if IsDriveC(WizardDirValue) then begin
    Result := CustomMessage('DriveCNotAllowed');
    Exit;
  end;
  if Length(RemoveBackslashUnlessRoot(WizardDirValue)) > MaxInstallDirChars then
    Result := FmtMessage(CustomMessage('InstallPathTooLong'), [IntToStr(MaxInstallDirChars)]);
end;

function NextButtonClick(PageID: Integer): Boolean;
var
  Issue: String;
begin
  Result := True;
  if (PageID <> wpSelectDir) or WizardSilent then Exit;
  Issue := InstallPathError;
  if Issue = '' then Exit;
  MsgBox(Issue, mbError, MB_OK);
  Result := False;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := InstallPathError;
end;

// The models, caches and logs live in %LOCALAPPDATA%\site.phamduchieu.pdhcut
// (IDENTIFIER in pdh-cut-host's dirs.rs), apart from the program, and can
// run to gigabytes (#850). Offer to take them out too, No by default, and
// never in a silent uninstall. The settings in %APPDATA% stay.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: String;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    DataDir := ExpandConstant('{localappdata}\site.phamduchieu.pdhcut');
    if (not UninstallSilent) and DirExists(DataDir) then
      if SuppressibleMsgBox(FmtMessage(CustomMessage('RemoveLocalData'), [DataDir]),
          mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
        if not DelTree(DataDir, True, True, True) then
        begin
          Log('Failed to remove local data directory: ' + DataDir);
          SuppressibleMsgBox(FmtMessage(CustomMessage('RemoveLocalDataFailed'), [DataDir]),
            mbError, MB_OK, IDOK);
        end;
  end;
end;
