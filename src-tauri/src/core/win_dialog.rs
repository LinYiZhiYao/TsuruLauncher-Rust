use std::path::PathBuf;
use std::process::Command;

#[cfg(windows)]
extern "system" {
    fn ShellExecuteW(
        hwnd: *mut core::ffi::c_void,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
}

/// Opens any URL, file, or folder via Win32 ShellExecuteW (no cmd.exe `&` truncation or console flash!).
pub fn shell_open(target: &str) {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return;
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let op: Vec<u16> = std::ffi::OsStr::new("open").encode_wide().chain(Some(0)).collect();
        let file: Vec<u16> = std::ffi::OsStr::new(trimmed).encode_wide().chain(Some(0)).collect();
        unsafe {
            ShellExecuteW(
                core::ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                core::ptr::null(),
                core::ptr::null(),
                1, // SW_SHOWNORMAL
            );
        }
    }
}

/// Opens a native Windows file picker dialog (UTF-8 stdout safe for Chinese paths).
pub fn pick_file(title: &str, filter: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let script = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.OpenFileDialog; \
         $d.Title = '{}'; $d.Filter = '{}'; \
         if ($d.ShowDialog() -eq 'OK') {{ Write-Output $d.FileName }}",
        title.replace('\'', "''"),
        filter.replace('\'', "''")
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-STA", "-Command", &script]);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let out = cmd.output().ok()?;
    let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if line.is_empty() { None } else { Some(PathBuf::from(line)) }
}

/// Opens a native Windows folder browser dialog (UTF-8 stdout safe for Chinese paths).
pub fn pick_folder(description: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let script = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.FolderBrowserDialog; \
         $d.Description = '{}'; \
         if ($d.ShowDialog() -eq 'OK') {{ Write-Output $d.SelectedPath }}",
        description.replace('\'', "''")
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-STA", "-Command", &script]);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let out = cmd.output().ok()?;
    let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if line.is_empty() { None } else { Some(PathBuf::from(line)) }
}

/// Reads the Windows system DWM accent colour from registry (`HKCU\Software\Microsoft\Windows\DWM\AccentColor`).
pub fn read_windows_accent_hex() -> Option<String> {
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let dwm = hkcu.open_subkey(r"Software\Microsoft\Windows\DWM").ok()?;
    let raw: u32 = dwm.get_value("AccentColor").ok()?;
    // Windows DWM AccentColor is stored as ABGR little-endian
    let r = (raw & 0xFF) as u8;
    let g = ((raw >> 8) & 0xFF) as u8;
    let b = ((raw >> 16) & 0xFF) as u8;
    Some(format!("#{:02X}{:02X}{:02X}", r, g, b))
}

/// Creates a Windows desktop `.lnk` shortcut launching this instance directly.
pub fn create_desktop_shortcut(instance_id: &str) -> Result<String, String> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let safe_name: String = instance_id
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    let script = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         $ws = New-Object -ComObject WScript.Shell; \
         $desk = [Environment]::GetFolderPath('Desktop'); \
         $lnk = $ws.CreateShortcut((Join-Path $desk 'Tsuru - {}.lnk')); \
         $lnk.TargetPath = '{}'; \
         $lnk.WorkingDirectory = '{}'; \
         $lnk.Arguments = '--launch \"{}\"'; \
         $lnk.Save(); Write-Output $lnk.FullName",
        safe_name.replace('\'', "''"),
        exe.to_string_lossy().replace('\'', "''"),
        exe.parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default().replace('\'', "''"),
        instance_id.replace('"', "").replace('\'', "''")
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", &script]);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Creates a generic Windows Desktop `.lnk` shortcut (used by AI Tool Manager).
pub fn create_custom_shortcut(name: &str, target: &str, args: &str) -> Result<String, String> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let safe_name: String = name
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c })
        .collect();
    let script = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         $ws = New-Object -ComObject WScript.Shell; \
         $desk = [Environment]::GetFolderPath('Desktop'); \
         $lnk = $ws.CreateShortcut((Join-Path $desk '{}.lnk')); \
         $lnk.TargetPath = '{}'; \
         $lnk.Arguments = '{}'; \
         $lnk.Save(); Write-Output $lnk.FullName",
        safe_name.replace('\'', "''"),
        target.replace('\'', "''"),
        args.replace('\'', "''")
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", &script]);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Opens a native Windows Save File dialog (used for Exporting `.mrpack`, Saving logs, Exporting accounts).
pub fn save_file(title: &str, filter: &str, default_name: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let script = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         Add-Type -AssemblyName System.Windows.Forms; \
         $d = New-Object System.Windows.Forms.SaveFileDialog; \
         $d.Title = '{}'; $d.Filter = '{}'; $d.FileName = '{}'; \
         if ($d.ShowDialog() -eq 'OK') {{ Write-Output $d.FileName }}",
        title.replace('\'', "''"),
        filter.replace('\'', "''"),
        default_name.replace('\'', "''")
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-STA", "-Command", &script]);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let out = cmd.output().ok()?;
    let line = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if line.is_empty() { None } else { Some(PathBuf::from(line)) }
}

/// Moves a file or directory to Windows Recycle Bin safely (1:1 with WPF `SkinService.DeleteToRecycleBin`).
pub fn delete_to_recycle_bin(path: &std::path::Path) -> Result<(), String> {
    #[cfg(windows)]
    use std::os::windows::process::CommandExt;

    let method = if path.is_dir() { "DeleteDirectory" } else { "DeleteFile" };
    let script = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         Add-Type -AssemblyName Microsoft.VisualBasic; \
         [Microsoft.VisualBasic.FileIO.FileSystem]::{}('{}', 'OnlyErrorDialogs', 'SendToRecycleBin')",
        method,
        path.to_string_lossy().replace('\'', "''")
    );
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", &script]);
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);
    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else if path.is_dir() {
        std::fs::remove_dir_all(path).map_err(|e| e.to_string())
    } else {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    }
}

/// Opens a file with the system's default associated application via Win32 ShellExecuteW.
pub fn open_with_default_app(path: &std::path::Path) {
    shell_open(&path.to_string_lossy());
}
