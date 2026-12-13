//! Spike S1: can pure-Rust libraries read what Book Organizer needs?
//! (docs/03-architecture.md, docs/09-formats-and-test-data.md)
//!
//! Read-only by design: every function only opens files for reading.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use lopdf::{Document, Object};

/// Metadata fields the classifier and duplicate detector care about.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct BookMeta {
    pub title: Option<String>,
    pub author: Option<String>,
    pub isbn: Option<String>,
    pub subject: Option<String>,
    pub language: Option<String>,
    /// Free-form findings, e.g. "drm" or "encrypted".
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

/// Detect the container format from magic bytes (extension is only a hint).
pub fn sniff(path: &Path) -> Format {
    let mut head = [0u8; 80];
    let Ok(mut f) = File::open(path) else { return Format::Unknown };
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
    } else if head.starts_with(b"PK") {
        // EPUB is a zip whose first entry is `mimetype`.
        if head.windows(8).any(|w| w == b"mimetype") { Format::Epub } else { Format::Unknown }
    } else {
        Format::Unknown
    }
}

// ---------------------------------------------------------------- EPUB
fn read_zip_text(z: &mut zip::ZipArchive<File>, name: &str) -> Result<String, String> {
    let entry = z.by_name(name).map_err(|e| format!("thiếu {name}: {e}"))?;
    let mut s = String::new();
    entry.take(2_000_000).read_to_string(&mut s).map_err(|e| format!("đọc {name}: {e}"))?;
    Ok(s)
}

fn clean_isbn(raw: &str) -> Option<String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit() || *c == 'X' || *c == 'x').collect();
    matches!(digits.len(), 10 | 13).then_some(digits)
}

pub fn read_epub(path: &Path) -> Result<BookMeta, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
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
        doc.descendants()
            .find(|n| n.tag_name().name() == name && n.is_element())
            .and_then(|n| n.text())
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    };
    let mut meta = BookMeta {
        title: text("title"),
        author: text("creator"),
        subject: text("subject"),
        language: text("language"),
        ..Default::default()
    };
    meta.isbn = doc
        .descendants()
        .filter(|n| n.tag_name().name() == "identifier")
        .filter_map(|n| n.text())
        .find_map(clean_isbn);
    Ok(meta)
}

// ---------------------------------------------------------------- PDF
#[derive(Debug, Default, Clone)]
pub struct PdfInfo {
    pub meta: BookMeta,
    pub pages: u32,
    pub encrypted: bool,
    pub first_page_text_chars: usize,
    pub first_page_images: usize,
    /// Heuristic: no text on page 1 but at least one image.
    pub scan_pdf: bool,
}

/// Page-1 text below this many non-space characters counts as "no text layer".
pub const SCAN_TEXT_THRESHOLD: usize = 20;

pub fn read_pdf(path: &Path) -> Result<PdfInfo, String> {
    let md = Document::load_metadata(path).map_err(|e| format!("metadata: {e}"))?;
    let mut info = PdfInfo { pages: md.page_count, encrypted: md.encrypted, ..Default::default() };
    info.meta.title = md.title.filter(|t| !t.trim().is_empty());
    info.meta.author = md.author.filter(|t| !t.trim().is_empty());
    info.meta.subject = md.subject.filter(|t| !t.trim().is_empty());
    if md.encrypted {
        info.meta.notes.push("encrypted".into());
        return Ok(info); // content is unreadable without a password
    }
    // Full parse is needed to look at page 1 content.
    let doc = Document::load(path).map_err(|e| format!("load: {e}"))?;
    let pages = doc.get_pages();
    let Some((&num, &id)) = pages.iter().next() else { return Ok(info) };
    info.first_page_text_chars = doc
        .extract_text(&[num])
        .map(|t| t.chars().filter(|c| !c.is_whitespace()).count())
        .unwrap_or(0);
    info.first_page_images = doc.get_page_images(id).map(|v| v.len()).unwrap_or(0);
    info.scan_pdf = info.first_page_text_chars < SCAN_TEXT_THRESHOLD && info.first_page_images > 0;
    Ok(info)
}

/// First-page thumbnail as PNG bytes, by extracting the page's largest embedded image.
/// Scanned PDFs are one image per page, so this covers the case that needs thumbnails.
/// Text-only pages have no image and need a real renderer (see docs/spikes/s1-metadata.md).
pub fn pdf_thumbnail(path: &Path, max_px: u32) -> Result<Vec<u8>, String> {
    let doc = Document::load(path).map_err(|e| format!("load: {e}"))?;
    let (_, &id) = doc.get_pages().iter().next().map(|(a, b)| (*a, b)).ok_or("PDF không có trang")?;
    let images = doc.get_page_images(id).map_err(|e| format!("images: {e}"))?;
    let img = images.iter().max_by_key(|i| i.width * i.height).ok_or("trang đầu không có ảnh nhúng")?;
    let filters = img.filters.clone().unwrap_or_default();
    let dynimg = match filters.last().map(String::as_str) {
        Some("DCTDecode") => image::load_from_memory_with_format(img.content, image::ImageFormat::Jpeg)
            .map_err(|e| format!("jpeg: {e}"))?,
        None | Some("FlateDecode") => {
            let raw: Vec<u8> = if filters.is_empty() {
                img.content.to_vec()
            } else {
                let stream = doc.get_object(img.id).and_then(Object::as_stream).map_err(|e| e.to_string())?;
                stream.decompressed_content().map_err(|e| format!("flate: {e}"))?
            };
            raw_to_image(&raw, img.width as u32, img.height as u32, img.color_space.as_deref(), img.bits_per_component)?
        }
        Some(other) => return Err(format!("bộ lọc ảnh chưa hỗ trợ: {other}")),
    };
    let thumb = dynimg.thumbnail(max_px, max_px);
    let mut out = std::io::Cursor::new(Vec::new());
    thumb.write_to(&mut out, image::ImageFormat::Png).map_err(|e| format!("png: {e}"))?;
    Ok(out.into_inner())
}

fn raw_to_image(raw: &[u8], w: u32, h: u32, cs: Option<&str>, bpc: Option<i64>) -> Result<image::DynamicImage, String> {
    if bpc.unwrap_or(8) != 8 {
        return Err(format!("BitsPerComponent {:?} chưa hỗ trợ", bpc));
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
    // The `mobi` crate can panic on malformed files; a library must not take the scan down.
    let p = path.to_path_buf();
    let result = std::panic::catch_unwind(move || mobi::Mobi::from_path(&p));
    let m = match result {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => return Err(format!("mobi: {e}")),
        Err(_) => return Err("mobi: panic khi đọc file".into()),
    };
    let mut meta = BookMeta {
        title: Some(m.title()).filter(|t| !t.trim().is_empty()),
        author: m.author().filter(|t| !t.trim().is_empty()),
        isbn: m.isbn().and_then(|s| clean_isbn(&s)),
        language: Some(format!("{:?}", m.language())),
        ..Default::default()
    };
    if !matches!(m.encryption(), mobi::headers::Encryption::No) {
        meta.notes.push("drm".into());
    }
    Ok(meta)
}
