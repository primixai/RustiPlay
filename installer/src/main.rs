#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use std::fs::{self, File};
use std::io::{Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use tauri::Emitter;
use tauri_plugin_dialog::DialogExt;
use winreg::enums::*;
use winreg::RegKey;
use zip::ZipArchive;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Last 24 bytes of the setup exe: zip length (u64, little endian) + 16-byte marker.
const MAGIC: &[u8; 16] = b"RSPAYLOAD0000001";
const FOOTER_LEN: u64 = 24;
const APP_EXE: &str = "RustiPlay.exe";
const UNINST_EXE: &str = "uninstall.exe";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Files that go into the per-user tools folder (%LOCALAPPDATA%\RustiPlay\bin).
const TOOLS: &[&str] = &["yt-dlp.exe", "ffmpeg.exe", "qjs.exe"];

fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

fn app_data_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    Ok(base.join("RustiPlay"))
}

fn default_install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Programs").join("RustiPlay")
}

fn log_path() -> Option<PathBuf> {
    app_data_dir().ok().map(|d| d.join("setup.log"))
}

/// Writes one line to %LOCALAPPDATA%\RustiPlay\setup.log so errors can be traced.
fn log(msg: &str) {
    if let Ok(dir) = app_data_dir() {
        let _ = fs::create_dir_all(&dir);
    }
    if let Some(p) = log_path() {
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&p) {
            let _ = writeln!(f, "{}", msg);
        }
    }
}

/* ------------------------------------------------------------------ */
/* Embedded payload                                                    */
/* ------------------------------------------------------------------ */

fn incomplete_msg() -> String {
    "The setup file is not complete. The app files are missing from it. Copy the setup file again from where you got it, then run it again.".into()
}

/// Reads the zip payload appended to this setup exe.
fn payload_bytes() -> Result<Vec<u8>, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Could not find the setup file: {}", e))?;
    let mut f = File::open(&exe).map_err(|e| format!("Could not open the setup file: {}", e))?;
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    if len < FOOTER_LEN {
        return Err(incomplete_msg());
    }
    f.seek(SeekFrom::Start(len - FOOTER_LEN))
        .map_err(|e| e.to_string())?;
    let mut footer = [0u8; 24];
    f.read_exact(&mut footer).map_err(|e| e.to_string())?;
    // Footer layout: [zip length: 8 bytes][marker: 16 bytes].
    if &footer[8..24] != MAGIC {
        return Err(incomplete_msg());
    }
    let size = u64::from_le_bytes(footer[0..8].try_into().unwrap());
    if size == 0 || size + FOOTER_LEN > len {
        return Err(incomplete_msg());
    }
    f.seek(SeekFrom::Start(len - FOOTER_LEN - size))
        .map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; size as usize];
    f.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

fn open_payload() -> Result<ZipArchive<Cursor<Vec<u8>>>, String> {
    let bytes = payload_bytes()?;
    ZipArchive::new(Cursor::new(bytes)).map_err(|_| incomplete_msg())
}

fn report(app: Option<&tauri::AppHandle>, percent: f64, text: &str) {
    if let Some(app) = app {
        #[derive(Clone, Serialize)]
        struct Progress {
            percent: f64,
            text: String,
        }
        let _ = app.emit(
            "setup_progress",
            Progress {
                percent,
                text: text.to_string(),
            },
        );
    }
}

fn extract_payload(
    app: Option<&tauri::AppHandle>,
    zip: &mut ZipArchive<Cursor<Vec<u8>>>,
    install_dir: &Path,
    data_bin: &Path,
) -> Result<(), String> {
    let mut total: u64 = 0;
    for i in 0..zip.len() {
        if let Ok(e) = zip.by_index(i) {
            total += e.size();
        }
    }
    let total = total.max(1);
    let mut done: u64 = 0;
    let mut last_pct: i32 = -1;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        let (dest, label) = if name == APP_EXE {
            (install_dir.join(APP_EXE), "Copying RustiPlay…")
        } else if TOOLS.iter().any(|t| *t == name) {
            (data_bin.join(&name), "Installing YouTube tools…")
        } else {
            continue;
        };
        let mut out = File::create(&dest)
            .map_err(|e| format!("Could not write {}: {}", dest.display(), e))?;
        let mut buf = vec![0u8; 512 * 1024];
        loop {
            let n = entry.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])
                .map_err(|e| format!("Could not write {}: {}", dest.display(), e))?;
            done += n as u64;
            let pct = (4.0 + done as f64 / total as f64 * 86.0) as i32;
            if last_pct < 0 || (pct != last_pct && pct / 3 != last_pct / 3) {
                last_pct = pct;
                report(app, pct as f64, label);
            }
        }
        out.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/* ------------------------------------------------------------------ */
