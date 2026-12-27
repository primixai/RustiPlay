use serde::Serialize;
use std::io;
use winreg::enums::*;
use winreg::RegKey;

pub struct Group {
    pub label: &'static str,
    pub blurb: &'static str,
    pub exts: &'static [&'static str],
}

/// File types RustiPlay can open and can register as a handler for.
pub const GROUPS: &[Group] = &[
    Group {
        label: "PDF documents",
        blurb: "PDF",
        exts: &["pdf"],
    },
    Group {
        label: "Documents and text",
        blurb: "Word, ODT, RTF and plain text",
        exts: &["docx", "docm", "rtf", "odt", "txt", "md", "log"],
    },
    Group {
        label: "Spreadsheets",
        blurb: "Excel, ODS and CSV",
        exts: &["xlsx", "xlsm", "xls", "xlsb", "ods", "csv", "tsv"],
    },
    Group {
        label: "Photos",
        blurb: "PNG, JPG, GIF, WebP and more",
        exts: &[
            "png", "jpg", "jpeg", "jfif", "gif", "webp", "bmp", "svg", "ico", "avif", "apng",
        ],
    },
    Group {
        label: "Video",
        blurb: "MP4, WebM, MOV, MKV and more",
        exts: &[
            "mp4", "m4v", "webm", "ogv", "mov", "mkv", "avi", "wmv", "flv", "m2ts", "mts", "mpg",
            "mpeg", "3gp", "divx", "vob", "rm", "rmvb", "asf",
        ],
    },
    Group {
        label: "Audio",
        blurb: "MP3, WAV, FLAC, OGG and more",
        exts: &[
            "mp3", "wav", "flac", "ogg", "oga", "opus", "m4a", "aac", "weba", "wma", "aiff", "aif",
            "mid", "midi",
        ],
    },
];

#[derive(Serialize)]
pub struct GroupStatus {
    pub label: String,
    pub blurb: String,
    pub exts: Vec<String>,
    pub is_default: bool,
    pub ours: usize,
    pub total: usize,
}

#[derive(Serialize)]
pub struct AssocStatus {
    pub desktop: bool,
    pub registered: bool,
    /// True when the file types are registered and pointed at RustiPlay, so
    /// Windows only needs the user to confirm the default app.
    pub prepared: bool,
    pub is_default: bool,
    pub ours: usize,
    pub total: usize,
    pub groups: Vec<GroupStatus>,
}

const FILE_EXTS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts";
const CAPS: &str = r"Software\RustiPlay\Capabilities";

fn hkcu() -> RegKey {
    RegKey::predef(HKEY_CURRENT_USER)
}

fn exe_path() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "RustiPlay.exe".to_string())
}

fn prog_id(ext: &str) -> String {
    format!("RustiPlay.{}", ext)
}

fn write_prog_id(hkcu: &RegKey, exe: &str, ext: &str) -> io::Result<()> {
    let id = prog_id(ext);
    let kind = format!("RustiPlay {} file", ext.to_uppercase());
    let (key, _) = hkcu.create_subkey(format!(r"Software\Classes\{}", id))?;
    key.set_value("", &kind)?;
    key.set_value("FriendlyTypeName", &kind)?;
    let (icon, _) = hkcu.create_subkey(format!(r"Software\Classes\{}\DefaultIcon", id))?;
    icon.set_value("", &format!("\"{}\",0", exe))?;
    let (cmd, _) = hkcu.create_subkey(format!(r"Software\Classes\{}\shell\open\command", id))?;
    cmd.set_value("", &format!("\"{}\" \"%1\"", exe))?;
    // List RustiPlay in the "Open with" menu for this file type.
    let (ow, _) = hkcu.create_subkey(format!(r"Software\Classes\.{}\OpenWithProgids", ext))?;
    ow.set_value(&id, &"")?;
    Ok(())
}

fn write_capabilities(hkcu: &RegKey, exe: &str) -> io::Result<()> {
    let (cap, _) = hkcu.create_subkey(CAPS)?;
    cap.set_value("ApplicationName", &"RustiPlay")?;
    cap.set_value(
        "ApplicationDescription",
        &"Open PDF, Word, Excel, photos, video and audio in one fast app.",
    )?;
    cap.set_value("ApplicationIcon", &format!("\"{}\",0", exe))?;
    let (fa, _) = hkcu.create_subkey(format!(r"{}\FileAssociations", CAPS))?;
    for g in GROUPS {
        for ext in g.exts {
            fa.set_value(format!(".{}", ext), &prog_id(ext))?;
        }
    }
    // Makes RustiPlay show up in Windows Settings > Default apps.
    let (reg, _) = hkcu.create_subkey(r"Software\RegisteredApplications")?;
    reg.set_value("RustiPlay", &r"Software\RustiPlay\Capabilities")?;
    Ok(())
}

