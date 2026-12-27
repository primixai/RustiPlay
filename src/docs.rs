use base64::{engine::general_purpose::STANDARD, Engine as _};
use roxmltree::{Document, Node};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use zip::ZipArchive;

use crate::util::esc;

/// Background brightness of the document page (#0f0f13).
const PAGE_LUM: f64 = 0.006;

fn srgb_lin(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn rel_lum(r: f64, g: f64, b: f64) -> f64 {
    0.2126 * srgb_lin(r) + 0.7152 * srgb_lin(g) + 0.0722 * srgb_lin(b)
}

/// Keeps the text color on the dark page readable. Many Word files set text
/// to black or dark gray; that would vanish on the dark page. Dark colors are
/// mixed with white until they have enough contrast, so the hue stays the same.
fn readable_color(hex: &str) -> Option<String> {
    let r = u8::from_str_radix(&hex[0..2], 16).ok()? as f64 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()? as f64 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()? as f64 / 255.0;
    let contrast = |r: f64, g: f64, b: f64| (rel_lum(r, g, b) + 0.05) / (PAGE_LUM + 0.05);
    let (mut rr, mut gg, mut bb) = (r, g, b);
    let mut t: f64 = 0.0;
    while t < 1.0 && contrast(rr, gg, bb) < 6.0 {
        t = (t + 0.04).min(1.0);
        rr = r + (1.0 - r) * t;
        gg = g + (1.0 - g) * t;
        bb = b + (1.0 - b) * t;
    }
    Some(format!(
        "#{:02x}{:02x}{:02x}",
        (rr * 255.0).round() as u8,
        (gg * 255.0).round() as u8,
        (bb * 255.0).round() as u8
    ))
}

fn attr<'a, 'b>(node: Node<'a, 'b>, name: &str) -> Option<String> {
    node.attributes()
        .find(|a| a.name() == name)
        .map(|a| a.value().to_string())
}

fn read_entry(zip: &mut ZipArchive<File>, name: &str) -> Result<String, String> {
    let mut f = zip
        .by_name(name)
        .map_err(|_| "The document is damaged: a required part is missing.".to_string())?;
    let mut s = String::with_capacity(f.size().min(16 * 1024 * 1024) as usize);
    f.read_to_string(&mut s)
        .map_err(|e| format!("Could not read the document: {}", e))?;
    Ok(s)
}

fn is_displayable(name: &str) -> bool {
    let l = name.to_lowercase();
    [".png", ".jpg", ".jpeg", ".gif", ".bmp", ".svg", ".webp"]
        .iter()
        .any(|e| l.ends_with(e))
}

fn mime_for(path: &str) -> &'static str {
    let l = path.to_lowercase();
    if l.ends_with(".png") {
        "image/png"
    } else if l.ends_with(".jpg") || l.ends_with(".jpeg") {
        "image/jpeg"
    } else if l.ends_with(".gif") {
        "image/gif"
    } else if l.ends_with(".bmp") {
        "image/bmp"
    } else if l.ends_with(".svg") {
        "image/svg+xml"
    } else if l.ends_with(".webp") {
        "image/webp"
    } else {
        "application/octet-stream"
    }
}