/* Windows helpers                                                     */
/* ------------------------------------------------------------------ */

#[cfg(windows)]
fn known_folder(id: &windows::core::GUID) -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KNOWN_FOLDER_FLAG};
    unsafe {
        let pw = SHGetKnownFolderPath(id, KNOWN_FOLDER_FLAG(0), None).ok()?;
        let s = pw.to_string().ok()?;
        CoTaskMemFree(Some(pw.0 as *const core::ffi::c_void));
        Some(PathBuf::from(s))
    }
}

/// Returns the Desktop and Start Menu shortcut paths for RustiPlay.
#[cfg(windows)]
fn shortcut_paths() -> (Option<PathBuf>, Option<PathBuf>) {
    use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_Programs};
    (
        known_folder(&FOLDERID_Desktop).map(|d| d.join("RustiPlay.lnk")),
        known_folder(&FOLDERID_Programs).map(|d| d.join("RustiPlay.lnk")),
    )
}

#[cfg(not(windows))]
fn shortcut_paths() -> (Option<PathBuf>, Option<PathBuf>) {
    (None, None)
}

/// Creates a .lnk file with the Windows shell link API (no extra tools needed).
#[cfg(windows)]
fn create_shortcut(lnk: &Path, target: &Path, workdir: &Path, desc: &str) -> Result<(), String> {
    use windows::core::{HSTRING, Interface};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

    let t = HSTRING::from(target.to_string_lossy().as_ref());
    let w = HSTRING::from(workdir.to_string_lossy().as_ref());
    // SetIconLocation takes the file path and the index separately. Do not
    // add ",0" here, or Windows looks for a file called "<path>,0" and the
    // shortcut shows no logo.
    let icon = HSTRING::from(target.to_string_lossy().as_ref());
    let d = HSTRING::from(desc);
    let l = HSTRING::from(lnk.to_string_lossy().as_ref());
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(
            &ShellLink,
            None::<&windows::core::IUnknown>,
            CLSCTX_INPROC_SERVER,
        )
        .map_err(|e| e.message().to_string())?;
        link.SetPath(&t).map_err(|e| e.message().to_string())?;
        link.SetWorkingDirectory(&w)
            .map_err(|e| e.message().to_string())?;
        link.SetIconLocation(&icon, 0)
            .map_err(|e| e.message().to_string())?;
        link.SetDescription(&d)
            .map_err(|e| e.message().to_string())?;
        let pf: IPersistFile = link.cast().map_err(|e| e.message().to_string())?;
        pf.Save(&l, true).map_err(|e| e.message().to_string())?;
    }
    Ok(())
}

fn make_shortcuts(
    exe: &Path,
    dir: &Path,
    desktop: bool,
    startmenu: bool,
) -> Result<(), String> {
    let (desk, menu) = shortcut_paths();
    if desktop {
        let lnk = desk.ok_or_else(|| "The Desktop folder was not found.".to_string())?;
        create_shortcut(&lnk, exe, dir, "RustiPlay")?;
    }
    if startmenu {
        let lnk = menu.ok_or_else(|| "The Start Menu folder was not found.".to_string())?;
        create_shortcut(&lnk, exe, dir, "RustiPlay")?;
    }
    Ok(())
}

fn remove_shortcuts() {
    let (desk, menu) = shortcut_paths();
    for p in [desk, menu].into_iter().flatten() {
        let _ = fs::remove_file(&p);
    }
}

fn stop_app() {
    let mut cmd = Command::new("taskkill");
    cmd.args(["/F", "/IM", APP_EXE]);
    no_window(&mut cmd);
    let _ = cmd.output();
    std::thread::sleep(std::time::Duration::from_millis(350));
}

fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(rd) = fs::read_dir(path) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                total += dir_size(&p);
            } else if let Ok(m) = e.metadata() {
                total += m.len();
            }
        }
    }
    total
}