/// Registers RustiPlay as an app that can open the supported file types.
/// This does not change the current defaults. It only makes RustiPlay
/// available under "Open with" and in Windows default apps.
pub fn register() {
    let hkcu = hkcu();
    let exe = exe_path();
    for g in GROUPS {
        for ext in g.exts {
            let _ = write_prog_id(&hkcu, &exe, ext);
        }
    }
    let _ = write_capabilities(&hkcu, &exe);
    if let Ok((k, _)) = hkcu.create_subkey(r"Software\RustiPlay") {
        let _ = k.set_value("ExePath", &exe);
    }
}

/// Registers RustiPlay only when the exe path changed or nothing is registered yet.
/// This keeps the start of the app fast.
pub fn register_if_needed() {
    let hkcu = hkcu();
    let exe = exe_path();
    let stored = hkcu
        .open_subkey(r"Software\RustiPlay")
        .ok()
        .and_then(|k| k.get_value::<String, _>("ExePath").ok());
    let has_prog = hkcu.open_subkey(r"Software\Classes\RustiPlay.pdf").is_ok();
    if has_prog && stored.as_deref() == Some(exe.as_str()) {
        return;
    }
    register();
}

/// The app the user (or Windows) has chosen for this file type.
fn user_choice(hkcu: &RegKey, ext: &str) -> Option<String> {
    for choice in ["UserChoice", "UserChoiceLatest"] {
        let path = format!(r"{}\.{}\{}", FILE_EXTS, ext, choice);
        if let Ok(k) = hkcu.open_subkey(&path) {
            if let Ok(p) = k.get_value::<String, _>("ProgId") {
                if !p.is_empty() {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn class_default(hkcu: &RegKey, ext: &str) -> Option<String> {
    if let Ok(k) = hkcu.open_subkey(format!(r"Software\Classes\.{}", ext)) {
        if let Ok(p) = k.get_value::<String, _>("") {
            if !p.is_empty() {
                return Some(p);
            }
        }
    }
    None
}

fn is_ours(prog: &Option<String>) -> bool {
    match prog {
        Some(p) => p.to_ascii_lowercase().starts_with("rustiplay."),
        None => false,
    }
}

pub fn status() -> AssocStatus {
    let hkcu = hkcu();
    let mut groups = Vec::new();
    let mut ours_total = 0usize;
    let mut all_total = 0usize;
    let mut prepared = true;
    for g in GROUPS {
        let mut ours = 0usize;
        let mut exts = Vec::new();
        for ext in g.exts {
            exts.push((*ext).to_string());
            if is_ours(&user_choice(&hkcu, ext)) {
                ours += 1;
            }
            if class_default(&hkcu, ext).as_deref() != Some(prog_id(ext).as_str()) {
                prepared = false;
            }
        }
        all_total += g.exts.len();
        ours_total += ours;
        groups.push(GroupStatus {
            label: g.label.to_string(),
            blurb: g.blurb.to_string(),
            exts,
            is_default: ours == g.exts.len(),
            ours,
            total: g.exts.len(),
        });
    }
    let registered = hkcu
        .open_subkey(r"Software\RegisteredApplications")
        .ok()
        .and_then(|k| k.get_value::<String, _>("RustiPlay").ok())
        .is_some();
    AssocStatus {
        desktop: true,
        registered,
        prepared: registered && prepared && all_total > 0,
        is_default: ours_total == all_total && all_total > 0,
        ours: ours_total,
        total: all_total,
        groups,
    }
}

fn notify_shell() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
}

/// Removes the deny rules that Windows puts on some app-choice keys (for example
/// the PDF handler). Without this, the per-user choice for those types cannot be changed.
#[cfg(windows)]
fn drop_deny_aces(hkcu: &RegKey, path: &str) -> bool {
    unsafe {
        use windows_sys::Win32::Foundation::{LocalFree, ERROR_SUCCESS};
        use windows_sys::Win32::Security::Authorization::{
            GetSecurityInfo, SetSecurityInfo, SE_REGISTRY_KEY,
        };
        use windows_sys::Win32::Security::{
            AddAce, GetAce, GetAclInformation, InitializeAcl, ACL, ACL_REVISION,
            ACL_SIZE_INFORMATION, AclSizeInformation, ACE_HEADER, DACL_SECURITY_INFORMATION,
        };

        const READ_CONTROL: u32 = 0x0002_0000;
        const WRITE_DAC: u32 = 0x0004_0000;
        const ACCESS_DENIED_ACE_TYPE: u8 = 1;

        let key = match hkcu.open_subkey_with_flags(path, READ_CONTROL | WRITE_DAC) {
            Ok(k) => k,
            Err(_) => return false,
        };
        let handle = key.raw_handle();
        let mut dacl: *mut ACL = std::ptr::null_mut();
        let mut sd: *mut core::ffi::c_void = std::ptr::null_mut();
        let err = GetSecurityInfo(
            handle,
            SE_REGISTRY_KEY,
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut dacl,
            std::ptr::null_mut(),
            &mut sd,
        );
        if err != ERROR_SUCCESS || dacl.is_null() {
            if !sd.is_null() {
                LocalFree(sd as _);
            }
            return false;
        }
        let mut info: ACL_SIZE_INFORMATION = std::mem::zeroed();
        let got = GetAclInformation(
            dacl,
            &mut info as *mut _ as *mut core::ffi::c_void,
            std::mem::size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        ) != 0;
        let mut ok = got;
        let buf_size = info.AclBytesInUse.max(64) + 64;
        let mut buf = vec![0u8; buf_size as usize];
        let new_acl = buf.as_mut_ptr() as *mut ACL;
        if ok {
            ok = InitializeAcl(new_acl, buf_size, ACL_REVISION) != 0;
        }
        if ok {
            for i in 0..info.AceCount {
                let mut ace: *mut core::ffi::c_void = std::ptr::null_mut();
                if GetAce(dacl, i, &mut ace) == 0 || ace.is_null() {
                    ok = false;
                    break;
                }
                let hdr = ace as *const ACE_HEADER;
                let size = (*hdr).AceSize as u32;
                // Keep every rule except the deny rules.
                if (*hdr).AceType != ACCESS_DENIED_ACE_TYPE {
                    if AddAce(new_acl, ACL_REVISION, u32::MAX, ace, size) == 0 {
                        ok = false;
                        break;
                    }
                }
            }
        }
        if ok {
            let err2 = SetSecurityInfo(
                handle,
                SE_REGISTRY_KEY,
                DACL_SECURITY_INFORMATION,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                new_acl,
                std::ptr::null(),
            );
            ok = err2 == ERROR_SUCCESS;
        }
        LocalFree(sd as _);
        ok
    }
}

#[cfg(not(windows))]
fn drop_deny_aces(_hkcu: &RegKey, _path: &str) -> bool {
    false
}

/// Removes a per-user app choice key (and its values) for one file extension.
fn remove_choice_key(hkcu: &RegKey, path: &str) {
    if hkcu.open_subkey(path).is_err() {
        return;
    }
    // Normal case: the key is not protected, so we can remove it.
    let _ = hkcu.delete_subkey_all(path);
    let _ = hkcu.delete_subkey(path);
    if hkcu.open_subkey(path).is_err() {
        return;
    }
    // Protected case (for example the PDF handler): drop the deny rules first.
    if drop_deny_aces(hkcu, path) {
        let _ = hkcu.delete_subkey_all(path);
        let _ = hkcu.delete_subkey(path);
    }
}

/// Script that writes the Windows file association choice (UserChoice and
/// UserChoiceLatest with the right hashes) for this user.
const SFTA_SCRIPT: &str = include_str!("sfta.ps1");

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Writes the default app choice for all supported extensions with the helper script.
fn write_user_choices() -> bool {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("RustiPlay")
        .join("bin");
    if std::fs::create_dir_all(&base).is_err() {
        return false;
    }
    let script = base.join("SFTA.ps1");
    if std::fs::write(&script, SFTA_SCRIPT).is_err() {
        return false;
    }
    let exts: Vec<String> = GROUPS
        .iter()
        .flat_map(|g| g.exts.iter())
        .map(|e| format!("'.{}'", e))
        .collect();
    let runner = base.join("set-defaults.ps1");
    // Writes the choice for each extension directly instead of calling Set-FTA.
    // Set-FTA adds notification entries for every other app of the type, which takes
    // about 2.5 s per type (too slow for 59 types). The choice itself needs only the
    // UserChoiceLatest and UserChoice keys and one toast key for RustiPlay.
    let body = format!(
        "$ErrorActionPreference = 'SilentlyContinue'\n\
. '{s}'\n\
$status = Test-UclSelfCheck -Quiet\n\
if ($status -eq 'mismatch') {{ Write-Output 'mismatch'; exit 3 }}\n\
$exts = @({e})\n\
$allOk = $true\n\
foreach ($e in $exts) {{\n\
  $p = 'RustiPlay' + $e\n\
  $wrote = $false\n\
  try {{\n\
    $plan = Get-UclWritePlan\n\
    if ($plan.Action -eq 'refuse') {{ throw 'refuse' }}\n\
    $ucpd = (Get-UcpdState).Active\n\
    $hash = $null\n\
    if ($plan.Action -eq 'write') {{ $hash = Write-UserChoiceLatest -Root 'Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts' -Extension $e -ProgId $p -SkipSelfCheck -UcpdActive $ucpd }}\n\
    try {{ $null = Write-LegacyUserChoice -Root 'Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts' -Extension $e -ProgId $p; $wrote = $true }} catch {{ if ($hash) {{ $wrote = $true }} }}\n\
  }} catch {{ }}\n\
  if ($wrote) {{\n\
    try {{ [Microsoft.Win32.Registry]::SetValue('HKEY_CURRENT_USER\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\ApplicationAssociationToasts', $p + '_' + $e, 0x0) }} catch {{ }}\n\
  }} else {{ $allOk = $false }}\n\
}}\n\
Update-RegistryChanges\n\
Write-Output 'done'\n\
if (-not $allOk) {{ exit 2 }}\n",
        s = script.to_string_lossy().replace('\'', "''"),
        e = exts.join(",")
    );
    if std::fs::write(&runner, body).is_err() {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = std::process::Command::new("powershell.exe");
        cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(&runner)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
        return cmd.status().map(|s| s.success()).unwrap_or(false);
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Makes RustiPlay the default app for all supported file types (current user).
pub fn make_default() -> Result<AssocStatus, String> {
    let hkcu = hkcu();
    let exe = exe_path();

    for g in GROUPS {
        for ext in g.exts {
            write_prog_id(&hkcu, &exe, ext).map_err(|e| format!("Could not register RustiPlay: {}", e))?;
        }
    }
    write_capabilities(&hkcu, &exe).map_err(|e| format!("Could not register RustiPlay: {}", e))?;

    for g in GROUPS {
        for ext in g.exts {
            // Remove another app's choice so Windows asks the user and offers RustiPlay.
            // A choice that already points at RustiPlay is kept as it is.
            if !is_ours(&user_choice(&hkcu, ext)) {
                for choice in ["UserChoice", "UserChoiceLatest"] {
                    let path = format!(r"{}\.{}\{}", FILE_EXTS, ext, choice);
                    remove_choice_key(&hkcu, &path);
                }
            }
            // Point the file type at RustiPlay.
            let (key, _) = hkcu
                .create_subkey(format!(r"Software\Classes\.{}", ext))
                .map_err(|e| format!("Could not set default for .{}: {}", ext, e))?;
            key.set_value("", &prog_id(ext))
                .map_err(|e| format!("Could not set default for .{}: {}", ext, e))?;
        }
    }

    // Write the per-user choice (with hashes) so Explorer uses RustiPlay right away.
    let _ = write_user_choices();
    notify_shell();
    Ok(status())
}

/// Opens the Windows "Default apps" page for RustiPlay.
pub fn open_settings() -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;

        fn wide(s: &str) -> Vec<u16> {
            std::ffi::OsStr::new(s)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        }

        let verb = wide("open");
        let uri = wide("ms-settings:defaultapps?registeredAppUser=RustiPlay");
        let h = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                uri.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            )
        };
        if (h as isize) <= 32 {
            return Err("Could not open Windows default apps. Open Settings and go to Apps > Default apps.".into());
        }
    }
    Ok(())
}
