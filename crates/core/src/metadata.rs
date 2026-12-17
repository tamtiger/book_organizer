//! Reads embedded metadata and detects scanned PDFs (docs/09). Read-only: files are only opened
//! for reading, and every parser runs inside `catch_unwind` because third-party readers can
//! panic on malformed input and a scan must never stop for one bad book.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use lopdf::{Document, Object};

/// PDFs above this size are only read through their metadata, never parsed whole.
pub const PDF_MAX_BYTES: u64 = 300 * 1024 * 1024;
/// Page-1 text below this many non-space characters counts as "no text layer".
pub const SCAN_TEXT_THRESHOLD: usize = 20;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct BookMeta {
    pub title: Option<String>,
    pub author: Option<String>,
    pub isbn: Option<String>,
    pub subject: Option<String>,
    pub language: Option<String>,
    pub year: Option<i32>,
    pub pages: Option<u32>,
    /// `Some(true)` for an image-only first page, `None` when it could not be judged.
    pub is_scan: Option<bool>,
    /// Findings such as `encrypted`, `drm`, `too_large`.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Epub,
    Mobi,
    Djvu,
    Chm,
    Unknown,
}

impl Format {
    pub fn as_str(self) -> &'static str {
        match self {
            Format::Pdf => "pdf",
            Format::Epub => "epub",
            Format::Mobi => "mobi",
            Format::Djvu => "djvu",
            Format::Chm => "chm",
            Format::Unknown => "unknown",
        }
    }
}

/// Detects the container by its structure; the extension is never trusted.
pub fn sniff(path: &Path) -> Format {
    let Ok(mut f) = File::open(path) else {
        return Format::Unknown;
    };
    let mut head = [0u8; 80];
    let n = f.read(&mut head).unwrap_or(0);
    let head = &head[..n];
    if head.starts_with(b"%PDF") {
        Format::Pdf
    } else if head.starts_with(b"AT&TFORM") && head.len() >= 16 && matches!(&head[12..16], b"DJVU" | b"DJVM") {
        Format::Djvu
    } else if head.starts_with(b"ITSF") {
        Format::Chm
    } else if head.len() >= 68 && matches!(&head[60..68], b"BOOKMOBI" | b"TEXtREAd") {
        Format::Mobi
    } else if head.starts_with(b"PK") && is_epub(path) {
        Format::Epub
    } else {
        Format::Unknown
    }
}

fn is_epub(path: &Path) -> bool {
    let Ok(file) = File::open(path) else { return false };
    let Ok(mut z) = zip::ZipArchive::new(file) else {
        return false;
    };
    let Ok(entry) = z.by_name("mimetype") else { return false };
    let mut s = String::new();
    entry.take(64).read_to_string(&mut s).is_ok() && s.trim() == "application/epub+zip"
}

fn clean(s: Option<String>) -> Option<String> {
    s.map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

fn clean_isbn(raw: &str) -> Option<String> {
    let digits: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == 'X' || *c == 'x')
        .collect();
    matches!(digits.len(), 10 | 13).then_some(digits)
}

fn year_of(s: &str) -> Option<i32> {
    let y: i32 = s.trim().get(..4)?.parse().ok()?;
    (1000..=2100).contains(&y).then_some(y)
}

/// Runs a parser that may panic; a panic becomes an `Err`.
fn guarded<T>(f: impl FnOnce() -> Result<T, String> + std::panic::UnwindSafe) -> Result<T, String> {
    match std::panic::catch_unwind(f) {
        Ok(r) => r,
        Err(_) => Err("trình đọc bị lỗi khi gặp file hỏng".to_string()),
    }
}

// ---------------------------------------------------------------- EPUB

fn read_zip_text(z: &mut zip::ZipArchive<File>, name: &str) -> Result<String, String> {
    let entry = z.by_name(name).map_err(|e| format!("thiếu {name}: {e}"))?;
    let mut s = String::new();
    entry
        .take(2_000_000)
        .read_to_string(&mut s)
        .map_err(|e| format!("đọc {name}: {e}"))?;
    Ok(s)
}