fn write_uninstall_reg(install_dir: &Path, exe: &Path) -> std::io::Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\RustiPlay";
    let (key, _) = hkcu.create_subkey(path)?;
    let dir_s = install_dir.to_string_lossy().to_string();
    let exe_s = exe.to_string_lossy().to_string();
    let uninst_s = install_dir.join(UNINST_EXE).to_string_lossy().to_string();
    key.set_value("DisplayName", &"RustiPlay")?;
    key.set_value("DisplayVersion", &APP_VERSION)?;
    key.set_value("Publisher", &"RustiPlay")?;
    key.set_value("InstallLocation", &dir_s)?;
    key.set_value("DisplayIcon", &format!("\"{}\",0", exe_s))?;
    key.set_value("UninstallString", &format!("\"{}\" --uninstall", uninst_s))?;
    key.set_value("NoModify", &1u32)?;
    key.set_value("NoRepair", &1u32)?;
    let kb = (dir_size(install_dir) / 1024) as u32;
    key.set_value("EstimatedSize", &kb)?;
    Ok(())
}

const FILE_EXTS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts";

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

fn is_ours(prog: &str) -> bool {
    prog.to_ascii_lowercase().starts_with("rustiplay.")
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
/// the PDF handler) so the choice can be removed during uninstall.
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

fn remove_choice_key(hkcu: &RegKey, path: &str) {
    if hkcu.open_subkey(path).is_err() {
        return;
    }
    let _ = hkcu.delete_subkey_all(path);
    let _ = hkcu.delete_subkey(path);
    if hkcu.open_subkey(path).is_err() {
        return;
    }
    if drop_deny_aces(hkcu, path) {
        let _ = hkcu.delete_subkey_all(path);
        let _ = hkcu.delete_subkey(path);
    }
}

/// Removes what RustiPlay created: prog ids, file choices that point at RustiPlay,
/// the app registration and the uninstall entry.
fn remove_reg() {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut ids: Vec<String> = Vec::new();
    if let Ok(k) = hkcu.open_subkey(r"Software\Classes") {
        for name in k.enum_keys().flatten() {
            if name.to_ascii_lowercase().starts_with("rustiplay.") {
                ids.push(name);
            }
        }
    }
    for id in &ids {
        let ext = id.get("RustiPlay.".len()..).unwrap_or("").to_string();
        if !ext.is_empty() {
            if let Some(cur) = user_choice(&hkcu, &ext) {
                if is_ours(&cur) {
                    for choice in ["UserChoice", "UserChoiceLatest"] {
                        let path = format!(r"{}\.{}\{}", FILE_EXTS, ext, choice);
                        remove_choice_key(&hkcu, &path);
                    }
                }
            }
            if let Ok(ow) = hkcu.open_subkey_with_flags(
                format!(r"Software\Classes\.{}\OpenWithProgids", ext),
                KEY_WRITE,
            ) {
                let _ = ow.delete_value(id);
            }
        }
        let _ = hkcu.delete_subkey_all(format!(r"Software\Classes\{}", id));
    }
    if let Ok(reg) =
        hkcu.open_subkey_with_flags(r"Software\RegisteredApplications", KEY_WRITE)
    {
        let _ = reg.delete_value("RustiPlay");
    }
    let _ = hkcu.delete_subkey_all(r"Software\RustiPlay");
    let _ = hkcu.delete_subkey_all(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\RustiPlay");
    notify_shell();
}

/* ------------------------------------------------------------------ */
/* Commands                                                            */
/* ------------------------------------------------------------------ */

#[derive(Serialize)]
struct SetupInfo {
    version: String,
    mode: String,
    default_dir: String,
    install_dir: String,
    size_mb: String,
    has_tools: bool,
    payload_ok: bool,
    payload_error: String,
    log_file: String,
}

fn is_uninstall_mode() -> bool {
    if std::env::args().any(|a| a == "--uninstall") {
        return true;
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
        .map(|s| s == "uninstall")
        .unwrap_or(false)
}

#[tauri::command]
fn quick_info() -> SetupInfo {
    let def = default_install_dir();
    let uninstall = is_uninstall_mode();
    let exe = std::env::current_exe().ok();
    let install_dir = if uninstall {
        exe.as_deref()
            .and_then(Path::parent)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| def.to_string_lossy().to_string())
    } else {
        def.to_string_lossy().to_string()
    };
    let mut size: u64 = 0;
    let mut has_tools = false;
    let mut payload_ok = false;
    let mut payload_error = String::new();
    match open_payload() {
        Ok(mut zip) => {
            payload_ok = true;
            let mut names: Vec<String> = Vec::new();
            for i in 0..zip.len() {
                if let Ok(e) = zip.by_index(i) {
                    size += e.size();
                    names.push(e.name().to_string());
                }
            }
            has_tools = TOOLS.iter().all(|t| names.iter().any(|n| n == t));
        }
        Err(e) => payload_error = e,
    }
    SetupInfo {
        version: APP_VERSION.to_string(),
        mode: if uninstall { "uninstall".into() } else { "install".into() },
        default_dir: def.to_string_lossy().to_string(),
        install_dir,
        size_mb: format!("{:.0}", size as f64 / 1024.0 / 1024.0),
        has_tools,
        payload_ok,
        payload_error,
        log_file: log_path().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
    }
}

#[tauri::command]
async fn pick_folder(app: tauri::AppHandle, current: Option<String>) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut dlg = app.dialog().file().set_title("Choose the install folder");
    if let Some(c) = current {
        if !c.is_empty() && Path::new(&c).is_dir() {
            dlg = dlg.set_directory(c);
        }
    }
    dlg.pick_folder(move |p| {
        let _ = tx.send(p.map(|f| f.to_string()));
    });
    rx.recv().ok().flatten()
}

fn install_inner(
    app: Option<&tauri::AppHandle>,
    install_dir: &PathBuf,
    desktop: bool,
    startmenu: bool,
) -> Result<String, String> {
    report(app, 2.0, "Preparing…");
    log(&format!("install: start, dir={}", install_dir.display()));
    stop_app();
    let mut zip = open_payload()?;
    let data_bin = app_data_dir()?.join("bin");
    fs::create_dir_all(install_dir)
        .map_err(|e| format!("Could not create the install folder: {}", e))?;
    fs::create_dir_all(&data_bin)
        .map_err(|e| format!("Could not create the tools folder: {}", e))?;

    extract_payload(app, &mut zip, install_dir, &data_bin)?;

    let exe = install_dir.join(APP_EXE);
    if !exe.is_file() {
        return Err("RustiPlay.exe was not found after copying. Run the setup again.".into());
    }

    if desktop || startmenu {
        report(app, 92.0, "Creating shortcuts…");
        make_shortcuts(&exe, install_dir, desktop, startmenu)
            .map_err(|e| format!("RustiPlay was copied, but a shortcut could not be made: {}", e))?;
    }

    report(app, 96.0, "Finishing…");
    // Copy this setup file into the install folder to act as the uninstaller.
    let cur = std::env::current_exe().map_err(|e| e.to_string())?;
    let uninst = install_dir.join(UNINST_EXE);
    let same = match (fs::canonicalize(&cur), fs::canonicalize(&uninst)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    };
    if !same {
        if uninst.exists() {
            let _ = fs::remove_file(&uninst);
        }
        fs::copy(&cur, &uninst)
            .map_err(|e| format!("Could not save the uninstaller: {}", e))?;
    }

    write_uninstall_reg(install_dir, &exe)
        .map_err(|e| format!("Could not save the uninstall info: {}", e))?;

    // Refresh icons and file types in Explorer at once.
    notify_shell();

    report(app, 100.0, "Installed");
    log("install: ok");
    Ok(exe.to_string_lossy().to_string())
}

fn install_blocking(
    app: Option<&tauri::AppHandle>,
    dir: &str,
    desktop: bool,
    startmenu: bool,
) -> Result<String, String> {
    let dir = dir.trim().trim_matches('"');
    if dir.is_empty() {
        return Err("Choose a folder for RustiPlay.".into());
    }
    let install_dir = PathBuf::from(dir);
    if !install_dir.is_absolute() {
        return Err("Choose a full folder path, like C:\\Users\\You\\AppData\\Local\\Programs\\RustiPlay.".into());
    }
    let res = install_inner(app, &install_dir, desktop, startmenu);
    if let Err(e) = &res {
        log(&format!("install: failed: {}", e));
    }
    res
}

#[tauri::command]
async fn install(
    app: tauri::AppHandle,
    dir: String,
    desktop: bool,
    startmenu: bool,
) -> Result<String, String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || install_blocking(Some(&handle), &dir, desktop, startmenu))
        .await
        .map_err(|e| e.to_string())?
}

