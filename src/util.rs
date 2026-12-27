use std::io::Read;

pub fn read_text(path: &str) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("Cannot open file: {}", e))?;
    if meta.is_dir() {
        return Err("This is a folder, not a file.".into());
    }
    const CAP: u64 = 8 * 1024 * 1024;
    let truncated = meta.len() > CAP;
    let f = std::fs::File::open(path).map_err(|e| format!("Cannot open file: {}", e))?;
    let mut buf = Vec::new();
    f.take(CAP).read_to_end(&mut buf).map_err(|e| format!("Cannot read file: {}", e))?;

    let mut text = if buf.starts_with(&[0xFF, 0xFE]) {
        decode_utf16(&buf[2..], true)
    } else if buf.starts_with(&[0xFE, 0xFF]) {
        decode_utf16(&buf[2..], false)
    } else if buf.starts_with(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(&buf[3..]).into_owned()
    } else {
        String::from_utf8_lossy(&buf).into_owned()
    };
    if truncated {
        text.push_str("\n\n[File is larger than 8 MB. Only the first 8 MB are shown.]");
    }
    Ok(text)
}

fn decode_utf16(bytes: &[u8], le: bool) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| {
            if le {
                u16::from_le_bytes([c[0], c[1]])
            } else {
                u16::from_be_bytes([c[0], c[1]])
            }
        })
        .collect();
    String::from_utf16_lossy(&units)
}

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}
