; ═══════════════════════════════════════════════════════════════
;  Tsuru Launcher (Rust + Tauri v2) — Inno Setup 打包脚本
;
;  用法：
;    "C:\Users\<你>\AppData\Local\Programs\Inno Setup 6\ISCC.exe" setup\Tsuru-Rust.iss
;
;  前置：将编译产物 tsuru-launcher.exe (重命名为 TsuruLauncher.exe)、
;  WebView2Loader.dll 与 LICENSE 放入 release-dist\Tsuru-Rust-v2.0.1\
; ═══════════════════════════════════════════════════════════════

#define MyAppName "Tsuru Launcher (Rust)"
#ifndef MyAppVersion
  #define MyAppVersion "2.0.1"
#endif
#define MyAppPublisher "Tsuru"
#define MyAppURL "https://github.com/LinYiZhiYao/TsuruLauncher-Rust"
#define MyAppExeName "TsuruLauncher.exe"

[Setup]
; 独立 AppId，与 WPF 版互不冲突、可并存安装
AppId={{9E81D4A2-7B5F-4C13-9A2E-6F38C1B4D702}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
VersionInfoVersion={#MyAppVersion}
SetupIconFile=..\src-tauri\icons\icon.ico
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
OutputDir=..\release-dist
OutputBaseFilename=Tsuru-Launcher-Rust-Setup-v{#MyAppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ChangesAssociations=yes
ArchitecturesInstallIn64BitMode=x64compatible
ArchitecturesAllowed=x64compatible
UninstallDisplayName={#MyAppName}
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"
Name: "mrpackassoc"; Description: "Associate .mrpack modpack files with Tsuru Launcher (Rust)"; GroupDescription: "File associations:"; Flags: unchecked

[Registry]
Root: HKA; Subkey: "Software\Classes\.mrpack"; ValueType: string; ValueName: ""; ValueData: "TsuruLauncherRust.MrPack"; Flags: uninsdeletevalue; Tasks: mrpackassoc
Root: HKA; Subkey: "Software\Classes\TsuruLauncherRust.MrPack"; ValueType: string; ValueName: ""; ValueData: "Modrinth Modpack (.mrpack)"; Flags: uninsdeletekey; Tasks: mrpackassoc
Root: HKA; Subkey: "Software\Classes\TsuruLauncherRust.MrPack\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#MyAppExeName},0"; Tasks: mrpackassoc
Root: HKA; Subkey: "Software\Classes\TsuruLauncherRust.MrPack\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: mrpackassoc

[Files]
Source: "..\release-dist\Tsuru-Rust-v{#MyAppVersion}\TsuruLauncher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\release-dist\Tsuru-Rust-v{#MyAppVersion}\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent

[Code]
const
  WebView2DownloadUrl = 'https://developer.microsoft.com/microsoft-edge/webview2/';
  WebView2RegKey32 = 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
  WebView2RegKey64 = 'SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

function HasWebView2Runtime: Boolean;
var
  Ver: String;
begin
  Result :=
    (RegQueryStringValue(HKLM, WebView2RegKey32, 'pv', Ver) and (Ver <> '') and (Ver <> '0.0.0.0')) or
    (RegQueryStringValue(HKCU, WebView2RegKey64, 'pv', Ver) and (Ver <> '') and (Ver <> '0.0.0.0')) or
    (RegQueryStringValue(HKLM, WebView2RegKey64, 'pv', Ver) and (Ver <> '') and (Ver <> '0.0.0.0'));
end;

function InitializeSetup: Boolean;
var
  ErrCode: Integer;
begin
  Result := True;
  if not HasWebView2Runtime then
  begin
    if MsgBox('未检测到 Microsoft Edge WebView2 运行时。' + #13#10#13#10 +
              'Tsuru Launcher (Rust) 需要它来渲染界面（Windows 11 已自带）。是否现在打开微软官方下载页？' + #13#10#13#10 +
              '（选择「否」仍会继续安装，你可以稍后自行安装 WebView2）',
              mbConfirmation, MB_YESNO) = IDYES then
      ShellExec('open', WebView2DownloadUrl, '', '', SW_SHOWNORMAL, ewNoWait, ErrCode);
  end;
end;
