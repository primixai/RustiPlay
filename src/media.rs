use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

pub fn find_ffmpeg() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for cand in ["ffmpeg.exe", "bin/ffmpeg.exe", "ffmpeg/ffmpeg.exe"] {
                let p = dir.join(cand);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    let mut c = Command::new("ffmpeg");
    c.arg("-version");
    no_window(&mut c);
    if let Ok(out) = c.output() {
        if out.status.success() {
            return Some(PathBuf::from("ffmpeg"));
        }
    }
    None
}

fn cache_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    Ok(base.join("RustiPlay").join("cache"))
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Converts a media file WebView2 cannot decode natively into an MP4 in the cache folder.
pub fn convert(path: &str) -> Result<String, String> {
    let src = Path::new(path);
    let meta = std::fs::metadata(src).map_err(|_| "File not found.".to_string())?;
    if !meta.is_file() {
        return Err("File not found.".into());
    }
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let key = format!("{}|{}|{}", path.to_lowercase(), meta.len(), modified);
    let hash = fnv1a(key.as_bytes());

    let cache = cache_dir()?;
    std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    let out = cache.join(format!("{:016x}.mp4", hash));
    if out.is_file() && std::fs::metadata(&out).map(|m| m.len() > 0).unwrap_or(false) {
        return Ok(out.to_string_lossy().to_string());
    }

    let ffmpeg = find_ffmpeg().ok_or_else(|| {
        "This format needs conversion. To play it, install FFmpeg or put ffmpeg.exe next to RustiPlay.exe, then try again."
            .to_string()
    })?;

    let tmp = cache.join(format!("{:016x}.part.mp4", hash));
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-y", "-v", "error", "-i"])
        .arg(src)
        .args([
            "-map",
            "0:v:0?",
            "-map",
            "0:a:0?",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "23",
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            "160k",
            "-movflags",
            "+faststart",
        ])
        .arg(&tmp);
    no_window(&mut cmd);
    let output = cmd
        .output()
        .map_err(|e| format!("Could not start FFmpeg: {}", e))?;
    if !output.status.success() {
        let _ = std::fs::remove_file(&tmp);
        let err = String::from_utf8_lossy(&output.stderr);
        let msg = err.trim();
        let short: String = msg.chars().take(300).collect();
        return Err(format!("FFmpeg could not convert this file. {}", short));
    }
    if out.exists() {
        let _ = std::fs::remove_file(&out);
    }
    std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
    Ok(out.to_string_lossy().to_string())
}
