//! Minimal CSV writer for exports: RFC 4180 quoting, CRLF line ends, a UTF-8 byte-order mark so
//! Excel shows Vietnamese correctly, and a guard against formulas in cells.

/// One cell, quoted when needed. A cell that starts with `= + - @` or a control character would be
/// run as a formula by spreadsheet programs, so it gets a leading apostrophe.
pub fn cell(value: &str) -> String {
    let mut v = value.to_string();
    if v.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        v.insert(0, '\'');
    }
    if v.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v
    }
}

pub fn row(cells: &[String]) -> String {
    let mut line = cells.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",");
    line.push_str("\r\n");
    line
}

/// The whole file: BOM, header, rows.
pub fn document(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::from('\u{feff}');
    out.push_str(&row(&header.iter().map(|h| h.to_string()).collect::<Vec<_>>()));
    for r in rows {
        out.push_str(&row(r));
    }
    out
}