fn normalize_zip_path(p: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

/// Zip path of the image that a relationship id points at.
fn image_entry(rels: &HashMap<String, String>, id: &str) -> Option<String> {
    let target = rels.get(id)?;
    let entry = if let Some(stripped) = target.strip_prefix('/') {
        stripped.to_string()
    } else {
        format!("word/{}", target)
    };
    Some(normalize_zip_path(&entry))
}

// ---------------------------------------------------------------------------
// Word .docx -> HTML
// ---------------------------------------------------------------------------

pub fn docx_to_html(path: &str) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("Cannot open file: {}", e))?;
    let mut zip =
        ZipArchive::new(file).map_err(|_| "This is not a valid .docx file.".to_string())?;
    let doc_xml = read_entry(&mut zip, "word/document.xml")?;

    let mut rels: HashMap<String, String> = HashMap::new();
    if let Ok(rels_xml) = read_entry(&mut zip, "word/_rels/document.xml.rels") {
        if let Ok(d) = Document::parse(&rels_xml) {
            for n in d
                .descendants()
                .filter(|n| n.is_element() && n.tag_name().name() == "Relationship")
            {
                if let (Some(id), Some(t)) = (attr(n, "Id"), attr(n, "Target")) {
                    rels.insert(id, t);
                }
            }
        }
    }

    let doc = Document::parse(&doc_xml)
        .map_err(|_| "The document content could not be parsed.".to_string())?;
    let body = doc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "body")
        .ok_or("The document has no body.")?;

    // Read and encode only the images the document really uses. Files in
    // word/media that are not placed in the text are skipped, which keeps
    // large files fast to open.
    let mut used: Vec<String> = Vec::new();
    for n in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "blip")
    {
        if let Some(embed) = attr(n, "embed") {
            if let Some(entry) = image_entry(&rels, &embed) {
                if is_displayable(&entry) && !used.contains(&entry) {
                    used.push(entry);
                }
            }
        }
    }
    let mut media: HashMap<String, String> = HashMap::with_capacity(used.len());
    for name in used {
        if let Ok(mut f) = zip.by_name(&name) {
            if f.size() > 12 * 1024 * 1024 {
                continue;
            }
            let mut buf = Vec::with_capacity(f.size() as usize);
            if f.read_to_end(&mut buf).is_ok() {
                media.insert(
                    name.clone(),
                    format!("data:{};base64,{}", mime_for(&name), STANDARD.encode(&buf)),
                );
            }
        }
    }

    let mut html = String::with_capacity(doc_xml.len() + media.len() * 1024);
    let mut open_list: Option<&'static str> = None;
    for child in body.children().filter(|n| n.is_element()) {
        emit_block(child, &rels, &media, &mut html, &mut open_list);
    }
    if let Some(t) = open_list.take() {
        html.push_str(if t == "ol" { "</ol>" } else { "</ul>" });
    }
    if html.trim().is_empty() {
        html.push_str("<p class=\"doc-empty\">This document is empty.</p>");
    }
    Ok(html)
}

fn emit_block(
    node: Node,
    rels: &HashMap<String, String>,
    media: &HashMap<String, String>,
    html: &mut String,
    open_list: &mut Option<&'static str>,
) {
    match node.tag_name().name() {
        "p" => {
            let mut style = String::new();
            let mut is_list = false;
            let mut align = String::new();
            if let Some(ppr) = node
                .children()
                .find(|n| n.is_element() && n.tag_name().name() == "pPr")
            {
                for c in ppr.children().filter(|n| n.is_element()) {
                    match c.tag_name().name() {
                        "pStyle" => style = attr(c, "val").unwrap_or_default(),
                        "numPr" => {
                            is_list = true;
                            if let Some(n) = c
                                .children()
                                .find(|n| n.is_element() && n.tag_name().name() == "numId")
                            {
                                if attr(n, "val").as_deref() == Some("0") {
                                    is_list = false;
                                }
                            }
                        }
                        "jc" => align = attr(c, "val").unwrap_or_default(),
                        _ => {}
                    }
                }
            }
            let inner = inline_children(node, rels, media);
            let lower = style.to_lowercase();

            if is_list {
                let tag: &'static str = if lower.contains("number") { "ol" } else { "ul" };
                if *open_list != Some(tag) {
                    if let Some(t) = open_list.take() {
                        html.push_str(if t == "ol" { "</ol>" } else { "</ul>" });
                    }
                    html.push_str(if tag == "ol" { "<ol>" } else { "<ul>" });
                    *open_list = Some(tag);
                }
                html.push_str("<li>");
                html.push_str(&inner);
                html.push_str("</li>");
                return;
            }
            if let Some(t) = open_list.take() {
                html.push_str(if t == "ol" { "</ol>" } else { "</ul>" });
            }
            if inner.trim().is_empty() {
                html.push_str("<p class=\"doc-empty\"><br></p>");
                return;
            }
            let style_attr = match align.as_str() {
                "center" => " style=\"text-align:center\"",
                "right" | "end" => " style=\"text-align:right\"",
                _ => "",
            };
            let tag = match lower.as_str() {
                "title" | "heading1" | "heading 1" => Some("h1"),
                "heading2" | "heading 2" => Some("h2"),
                "heading3" | "heading 3" | "subtitle" => Some("h3"),
                "heading4" | "heading 4" => Some("h4"),
                "heading5" | "heading 5" => Some("h5"),
                "heading6" | "heading 6" => Some("h6"),
                "quote" | "intensequote" => Some("blockquote"),
                _ => None,
            };
            let cls = match lower.as_str() {
                "title" => " class=\"doc-title\"",
                "subtitle" => " class=\"doc-subtitle\"",
                _ => "",
            };
            match tag {
                Some(t) => {
                    html.push('<');
                    html.push_str(t);
                    html.push_str(cls);
                    html.push_str(style_attr);
                    html.push('>');
                    html.push_str(&inner);
                    html.push_str("</");
                    html.push_str(t);
                    html.push('>');
                }
                None => {
                    html.push_str("<p");
                    html.push_str(style_attr);
                    html.push('>');
                    html.push_str(&inner);
                    html.push_str("</p>");
                }
            }
        }
        "tbl" => {
            if let Some(t) = open_list.take() {
                html.push_str(if t == "ol" { "</ol>" } else { "</ul>" });
            }
            table_html(node, rels, media, html);
        }
        "sdt" => {
            if let Some(content) = node
                .children()
                .find(|n| n.is_element() && n.tag_name().name() == "sdtContent")
            {
                for c in content.children().filter(|n| n.is_element()) {
                    emit_block(c, rels, media, html, open_list);
                }
            }
        }
        _ => {}
    }
}

