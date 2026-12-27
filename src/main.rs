#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assoc;
mod docs;
mod media;
mod sheets;
mod util;
mod yt;

use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

const IMAGE_EXTS: &[&str] = &[
    "png", "jpg", "jpeg", "jfif", "gif", "webp", "bmp", "svg", "ico", "avif", "apng",
];
const VIDEO_EXTS: &[&str] = &[
    "mp4", "m4v", "webm", "ogv", "mov", "mkv", "avi", "wmv", "flv", "m2ts", "mts", "mpg", "mpeg",
    "3gp", "divx", "vob", "rm", "rmvb", "asf",
];
const AUDIO_EXTS: &[&str] = &[
    "mp3", "wav", "flac", "ogg", "oga", "opus", "m4a", "aac", "weba", "wma", "aiff", "aif", "mid",
    "midi",
];
const DOC_EXTS: &[&str] = &["docx", "docm", "doc", "rtf", "odt", "txt", "md", "log"];
const SHEET_EXTS: &[&str] = &["xlsx", "xlsm", "xls", "xlsb", "ods", "csv", "tsv"];
const PDF_EXTS: &[&str] = &["pdf"];

#[tauri::command]
async fn app_ready(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

#[tauri::command]
async fn pick_file(app: tauri::AppHandle, kind: Option<String>) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let result: Option<String> = {
        let mut dlg = app.dialog().file().set_title("Open with RustiPlay");
        match kind.as_deref() {
            Some("pdf") => dlg = dlg.add_filter("PDF documents", PDF_EXTS),
            Some("image") => dlg = dlg.add_filter("Photos", IMAGE_EXTS),
            Some("video") => dlg = dlg.add_filter("Video", VIDEO_EXTS),
            Some("audio") => dlg = dlg.add_filter("Audio", AUDIO_EXTS),
            Some("doc") => dlg = dlg.add_filter("Documents", DOC_EXTS),
            Some("sheet") => dlg = dlg.add_filter("Spreadsheets", SHEET_EXTS),
            _ => {
                let all: Vec<&str> = PDF_EXTS
                    .iter()
                    .chain(IMAGE_EXTS)
                    .chain(VIDEO_EXTS)
                    .chain(AUDIO_EXTS)
                    .chain(DOC_EXTS)
                    .chain(SHEET_EXTS)
                    .copied()
                    .collect();
                dlg = dlg
                    .add_filter("All supported files", &all)
                    .add_filter("All files", &["*"]);
            }
        }
        dlg.pick_file(move |p| {
            let _ = tx.send(p.map(|f| f.to_string()));
        });
        rx.recv().ok().flatten()
    };
    result
}

#[tauri::command]
fn initial_file() -> Option<String> {
    std::env::args()
        .skip(1)
        .find(|a| !a.starts_with('-') && Path::new(a).is_file())
}

#[derive(Serialize)]
struct FileInfo {
    name: String,
    size: u64,
    ext: String,
    dir: String,
    modified: u64,
}

#[tauri::command]
async fn file_info(path: String) -> Result<FileInfo, String> {
    let p = Path::new(&path);
    let meta = std::fs::metadata(p).map_err(|_| "File not found.".to_string())?;
    if meta.is_dir() {
        return Err("Folders cannot be opened. Choose a file instead.".into());
    }
    let name = p
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.clone());
    let ext = p
        .extension()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let dir = p
        .parent()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(FileInfo {
        name,
        size: meta.len(),
        ext,
        dir,
        modified,
    })
}

#[tauri::command]
async fn read_text(path: String) -> Result<String, String> {
    util::read_text(&path)
}

#[derive(Serialize)]
struct DocOut {
    mode: String,
    html: String,
    text: String,
}

#[tauri::command]
async fn read_document(path: String) -> Result<DocOut, String> {
    let ext = Path::new(&path)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "docx" | "docm" | "dotx" => Ok(DocOut {
            mode: "html".into(),
            html: docs::docx_to_html(&path)?,
            text: String::new(),
        }),
        "odt" => Ok(DocOut {
            mode: "html".into(),
            html: docs::odt_to_html(&path)?,
            text: String::new(),
        }),
        "rtf" => {
            let raw = std::fs::read_to_string(&path).map_err(|e| format!("Cannot read file: {}", e))?;
            Ok(DocOut {
                mode: "text".into(),
                html: String::new(),
                text: docs::rtf_to_text(&raw),
            })
        }
        "doc" => Err(
            "Legacy Word .doc files are not supported. Open the file in Word, save it as .docx, and try again."
                .into(),
        ),
        _ => Err(format!("Unsupported document type: .{}", ext)),
    }
}

#[tauri::command]
async fn read_sheet(path: String) -> Result<sheets::BookOut, String> {
    sheets::read_book(&path)
}

#[tauri::command]
async fn convert_media(path: String) -> Result<String, String> {
    media::convert(&path)
}