pub fn read_epub(path: &Path) -> Result<BookMeta, String> {
    let path = path.to_path_buf();
    guarded(move || {
        let file = File::open(&path).map_err(|e| e.to_string())?;
        let mut z = zip::ZipArchive::new(file).map_err(|e| format!("không phải zip: {e}"))?;
        let container = read_zip_text(&mut z, "META-INF/container.xml")?;
        let doc = roxmltree::Document::parse(&container).map_err(|e| format!("container.xml: {e}"))?;
        let opf_path = doc
            .descendants()
            .find(|n| n.tag_name().name() == "rootfile")
            .and_then(|n| n.attribute("full-path"))
            .ok_or("container.xml không có rootfile")?
            .to_string();
        let opf = read_zip_text(&mut z, &opf_path)?;
        let doc = roxmltree::Document::parse(&opf).map_err(|e| format!("opf: {e}"))?;
        let text = |name: &str| {
            clean(
                doc.descendants()
                    .find(|n| n.is_element() && n.tag_name().name() == name)
                    .and_then(|n| n.text())
                    .map(String::from),
            )
        };
        Ok(BookMeta {
            title: text("title"),
            author: text("creator"),
            subject: text("subject"),
            language: text("language"),
            year: text("date").and_then(|d| year_of(&d)),
            isbn: doc
                .descendants()
                .filter(|n| n.is_element() && n.tag_name().name() == "identifier")
                .filter_map(|n| n.text())
                .find_map(clean_isbn),
            ..Default::default()
        })
    })
}

// ---------------------------------------------------------------- PDF

pub fn read_pdf(path: &Path) -> Result<BookMeta, String> {
    read_pdf_with_limit(path, PDF_MAX_BYTES)
}

/// `read_pdf` with an explicit size limit (tests use a tiny one).
pub fn read_pdf_with_limit(path: &Path, max_bytes: u64) -> Result<BookMeta, String> {
    let path = path.to_path_buf();
    guarded(move || {
        let size = std::fs::metadata(&path).map_err(|e| e.to_string())?.len();
        // lopdf's path loaders read the whole file into memory, so a file within the limit is
        // read once and both the light metadata pass and the full parse work on that buffer
        // (the same readers as `load_metadata`/`load`, hence identical results). A file over the
        // limit never reaches the full parse and keeps the path loader.
        let buffer = if size <= max_bytes {
            Some(std::fs::read(&path).map_err(|e| e.to_string())?)
        } else {
            None
        };
        let md = match &buffer {
            Some(b) => Document::load_metadata_mem(b),
            None => Document::load_metadata(&path),
        }
        .map_err(|e| format!("metadata: {e}"))?;
        let mut meta = BookMeta {
            title: clean(md.title),
            author: clean(md.author),
            subject: clean(md.subject),
            pages: Some(md.page_count),
            ..Default::default()
        };
        if md.encrypted {
            meta.notes.push("encrypted".into());
            return Ok(meta); // page content is unreadable without a password
        }
        let Some(buffer) = buffer else {
            meta.notes.push("too_large".into());
            return Ok(meta);
        };
        let doc = Document::load_mem(&buffer).map_err(|e| format!("load: {e}"))?;
        let Some((&num, &id)) = doc.get_pages().iter().next() else {
            return Ok(meta);
        };
        let chars = doc
            .extract_text(&[num])
            .map(|t| t.chars().filter(|c| !c.is_whitespace()).count())
            .unwrap_or(0);
        let images = doc.get_page_images(id).map(|v| v.len()).unwrap_or(0);
        meta.is_scan = Some(chars < SCAN_TEXT_THRESHOLD && images > 0);
        Ok(meta)
    })
}

