use serde::Serialize;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};
use tauri::Emitter;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static CANCEL: AtomicBool = AtomicBool::new(false);
static CHILD_PID: AtomicU32 = AtomicU32::new(0);

/// Stops the running YouTube download.
pub fn cancel() {
    CANCEL.store(true, Ordering::SeqCst);
    let pid = CHILD_PID.load(Ordering::SeqCst);
    if pid != 0 {
        kill_tree(pid);
    }
}

fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("taskkill");
        cmd.args(["/F", "/T", "/PID", &pid.to_string()]);
        no_window(&mut cmd);
        let _ = cmd.output();
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
    }
}

fn fmt_bytes(n: f64) -> String {
    if !n.is_finite() || n <= 0.0 {
        return String::new();
    }
    if n < 1024.0 {
        format!("{:.0} B", n)
    } else if n < 1024.0 * 1024.0 {
        format!("{:.0} KB", n / 1024.0)
    } else if n < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} MB", n / 1024.0 / 1024.0)
    } else {
        format!("{:.2} GB", n / 1024.0 / 1024.0 / 1024.0)
    }
}

fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

/// Returns the JS runtime args for yt-dlp. YouTube needs a JavaScript runtime
/// for player challenges. The setup puts QuickJS in the tools folder, so the
/// download works on a PC without Node.js.
fn node_runtime_args() -> Vec<String> {
    if let Ok(dir) = bin_dir() {
        for (name, exe) in [
            ("quickjs", "qjs.exe"),
            ("deno", "deno.exe"),
            ("node", "node.exe"),
        ] {
            let p = dir.join(exe);
            if p.is_file() {
                return vec![
                    "--js-runtimes".to_string(),
                    format!("{}:{}", name, p.display()),
                ];
            }
        }
    }
    let mut probe = Command::new("node");
    probe.arg("--version");
    no_window(&mut probe);
    if let Ok(out) = probe.output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let ver = text.trim().trim_start_matches('v');
            let major = ver.split('.').next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
            if major >= 22 {
                return vec!["--js-runtimes".to_string(), "node".to_string()];
            }
        }
    }
    Vec::new()
}

#[derive(Clone, Serialize)]
pub struct Progress {
    pub stage: String,
    pub percent: f64,
    pub text: String,
}

#[derive(Serialize)]
pub struct YtStatus {
    pub desktop: bool,
    pub ytdlp: bool,
    pub ffmpeg: bool,
}

const YTDLP_URL: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";
// A gzipped ffmpeg.exe (FFmpeg 6.1 essentials build, about 30 MB).
const FFMPEG_URL: &str = "https://github.com/eugeneware/ffmpeg-static/releases/latest/download/ffmpeg-win32-x64.gz";

fn bin_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    Ok(base.join("RustiPlay").join("bin"))
}

fn ytdlp_path() -> Result<PathBuf, String> {
    Ok(bin_dir()?.join("yt-dlp.exe"))
}

pub fn has_ytdlp() -> bool {
    ytdlp_path()
        .map(|p| std::fs::metadata(&p).map(|m| m.len() > 1_000_000).unwrap_or(false))
        .unwrap_or(false)
}

fn bin_ffmpeg() -> Result<PathBuf, String> {
    Ok(bin_dir()?.join("ffmpeg.exe"))
}

/// Returns FFmpeg from the app folder, or any FFmpeg already installed on the PC.
pub fn ffmpeg_path() -> Option<PathBuf> {
    if let Ok(p) = bin_ffmpeg() {
        if p.is_file() {
            return Some(p);
        }
    }
    crate::media::find_ffmpeg()
}

pub fn status() -> YtStatus {
    YtStatus {
        desktop: true,
        ytdlp: has_ytdlp(),
        ffmpeg: ffmpeg_path().is_some(),
    }
}