#[tauri::command]
fn save_text(path: String, content: String) -> Result<(), String> {
    let p = Path::new(&path);
    if let Some(parent) = p.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            return Err("The folder for this file no longer exists.".into());
        }
    }
    std::fs::write(p, content.as_bytes()).map_err(|e| format!("Could not save the file: {}", e))
}

#[tauri::command]
async fn save_text_as(
    app: tauri::AppHandle,
    content: String,
    name: Option<String>,
) -> Result<Option<String>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut dlg = app
        .dialog()
        .file()
        .set_title("Save text file")
        .add_filter("Text documents", &["txt", "md", "log"])
        .add_filter("All files", &["*"]);
    if let Some(n) = name {
        dlg = dlg.set_file_name(n);
    }
    dlg.save_file(move |p| {
        let _ = tx.send(p.map(|f| f.to_string()));
    });
    let chosen = rx.recv().ok().flatten();
    match chosen {
        Some(path) => {
            std::fs::write(&path, content.as_bytes())
                .map_err(|e| format!("Could not save the file: {}", e))?;
            Ok(Some(path))
        }
        None => Ok(None),
    }
}

#[tauri::command]
fn yt_status() -> yt::YtStatus {
    yt::status()
}

#[tauri::command]
fn youtube_cancel() {
    yt::cancel();
}

#[tauri::command]
async fn youtube_download(
    app: tauri::AppHandle,
    url: String,
    mode: Option<String>,
) -> Result<String, String> {
    let mode = mode.unwrap_or_else(|| "video".to_string());
    tauri::async_runtime::spawn_blocking(move || yt::download(&app, &url, &mode))
        .await
        .map_err(|e| e.to_string())?
}

/// Returns the file before or after the current one of the same media kind
/// in the same folder, sorted by name.
fn adjacent_media(path: String, kind: String, forward: bool) -> Option<String> {
    let exts: &[&str] = match kind.as_str() {
        "image" => IMAGE_EXTS,
        "video" => VIDEO_EXTS,
        "audio" => AUDIO_EXTS,
        _ => return None,
    };
    let cur = Path::new(&path);
    let dir = cur.parent()?;
    let cur_name = cur.file_name()?.to_string_lossy().to_lowercase();
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            p.extension()
                .map(|e| {
                    let s = e.to_string_lossy().to_lowercase();
                    exts.iter().any(|x| *x == s)
                })
                .unwrap_or(false)
        })
        .collect();
    files.sort_by(|a, b| {
        let an = a.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        let bn = b.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        an.cmp(&bn)
    });
    let idx = files.iter().position(|p| {
        p.file_name().map(|n| n.to_string_lossy().to_lowercase() == cur_name).unwrap_or(false)
    })?;
    let target = if forward { idx.checked_add(1) } else { idx.checked_sub(1) }?;
    files.get(target).map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn next_media(path: String, kind: String) -> Option<String> {
    adjacent_media(path, kind, true)
}

#[tauri::command]
fn prev_media(path: String, kind: String) -> Option<String> {
    adjacent_media(path, kind, false)
}

#[tauri::command]
async fn show_in_folder(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg("/select,")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn open_default(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn assoc_status() -> assoc::AssocStatus {
    assoc::status()
}

#[tauri::command]
async fn make_default() -> Result<assoc::AssocStatus, String> {
    tauri::async_runtime::spawn_blocking(assoc::make_default)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_default_settings() -> Result<(), String> {
    assoc::open_settings()
}

/* ------------------------------------------------------------------ */
/* Saved settings (per user, kept across app restarts and updates)     */
/* ------------------------------------------------------------------ */

fn settings_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("RustiPlay").join("settings.json")
}

#[tauri::command]
fn get_settings() -> serde_json::Value {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .filter(|v| v.is_object())
        .unwrap_or_else(|| serde_json::json!({}))
}

#[tauri::command]
fn save_settings(settings: serde_json::Value) -> Result<(), String> {
    if !settings.is_object() {
        return Err("Settings must be an object.".into());
    }
    let path = settings_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Could not save your settings: {}", e))?;
    }
    let text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("Could not save your settings: {}", e))
}

fn reveal_fallback(window: &WebviewWindow) {
    let _ = window.show();
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            app_ready,
            pick_file,
            initial_file,
            file_info,
            read_text,
            read_document,
            read_sheet,
            convert_media,
            next_media,
            prev_media,
            show_in_folder,
            open_default,
            save_text,
            save_text_as,
            yt_status,
            youtube_download,
            youtube_cancel,
            assoc_status,
            make_default,
            open_default_settings,
            get_settings,
            save_settings
        ])
        .setup(|app| {
            // Fill the screen on startup at any resolution, like a maximized window.
            let handle = app.handle().clone();
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.maximize();
            }
            // Register file types and reveal the window without blocking the start.
            std::thread::spawn(move || {
                assoc::register_if_needed();
                std::thread::sleep(std::time::Duration::from_millis(1800));
                if let Some(w) = handle.get_webview_window("main") {
                    reveal_fallback(&w);
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running RustiPlay");
}