/// First-page thumbnail as PNG, by taking the page's largest embedded image. Scanned PDFs are
/// one image per page, which is the case that needs a thumbnail. Pages with only text have no
/// image and need a real renderer (not in v0.3).
pub fn pdf_thumbnail(path: &Path, max_px: u32) -> Result<Vec<u8>, String> {
    let path = path.to_path_buf();
    guarded(move || {
        if std::fs::metadata(&path).map_err(|e| e.to_string())?.len() > PDF_MAX_BYTES {
            return Err("PDF quá lớn để tạo ảnh bìa".into());
        }
        let doc = Document::load(&path).map_err(|e| format!("load: {e}"))?;
        let (_, &id) = doc
            .get_pages()
            .iter()
            .next()
            .map(|(a, b)| (*a, b))
            .ok_or("PDF không có trang")?;
        let images = doc.get_page_images(id).map_err(|e| format!("images: {e}"))?;
        let img = images
            .iter()
            .max_by_key(|i| i.width * i.height)
            .ok_or("trang đầu không có ảnh nhúng")?;
        let filters = img.filters.clone().unwrap_or_default();
        let dynimg = match filters.last().map(String::as_str) {
            Some("DCTDecode") => image::load_from_memory_with_format(img.content, image::ImageFormat::Jpeg)
                .map_err(|e| format!("jpeg: {e}"))?,
            None | Some("FlateDecode") => {
                let raw: Vec<u8> = if filters.is_empty() {
                    img.content.to_vec()
                } else {
                    let stream = doc
                        .get_object(img.id)
                        .and_then(Object::as_stream)
                        .map_err(|e| e.to_string())?;
                    stream.decompressed_content().map_err(|e| format!("flate: {e}"))?
                };
                raw_to_image(
                    &raw,
                    img.width as u32,
                    img.height as u32,
                    img.color_space.as_deref(),
                    img.bits_per_component,
                )?
            }
            Some(other) => return Err(format!("bộ lọc ảnh chưa hỗ trợ: {other}")),
        };
        let thumb = dynimg.thumbnail(max_px, max_px);
        let mut out = std::io::Cursor::new(Vec::new());
        thumb
            .write_to(&mut out, image::ImageFormat::Png)
            .map_err(|e| format!("png: {e}"))?;
        Ok(out.into_inner())
    })
}

fn raw_to_image(raw: &[u8], w: u32, h: u32, cs: Option<&str>, bpc: Option<i64>) -> Result<image::DynamicImage, String> {
    if bpc.unwrap_or(8) != 8 {
        return Err(format!("BitsPerComponent {bpc:?} chưa hỗ trợ"));
    }
    match cs {
        Some("DeviceGray") | None => image::GrayImage::from_raw(w, h, raw.to_vec())
            .map(image::DynamicImage::ImageLuma8)
            .ok_or_else(|| "kích thước dữ liệu không khớp ảnh xám".to_string()),
        Some("DeviceRGB") => image::RgbImage::from_raw(w, h, raw.to_vec())
            .map(image::DynamicImage::ImageRgb8)
            .ok_or_else(|| "kích thước dữ liệu không khớp ảnh RGB".to_string()),
        Some(other) => Err(format!("không gian màu chưa hỗ trợ: {other}")),
    }
}

// ---------------------------------------------------------------- MOBI / AZW3

pub fn read_mobi(path: &Path) -> Result<BookMeta, String> {
    let p = path.to_path_buf();
    guarded(move || {
        let m = mobi::Mobi::from_path(&p).map_err(|e| format!("mobi: {e}"))?;
        let mut meta = BookMeta {
            title: clean(Some(m.title())),
            author: clean(m.author()),
            isbn: m.isbn().and_then(|s| clean_isbn(&s)),
            ..Default::default()
        };
        if !matches!(m.encryption(), mobi::headers::Encryption::No) {
            meta.notes.push("drm".into());
        }
        Ok(meta)
    })
}

/// Reads whatever the container allows. `Ok(None)` means a format we only recognise (DJVU, CHM)
/// or do not know: such files still take part in hashing and name-based classification.
pub fn read_any(path: &Path) -> (Format, Result<Option<BookMeta>, String>) {
    let f = sniff(path);
    let r = match f {
        Format::Epub => read_epub(path).map(Some),
        Format::Pdf => read_pdf(path).map(Some),
        Format::Mobi => read_mobi(path).map(Some),
        Format::Djvu | Format::Chm | Format::Unknown => Ok(None),
    };
    (f, r)
}