fn uninstall_inner(app: Option<&tauri::AppHandle>) -> Result<(), String> {
    report(app, 5.0, "Closing RustiPlay…");
    log("uninstall: start");
    stop_app();
    let cur = std::env::current_exe().map_err(|e| e.to_string())?;
    let install_dir = cur
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "Could not find the install folder.".to_string())?;

    report(app, 25.0, "Removing shortcuts…");
    remove_shortcuts();

    report(app, 45.0, "Removing file associations…");
    remove_reg();

    report(app, 65.0, "Removing files…");
    let cur_canon = fs::canonicalize(&cur).ok();
    if let Ok(rd) = fs::read_dir(&install_dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                let _ = fs::remove_dir_all(&p);
            } else if fs::canonicalize(&p).ok() != cur_canon {
                let _ = fs::remove_file(&p);
            }
        }
    }
    if let Ok(data) = app_data_dir() {
        let _ = fs::remove_dir_all(&data);
    }

    report(app, 85.0, "Finishing…");
    // Delete the uninstaller and the install folder after this program exits.
    // Retry while the file is still locked by the running window.
    let cmdline = format!(
        "for /L %i in (1,1,40) do @(if exist \"{exe}\" (ping -n 2 127.0.0.1 >nul & del /f /q \"{exe}\" 2>nul) else (rmdir \"{dir}\" 2>nul & exit))",
        exe = cur.to_string_lossy(),
        dir = install_dir.to_string_lossy()
    );
    let mut cmd = Command::new("cmd.exe");
    // raw_arg keeps the quotes as written; cmd.exe does not read \" escapes.
    #[cfg(windows)]
    cmd.raw_arg(format!("/C {}", cmdline));
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    no_window(&mut cmd);
    let _ = cmd.spawn();

    report(app, 100.0, "Removed");
    Ok(())
}