/// Downloads FFmpeg into the app folder when the PC has none.
fn ensure_ffmpeg(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    if let Some(p) = ffmpeg_path() {
        return Ok(p);
    }
    let dir = bin_dir()?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create the app folder: {}", e))?;
    let gz = dir.join("ffmpeg.gz");
    let dest = bin_ffmpeg()?;
    let _ = std::fs::remove_file(&gz);
    emit(
        app,
        "setup",
        0.0,
        "Setting up FFmpeg (about 30 MB, first time only)…",
    );

    let mut ok = false;
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-L",
        "--fail",
        "--silent",
        "--show-error",
        "--retry",
        "2",
        "--max-time",
        "600",
        "-o",
    ])
    .arg(&gz)
    .arg(FFMPEG_URL);
    no_window(&mut cmd);
    if let Ok(out) = cmd.output() {
        ok = out.status.success();
    }
    if !ok {
        let mut ps = Command::new("powershell.exe");
        let script = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri '{}' -OutFile '{}'",
            FFMPEG_URL,
            gz.to_string_lossy().replace('\'', "''")
        );
        ps.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script]);
        no_window(&mut ps);
        if let Ok(out) = ps.output() {
            ok = out.status.success();
        }
    }
    let size = std::fs::metadata(&gz).map(|m| m.len()).unwrap_or(0);
    if !ok || size < 5_000_000 {
        let _ = std::fs::remove_file(&gz);
        return Err("Could not download FFmpeg. Check your internet connection and try again.".into());
    }

    // Unpack the .gz with the .NET GZipStream (no extra tools needed).
    let _ = std::fs::remove_file(&dest);
    let script = format!(
        "$in = [IO.File]::OpenRead('{}'); $out = [IO.File]::Create('{}'); $gz = New-Object IO.Compression.GZipStream($in, [IO.Compression.CompressionMode]::Decompress); $gz.CopyTo($out); $gz.Dispose(); $out.Dispose(); $in.Dispose()",
        gz.to_string_lossy().replace('\'', "''"),
        dest.to_string_lossy().replace('\'', "''")
    );
    let mut ps = Command::new("powershell.exe");
    ps.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script]);
    no_window(&mut ps);
    let unpacked = ps.output().map(|o| o.status.success()).unwrap_or(false);
    let _ = std::fs::remove_file(&gz);
    if !unpacked || std::fs::metadata(&dest).map(|m| m.len() < 10_000_000).unwrap_or(true) {
        let _ = std::fs::remove_file(&dest);
        return Err("Could not install FFmpeg. Try again in a moment.".into());
    }
    Ok(dest)
}

fn emit(app: &tauri::AppHandle, stage: &str, percent: f64, text: &str) {
    let _ = app.emit(
        "yt_progress",
        Progress {
            stage: stage.to_string(),
            percent,
            text: text.to_string(),
        },
    );
}

/// Downloads yt-dlp.exe into the app folder on first use.
fn ensure_ytdlp(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let path = ytdlp_path()?;
    if has_ytdlp() {
        return Ok(path);
    }
    let dir = bin_dir()?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create the app folder: {}", e))?;
    let tmp = dir.join("yt-dlp.part.exe");
    let _ = std::fs::remove_file(&tmp);
    emit(
        app,
        "setup",
        0.0,
        "Setting up the downloader (about 24 MB, first time only)…",
    );

    let mut ok = false;
    // curl.exe ships with Windows 10 and later.
    let mut cmd = Command::new("curl.exe");
    cmd.args([
        "-L",
        "--fail",
        "--silent",
        "--show-error",
        "--retry",
        "2",
        "--max-time",
        "300",
        "-o",
    ])
    .arg(&tmp)
    .arg(YTDLP_URL);
    no_window(&mut cmd);
    if let Ok(out) = cmd.output() {
        ok = out.status.success();
    }
    if !ok {
        let mut ps = Command::new("powershell.exe");
        let script = format!(
            "[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri '{}' -OutFile '{}'",
            YTDLP_URL,
            tmp.to_string_lossy().replace('\'', "''")
        );
        ps.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script]);
        no_window(&mut ps);
        if let Ok(out) = ps.output() {
            ok = out.status.success();
        }
    }

    let size = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    if !ok || size < 1_000_000 {
        let _ = std::fs::remove_file(&tmp);
        return Err(
            "Could not download the YouTube downloader. Check your internet connection and try again."
                .into(),
        );
    }
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    std::fs::rename(&tmp, &path).map_err(|e| format!("Could not install the downloader: {}", e))?;
    Ok(path)
}

pub fn is_youtube_url(url: &str) -> bool {
    let lower = url.trim().to_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("https://") {
        r
    } else if let Some(r) = lower.strip_prefix("http://") {
        r
    } else {
        return false;
    };
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("");
    let host = host.strip_prefix("www.").unwrap_or(host);
    matches!(
        host,
        "youtube.com" | "m.youtube.com" | "music.youtube.com" | "youtu.be" | "youtube-nocookie.com"
    ) || host.ends_with(".youtube.com")
}

