//! Export of the book list and the duplicate groups as CSV (FR-12b: look at the result without
//! applying anything).

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::csv::document;
use crate::service::{ErrorDto, Service, SuggestionFilterDto};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResultDto {
    /// Data rows written (without the header).
    pub rows: u64,
}

fn bad(msg: &str) -> ErrorDto {
    ErrorDto::new("bad_export", msg)
}

fn check_dest(dest: &str, overwrite: bool) -> Result<&Path, ErrorDto> {
    let p = Path::new(dest);
    if !p.is_absolute() || dest.starts_with(r"\\?\") {
        return Err(bad(
            "Đường dẫn file CSV phải là đường dẫn đầy đủ (ví dụ D:\\Sách\\danh-sach.csv).",
        ));
    }
    if !p.extension().is_some_and(|e| e.eq_ignore_ascii_case("csv")) {
        return Err(bad("File xuất phải có đuôi .csv."));
    }
    if !p.parent().is_some_and(Path::is_dir) {
        return Err(bad("Thư mục chứa file CSV không tồn tại."));
    }
    if p.is_dir() {
        return Err(bad("Đường dẫn trỏ tới một thư mục, không phải file."));
    }
    if p.exists() && !overwrite {
        return Err(ErrorDto::new("export_exists", "File CSV đã tồn tại."));
    }
    Ok(p)
}

/// Writes through a temporary file so a failure never leaves a half-written export.
fn write_atomic(dest: &Path, text: &str) -> Result<(), ErrorDto> {
    write_atomic_with(dest, text, |p, t| std::fs::write(p, t.as_bytes()))
}

fn write_atomic_with(
    dest: &Path,
    text: &str,
    write: impl FnOnce(&Path, &str) -> std::io::Result<()>,
) -> Result<(), ErrorDto> {
    let tmp = dest.with_file_name(format!(".bo-export-{}.part", std::process::id()));
    let fail = |_| ErrorDto::new("export_failed", "Không ghi được file CSV.");
    write(&tmp, text).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        fail(e)
    })?;
    std::fs::rename(&tmp, dest).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        fail(e)
    })
}

impl Service {
    /// `kind` is `books` (the list with topics and confidence, honouring `filter`) or `duplicates`
    /// (every member of every exact group, marking the one to keep).
    pub fn export_csv(
        &self,
        kind: &str,
        dest: &str,
        filter: &SuggestionFilterDto,
        overwrite: bool,
    ) -> Result<ExportResultDto, ErrorDto> {
        let dest = check_dest(dest, overwrite)?;
        let (header, rows): (&[&str], Vec<Vec<String>>) = match kind {
            "books" => (
                &[
                    "Đường dẫn",
                    "Tiêu đề",
                    "Tác giả",
                    "Năm",
                    "PDF scan",
                    "Sách mới",
                    "Chủ đề",
                    "Mức",
                    "Độ tin cậy",
                    "Lý do",
                ],
                self.book_rows(filter)?,
            ),
            "duplicates" => (
                &[
                    "Nhóm",
                    "Đường dẫn",
                    "Dung lượng (byte)",
                    "Định dạng",
                    "Giữ lại",
                    "Lý do giữ",
                ],
                self.duplicate_rows()?,
            ),
            _ => return Err(bad("Loại xuất không hợp lệ (books hoặc duplicates).")),
        };
        write_atomic(dest, &document(header, &rows))?;
        Ok(ExportResultDto {
            rows: rows.len() as u64,
        })
    }

    fn book_rows(&self, filter: &SuggestionFilterDto) -> Result<Vec<Vec<String>>, ErrorDto> {
        let names: std::collections::HashMap<i64, String> =
            self.topics()?.into_iter().map(|t| (t.id, t.name)).collect();
        let yn = |b: bool| if b { "có" } else { "không" }.to_string();
        // one pass over the whole library (not page after page, which would reload it every time)
        let mut all = filter.clone();
        all.limit = usize::MAX;
        all.offset = 0;
        let p = self.suggestions_capped(&all, usize::MAX)?;
        let mut rows = Vec::with_capacity(p.items.len());
        for i in p.items {
            rows.push(vec![
                i.path,
                i.title.unwrap_or_default(),
                i.author.unwrap_or_default(),
                i.year.map(|y| y.to_string()).unwrap_or_default(),
                yn(i.is_scan),
                yn(i.is_new),
                i.topic_id.and_then(|t| names.get(&t).cloned()).unwrap_or_default(),
                i.level,
                format!("{:.2}", i.confidence),
                i.reasons.into_iter().map(|r| r.text).collect::<Vec<_>>().join("; "),
            ]);
        }
        Ok(rows)
    }

    fn duplicate_rows(&self) -> Result<Vec<Vec<String>>, ErrorDto> {
        let mut rows = Vec::new();
        for g in self.groups()? {
            for (i, m) in g.members.iter().enumerate() {
                let keep = i == g.keep_index;
                rows.push(vec![
                    g.id.clone(),
                    m.path.clone(),
                    m.size.to_string(),
                    m.ext.clone(),
                    if keep { "có" } else { "không" }.to_string(),
                    if keep { g.keep_reason.clone() } else { String::new() },
                ]);
            }
        }
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_write_leaves_no_temp_file_and_no_export() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("out.csv");
        let err = write_atomic_with(&dest, "abc", |p, t| {
            std::fs::write(p, &t.as_bytes()[..1])?; // a partial write, then the disk "fills up"
            Err(std::io::Error::other("disk full"))
        })
        .unwrap_err();
        assert_eq!(err.code, "export_failed");
        assert!(!dest.exists());
        assert_eq!(
            std::fs::read_dir(dir.path()).unwrap().count(),
            0,
            "file tạm đã được dọn"
        );
    }
}