fn inline_children(
    node: Node,
    rels: &HashMap<String, String>,
    media: &HashMap<String, String>,
) -> String {
    let mut out = String::new();
    for c in node.children().filter(|n| n.is_element()) {
        match c.tag_name().name() {
            "r" => out.push_str(&run_html(c, rels, media)),
            "hyperlink" => {
                let inner = inline_children(c, rels, media);
                let href = attr(c, "id")
                    .and_then(|id| rels.get(&id).cloned())
                    .unwrap_or_default();
                if href.starts_with("http") || href.starts_with("mailto") || href.starts_with("www")
                {
                    out.push_str(&format!(
                        "<a href=\"{}\" rel=\"noreferrer\">{}</a>",
                        esc(&href),
                        inner
                    ));
                } else {
                    out.push_str(&inner);
                }
            }
            "ins" | "smartTag" | "fldSimple" | "bdo" | "dir" | "sdt" | "sdtContent" | "moveTo" => {
                out.push_str(&inline_children(c, rels, media))
            }
            _ => {}
        }
    }
    out
}

fn run_html(
    run: Node,
    rels: &HashMap<String, String>,
    media: &HashMap<String, String>,
) -> String {
    let mut bold = false;
    let mut italic = false;
    let mut underline = false;
    let mut strike = false;
    let mut vert = String::new();
    let mut color = String::new();
    if let Some(rpr) = run
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == "rPr")
    {
        for c in rpr.children().filter(|n| n.is_element()) {
            let v = attr(c, "val").unwrap_or_default();
            let on = |v: &str| v != "0" && v != "false" && v != "none";
            match c.tag_name().name() {
                "b" => bold = on(&v),
                "i" => italic = on(&v),
                "u" => underline = v != "none",
                "strike" | "dstrike" => strike = on(&v),
                "vertAlign" => vert = v,
                "color" => {
                    if v.len() == 6 && v.chars().all(|ch| ch.is_ascii_hexdigit()) {
                        color = readable_color(&v).unwrap_or_else(|| format!("#{}", v));
                    }
                }
                _ => {}
            }
        }
    }
    let mut inner = String::new();
    for c in run.children().filter(|n| n.is_element()) {
        match c.tag_name().name() {
            "t" => inner.push_str(&esc(c.text().unwrap_or(""))),
            "tab" => inner.push_str("<span class=\"doc-tab\"></span>"),
            "br" | "cr" => inner.push_str("<br/>"),
            "noBreakHyphen" => inner.push('-'),
            "drawing" => inner.push_str(&image_html(c, rels, media)),
            _ => {}
        }
    }
    if inner.is_empty() {
        return inner;
    }
    let mut s = inner;
    if strike {
        s = format!("<s>{}</s>", s);
    }
    if underline {
        s = format!("<u>{}</u>", s);
    }
    if italic {
        s = format!("<em>{}</em>", s);
    }
    if bold {
        s = format!("<strong>{}</strong>", s);
    }
    if vert == "superscript" {
        s = format!("<sup>{}</sup>", s);
    } else if vert == "subscript" {
        s = format!("<sub>{}</sub>", s);
    }
    if !color.is_empty() {
        s = format!("<span style=\"color:{}\">{}</span>", color, s);
    }
    s
}