fn downloads_dir() -> PathBuf {
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let d = PathBuf::from(profile).join("Downloads");
        if d.is_dir() {
            return d;
        }
    }
    std::env::temp_dir()
}

/// Downloads a YouTube video (or its audio) into the user's Downloads folder.
/// Emits "yt_progress" events while it runs.
pub fn download(app: &tauri::AppHandle, url: &str, mode: &str) -> Result<String, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("Paste a YouTube link first.".into());
    }
    if !is_youtube_url(url) {
        return Err(
            "That does not look like a YouTube link. Paste a link like https://www.youtube.com/watch?v=…".into(),
        );
    }

    CANCEL.store(false, Ordering::SeqCst);
    emit(app, "setup", 0.0, "Preparing the downloader…");
    let exe = ensure_ytdlp(app)?;
    let ffmpeg = Some(ensure_ffmpeg(app)?);
    let dir = downloads_dir();
    let out_tpl = dir.join("%(title).150B [%(id)s].%(ext)s");
    let tmp_list = std::env::temp_dir().join(format!("rustiplay-yt-{}.txt", std::process::id()));
    let _ = std::fs::remove_file(&tmp_list);

    let mut cmd = Command::new(&exe);
    cmd.arg("--no-playlist")
        .arg("--newline")
        .arg("--encoding")
        .arg("utf-8")
        .arg("--no-warnings")
        .arg("--concurrent-fragments")
        .arg("4")
        .arg("--retries")
        .arg("5")
        .arg("--fragment-retries")
        .arg("5")
        .arg("--socket-timeout")
        .arg("15")
        .arg("--progress-template")
        .arg("download:%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s|%(progress.downloaded_bytes)s|%(progress.total_bytes_estimate)s")
        .arg("--print-to-file")
        .arg("after_move:filepath")
        .arg(&tmp_list)
        .arg("-o")
        .arg(&out_tpl);

    if mode == "audio" {
        cmd.args(["-f", "ba/b", "-x", "--audio-format", "mp3", "--audio-quality", "0"]);
    } else {
        // Up to 1080p keeps downloads fast and the files small.
        cmd.args([
            "-f",
            "bv*[ext=mp4][height<=1080]+ba[ext=m4a]/bv*[height<=1080]+ba/b[height<=1080]/b",
            "--merge-output-format",
            "mp4",
        ]);
    }
    for a in node_runtime_args() {
        cmd.arg(a);
    }
    cmd.arg(url);
    if let Some(ff) = &ffmpeg {
        if let Some(parent) = ff.parent() {
            if !parent.as_os_str().is_empty() {
                cmd.arg("--ffmpeg-location").arg(parent);
                let old = std::env::var("PATH").unwrap_or_default();
                cmd.env("PATH", format!("{};{}", parent.display(), old));
            }
        }
    }
    cmd.current_dir(&dir);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    no_window(&mut cmd);

    emit(app, "info", 0.0, "Connecting to YouTube…");
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Could not start the downloader: {}", e))?;
    CHILD_PID.store(child.id(), Ordering::SeqCst);

    let stderr = child.stderr.take().ok_or("Could not read downloader output.")?;
    let err_handle = std::thread::spawn(move || {
        let mut lines: Vec<String> = Vec::new();
        // Read bytes and decode lossily: yt-dlp output can use the Windows code page.
        for raw in BufReader::new(stderr).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&raw);
            let t = line.trim().to_string();
            if !t.is_empty() {
                lines.push(t);
                if lines.len() > 60 {
                    lines.remove(0);
                }
            }
        }
        lines
    });

    let stdout = child.stdout.take().ok_or("Could not read downloader output.")?;
    let mut last_pct = -1.0f64;
    let mut last_emit = Instant::now() - Duration::from_secs(1);
    let mut last_info = Instant::now() - Duration::from_secs(1);
    let label = if mode == "audio" {
        "Downloading audio"
    } else {
        "Downloading video"
    };
    for raw in BufReader::new(stdout).split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&raw);
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("download:") {
            let mut parts = rest.split('|');
            let pct_s = parts.next().unwrap_or("").trim().trim_end_matches('%').trim();
            let speed = parts.next().unwrap_or("").trim();
            let eta = parts.next().unwrap_or("").trim();
            let down = parts.next().unwrap_or("").trim().parse::<f64>().ok();
            let total = parts.next().unwrap_or("").trim().parse::<f64>().ok();
            if let Ok(pct) = pct_s.parse::<f64>() {
                let now = Instant::now();
                let moved = (pct - last_pct).abs() >= 0.1;
                let due = now.duration_since(last_emit) >= Duration::from_millis(150);
                if (pct >= 0.0 && moved && due) || (pct >= 100.0 && last_pct < 100.0) || last_pct < 0.0 {
                    last_pct = pct;
                    last_emit = now;
                    let mut bits: Vec<String> = vec![label.to_string()];
                    match (down, total) {
                        (Some(d), Some(t)) if t > 0.0 => {
                            bits.push(format!("{} of {}", fmt_bytes(d), fmt_bytes(t)));
                        }
                        (Some(d), _) if d > 0.0 => bits.push(fmt_bytes(d)),
                        _ => {}
                    }
                    if !speed.is_empty() && speed != "N/A" && speed != "Unknown" && speed != "?" {
                        bits.push(speed.to_string());
                    }
                    if !eta.is_empty() && eta != "N/A" && eta != "Unknown" && eta != "?" {
                        bits.push(format!("ETA {}", eta));
                    }
                    emit(app, "download", pct, &bits.join("  ·  "));
                }
            }
        } else if l.starts_with("[youtube]") || l.starts_with("[info]") {
            let now = Instant::now();
            if now.duration_since(last_info) >= Duration::from_millis(900) {
                last_info = now;
                emit(app, "info", 0.0, "Reading video info…");
            }
        } else if l.starts_with("[Merger]") {
            emit(app, "processing", 100.0, "Merging video and audio…");
        } else if l.starts_with("[ExtractAudio]") {
            emit(app, "processing", 100.0, "Converting to MP3…");
        } else if l.starts_with("[VideoConvertor]") || l.starts_with("[FixupM3u8]") {
            emit(app, "processing", 100.0, "Finishing the file…");
        }
    }

    let status = child.wait().map_err(|e| e.to_string())?;
    CHILD_PID.store(0, Ordering::SeqCst);
    let err_lines = err_handle.join().unwrap_or_default();
    if CANCEL.load(Ordering::SeqCst) {
        let _ = std::fs::remove_file(&tmp_list);
        return Err("Download cancelled.".into());
    }
    if !status.success() {
        let _ = std::fs::remove_file(&tmp_list);
        let raw = err_lines.join(" ");
        let low = raw.to_lowercase();
        let msg = if low.contains("sign in to confirm") || low.contains("not a bot") {
            "YouTube asked for a sign-in check. Wait a moment and try again, or use another link."
                .to_string()
        } else if low.contains("ffmpeg") {
            "This quality needs FFmpeg. Put ffmpeg.exe next to RustiPlay.exe or on PATH, then try again."
                .to_string()
        } else if low.contains("unsupported url") {
            "This link is not a YouTube video.".to_string()
        } else if low.contains("requested format is not available") || low.contains("no video formats found") {
            "YouTube did not give a downloadable format for this video. Wait a moment and try again, or use another link.".to_string()
        } else if low.contains("video unavailable") || low.contains("private video") {
            "This video is not available. It may be private, removed or blocked in your region."
                .to_string()
        } else {
            let short: String = raw.chars().take(300).collect();
            format!("Download failed. {}", short.trim())
        };
        return Err(msg);
    }

    // The saved file path is written by --print-to-file.
    let mut path = std::fs::read_to_string(&tmp_list)
        .unwrap_or_default()
        .lines()
        .last()
        .unwrap_or("")
        .trim()
        .to_string();
    let _ = std::fs::remove_file(&tmp_list);
    if path.is_empty() || !Path::new(&path).is_file() {
        // Fallback: newest file in the Downloads folder.
        let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                if let Ok(m) = e.metadata() {
                    if m.is_file() {
                        if let Ok(t) = m.modified() {
                            if best.as_ref().map(|b| t > b.0).unwrap_or(true) {
                                best = Some((t, e.path()));
                            }
                        }
                    }
                }
            }
        }
        path = best.map(|b| b.1.to_string_lossy().to_string()).unwrap_or_default();
    }
    if path.is_empty() {
        return Err("The download finished, but the file was not found.".into());
    }
    emit(app, "done", 100.0, "Saved");
    Ok(path)
}
