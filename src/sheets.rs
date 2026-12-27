use calamine::{open_workbook_auto, Data, Reader};
use serde::Serialize;

#[derive(Serialize)]
pub struct SheetOut {
    name: String,
    rows: Vec<Vec<String>>,
    truncated: bool,
}

#[derive(Serialize)]
pub struct BookOut {
    sheets: Vec<SheetOut>,
    total_rows: usize,
}

const MAX_ROWS: usize = 1500;
const MAX_COLS: usize = 200;

pub fn read_book(path: &str) -> Result<BookOut, String> {
    let mut wb = open_workbook_auto(path)
        .map_err(|e| format!("Could not read this spreadsheet: {}", e))?;
    let names = wb.sheet_names().to_vec();
    let mut sheets = Vec::new();
    let mut total_rows = 0usize;
    for name in names {
        let range = match wb.worksheet_range(&name) {
            Ok(r) => r,
            Err(_) => continue,
        };
        let row_count = range.rows().len();
        total_rows += row_count;
        let mut rows: Vec<Vec<String>> = Vec::new();
        for row in range.rows().take(MAX_ROWS) {
            let mut r: Vec<String> = Vec::new();
            for (ci, cell) in row.iter().enumerate() {
                if ci >= MAX_COLS {
                    break;
                }
                r.push(cell_to_string(cell));
            }
            while r.last().map(|s| s.is_empty()).unwrap_or(false) {
                r.pop();
            }
            rows.push(r);
        }
        while rows.last().map(|r| r.is_empty()).unwrap_or(false) {
            rows.pop();
        }
        let truncated = row_count > MAX_ROWS;
        sheets.push(SheetOut {
            name,
            rows,
            truncated,
        });
    }
    if sheets.is_empty() {
        return Err("This workbook has no readable sheets.".into());
    }
    Ok(BookOut {
        sheets,
        total_rows,
    })
}

fn cell_to_string(c: &Data) -> String {
    match c {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Float(f) => {
            if f.fract() == 0.0 && f.abs() < 1e15 {
                format!("{}", *f as i64)
            } else {
                let s = format!("{:.10}", f);
                s.trim_end_matches('0').trim_end_matches('.').to_string()
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => {
            if *b {
                "TRUE".into()
            } else {
                "FALSE".into()
            }
        }
        Data::DateTime(dt) => excel_serial_to_string(dt.as_f64()),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("#{:?}", e),
    }
}

/// Converts an Excel serial date (1900 date system) into "YYYY-MM-DD HH:MM".
fn excel_serial_to_string(serial: f64) -> String {
    if !(1.0..2_958_466.0).contains(&serial) {
        return format!("{}", serial);
    }
    let days = serial.floor() as i64;
    let frac = serial - serial.floor();
    // Serial 1 is 1900-01-01; day 0 in this algorithm is 1899-12-30 (day offset 25569 to Unix).
    let (y, m, d) = civil_from_days(days - 25569);
    let mins = ((frac * 1440.0).round() as i64).clamp(0, 1439);
    if frac <= 0.0 {
        format!("{:04}-{:02}-{:02}", y, m, d)
    } else {
        format!("{:04}-{:02}-{:02} {:02}:{:02}", y, m, d, mins / 60, mins % 60)
    }
}

/// Days since 1970-01-01 -> (year, month, day).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as i64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