fn image_html(
    drawing: Node,
    rels: &HashMap<String, String>,
    media: &HashMap<String, String>,
) -> String {
    let blip = drawing
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "blip");
    let Some(blip) = blip else { return String::new() };
    let Some(embed) = attr(blip, "embed") else { return String::new() };
    let Some(entry) = image_entry(rels, &embed) else { return String::new() };
    let Some(src) = media.get(&entry) else {
        return String::from("<span class=\"doc-missing\">[image]</span>");
    };
    let mut style = String::new();
    if let Some(ext) = drawing
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "extent")
    {
        if let Some(cx) = attr(ext, "cx") {
            if let Ok(v) = cx.parse::<f64>() {
                let px = (v / 9525.0).round() as i64;
                if px > 0 {
                    style = format!(" style=\"width:{}px\"", px.min(760));
                }
            }
        }
    }
    format!(
        "<img class=\"doc-img\" src=\"{}\"{} loading=\"lazy\" decoding=\"async\" alt=\"\" />",
        src, style
    )
}

fn table_html(
    tbl: Node,
    rels: &HashMap<String, String>,
    media: &HashMap<String, String>,
    html: &mut String,
) {
    html.push_str("<div class=\"doc-table-wrap\"><table class=\"doc-table\">");
    for tr in tbl
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == "tr")
    {
        html.push_str("<tr>");
        for tc in tr
            .children()
            .filter(|n| n.is_element() && n.tag_name().name() == "tc")
        {
            let mut colspan = String::new();
            if let Some(tcpr) = tc
                .children()
                .find(|n| n.is_element() && n.tag_name().name() == "tcPr")
            {
                if let Some(gs) = tcpr
                    .children()
                    .find(|n| n.is_element() && n.tag_name().name() == "gridSpan")
                {
                    if let Some(v) = attr(gs, "val") {
                        if v != "1" {
                            colspan = format!(" colspan=\"{}\"", v);
                        }
                    }
                }
            }
            html.push_str("<td");
            html.push_str(&colspan);
            html.push('>');
            let mut inner = String::new();
            for c in tc.children().filter(|n| n.is_element()) {
                match c.tag_name().name() {
                    "p" => {
                        let t = inline_children(c, rels, media);
                        if !t.trim().is_empty() {
                            inner.push_str(&t);
                            inner.push_str("<br/>");
                        }
                    }
                    "tbl" => table_html(c, rels, media, &mut inner),
                    "sdt" => {
                        if let Some(sc) = c
                            .children()
                            .find(|n| n.is_element() && n.tag_name().name() == "sdtContent")
                        {
                            for cc in sc
                                .children()
                                .filter(|n| n.is_element() && n.tag_name().name() == "p")
                            {
                                let t = inline_children(cc, rels, media);
                                if !t.trim().is_empty() {
                                    inner.push_str(&t);
                                    inner.push_str("<br/>");
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            if inner.ends_with("<br/>") {
                inner.truncate(inner.len() - 5);
            }
            html.push_str(&inner);
            html.push_str("</td>");
        }
        html.push_str("</tr>");
    }
    html.push_str("</table></div>");
}

// ---------------------------------------------------------------------------
// OpenDocument text (.odt) -> HTML
// ---------------------------------------------------------------------------

pub fn odt_to_html(path: &str) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("Cannot open file: {}", e))?;
    let mut zip =
        ZipArchive::new(file).map_err(|_| "This is not a valid .odt file.".to_string())?;
    let content = read_entry(&mut zip, "content.xml")?;
    let doc = Document::parse(&content)
        .map_err(|_| "The document content could not be parsed.".to_string())?;
    let body = doc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "text")
        .unwrap_or_else(|| doc.root_element());
    let mut html = String::new();
    for n in body
        .children()
        .filter(|n| n.is_element() && matches!(n.tag_name().name(), "p" | "h"))
    {
        let mut text = String::new();
        for d in n.descendants() {
            if d.is_text() {
                text.push_str(d.text().unwrap_or(""));
            } else if d.is_element() {
                match d.tag_name().name() {
                    "s" => {
                        let c = attr(d, "c").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1);
                        for _ in 0..c {
                            text.push(' ');
                        }
                    }
                    "tab" => text.push('\t'),
                    "line-break" => text.push('\n'),
                    _ => {}
                }
            }
        }
        if n.tag_name().name() == "h" {
            html.push_str(&format!("<h2>{}</h2>", esc(&text)));
        } else if text.trim().is_empty() {
            html.push_str("<p class=\"doc-empty\"><br></p>");
        } else {
            html.push_str(&format!(
                "<p>{}</p>",
                esc(&text).replace('\n', "<br/>")
            ));
        }
    }
    if html.trim().is_empty() {
        html.push_str("<p class=\"doc-empty\">This document is empty.</p>");
    }
    Ok(html)
}

// ---------------------------------------------------------------------------
// Rich Text Format (.rtf) -> plain text
// ---------------------------------------------------------------------------

pub fn rtf_to_text(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut stack: Vec<bool> = Vec::new();
    let mut i = 0usize;
    while i < len {
        let c = chars[i];
        if c == '{' {
            stack.push(false);
            i += 1;
        } else if c == '}' {
            stack.pop();
            i += 1;
        } else if c == '\\' {
            i += 1;
            if i >= len {
                break;
            }
            let n = chars[i];
            if n == '\'' {
                if i + 2 < len {
                    let hex: String = chars[i + 1..i + 3].iter().collect();
                    if let Ok(v) = u8::from_str_radix(&hex, 16) {
                        if !ignored(&stack) {
                            out.push(v as char);
                        }
                    }
                }
                i += 3;
            } else if n == '*' {
                if let Some(top) = stack.last_mut() {
                    *top = true;
                }
                i += 1;
            } else if n == '\\' || n == '{' || n == '}' {
                if !ignored(&stack) {
                    out.push(n);
                }
                i += 1;
            } else if n == '~' {
                if !ignored(&stack) {
                    out.push('\u{a0}');
                }
                i += 1;
            } else if n == '-' || n == '_' {
                i += 1;
            } else if n.is_ascii_alphabetic() {
                let start = i;
                while i < len && chars[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                let num_start = i;
                if i < len && chars[i] == '-' {
                    i += 1;
                }
                while i < len && chars[i].is_ascii_digit() {
                    i += 1;
                }
                let num: Option<i32> = chars[num_start..i].iter().collect::<String>().parse().ok();
                if i < len && chars[i] == ' ' {
                    i += 1;
                }
                if !ignored(&stack) {
                    match word.as_str() {
                        "par" | "line" | "sect" | "page" => out.push('\n'),
                        "tab" => out.push('\t'),
                        "u" => {
                            if let Some(v) = num {
                                let code = if v < 0 { v + 65536 } else { v } as u32;
                                if let Some(ch) = char::from_u32(code) {
                                    out.push(ch);
                                }
                            }
                        }
                        "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" | "header"
                        | "footer" | "listtable" | "listoverridetable" | "rsidtbl"
                        | "generator" | "xmlnstbl" | "themedata" | "colorschememapping"
                        | "latentstyles" | "datastore" | "fldinst" => {
                            if let Some(top) = stack.last_mut() {
                                *top = true;
                            }
                        }
                        _ => {}
                    }
                }
            } else {
                i += 1;
            }
        } else {
            if c != '\r' && !ignored(&stack) {
                out.push(c);
            }
            i += 1;
        }
    }
    out.trim().to_string()
}

fn ignored(stack: &[bool]) -> bool {
    stack.iter().any(|f| *f)
}