#[tauri::command]
async fn uninstall(app: tauri::AppHandle) -> Result<(), String> {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || uninstall_inner(Some(&handle)))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn launch_app(exe: String) -> Result<(), String> {
    let p = PathBuf::from(&exe);
    if !p.is_file() {
        return Err("RustiPlay.exe was not found. Run the installer again.".into());
    }
    let dir = p.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut cmd = Command::new(&p);
    cmd.current_dir(&dir);
    cmd.spawn()
        .map_err(|e| format!("Could not start RustiPlay: {}", e))?;
    Ok(())
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

/* ------------------------------------------------------------------ */
/* Build checks: --verify, --extract and --install-test                */
/* ------------------------------------------------------------------ */

fn cli_run(args: &[String]) -> Option<i32> {
    let write = |out: &str, text: &str| {
        let _ = fs::write(out, text);
    };
    if let Some(pos) = args.iter().position(|a| a == "--verify") {
        let out = args.get(pos + 1).cloned().unwrap_or_default();
        match open_payload() {
            Ok(mut zip) => {
                let mut lines = Vec::new();
                for i in 0..zip.len() {
                    if let Ok(e) = zip.by_index(i) {
                        lines.push(format!("{}={}", e.name(), e.size()));
                    }
                }
                write(&out, &format!("OK\n{}", lines.join("\n")));
                return Some(0);
            }
            Err(e) => {
                write(&out, &format!("ERR {}", e));
                return Some(1);
            }
        }
    }
    if let Some(pos) = args.iter().position(|a| a == "--extract") {
        let dir = args.get(pos + 1).cloned().unwrap_or_default();
        let out = args.get(pos + 2).cloned().unwrap_or_default();
        let app_dir = PathBuf::from(&dir).join("app");
        let data_bin = PathBuf::from(&dir).join("data").join("bin");
        let res = fs::create_dir_all(&app_dir)
            .map_err(|e| e.to_string())
            .and_then(|_| fs::create_dir_all(&data_bin).map_err(|e| e.to_string()))
            .and_then(|_| {
                let mut zip = open_payload()?;
                extract_payload(None, &mut zip, &app_dir, &data_bin)
            })
            .map(|_| {
                let tools_ok = TOOLS.iter().all(|t| data_bin.join(t).is_file());
                format!(
                    "OK app={} size={} tools={}",
                    app_dir.join(APP_EXE).is_file(),
                    fs::metadata(app_dir.join(APP_EXE)).map(|m| m.len()).unwrap_or(0),
                    tools_ok
                )
            });
        match res {
            Ok(text) => {
                write(&out, &text);
                return Some(0);
            }
            Err(e) => {
                write(&out, &format!("ERR {}", e));
                return Some(1);
            }
        }
    }
    if let Some(pos) = args.iter().position(|a| a == "--install-test") {
        let dir = args.get(pos + 1).cloned().unwrap_or_default();
        let out = args.get(pos + 2).cloned().unwrap_or_default();
        match install_blocking(None, &dir, false, false) {
            Ok(p) => {
                write(&out, &format!("OK {}", p));
                return Some(0);
            }
            Err(e) => {
                write(&out, &format!("ERR {}", e));
                return Some(1);
            }
        }
    }
    None
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(code) = cli_run(&args) {
        std::process::exit(code);
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            quick_info,
            pick_folder,
            install,
            uninstall,
            launch_app,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running RustiPlay Setup");
}
