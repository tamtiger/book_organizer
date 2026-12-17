use std::io::Write;
use std::path::{Path, PathBuf};

use s1_metadata::*;

// ---- synthetic file builders (mirror tools/fixtures/generate.py) ----------------------

fn pdf(objects: &[Vec<u8>], info: Option<(&str, &str)>) -> Vec<u8> {
    let mut objs: Vec<Vec<u8>> = objects.to_vec();
    let mut trailer_info = String::new();
    if let Some((title, author)) = info {
        objs.push(format!("<< /Title ({title}) /Author ({author}) >>").into_bytes());
        trailer_info = format!(" /Info {} 0 R", objs.len());
    }
    let mut buf = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![];
    for (i, body) in objs.iter().enumerate() {
        offsets.push(buf.len());
        buf.extend(format!("{} 0 obj\n", i + 1).bytes());
        buf.extend(body);
        buf.extend(b"\nendobj\n");
    }
    let xref = buf.len();
    buf.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).bytes());
    for off in offsets {
        buf.extend(format!("{off:010} 00000 n \n").bytes());
    }
    buf.extend(format!("trailer\n<< /Size {} /Root 1 0 R{trailer_info} >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).bytes());
    buf
}

fn stream(dict: &str, data: &[u8]) -> Vec<u8> {
    let mut v = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
    v.extend(data);
    v.extend(b"\nendstream");
    v
}

fn text_pdf(title: &str, author: &str, body: &str) -> Vec<u8> {
    let content = format!("BT /F1 12 Tf 72 720 Td ({body}) Tj ET");
    pdf(
        &[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_vec(),
            stream("", content.as_bytes()),
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
        ],
        Some((title, author)),
    )
}

fn scan_pdf(w: u32, h: u32, gray: &[u8]) -> Vec<u8> {
    pdf(
        &[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /XObject << /Im0 5 0 R >> >> >>".to_vec(),
            stream("", b"q 595 0 0 842 0 0 cm /Im0 Do Q"),
            stream(&format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceGray /BitsPerComponent 8"), gray),
        ],
        None,
    )
}

fn epub(title: &str, author: &str, isbn_id: &str) -> Vec<u8> {
    let opf = format!(
        r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>{title}</dc:title><dc:creator>{author}</dc:creator><dc:identifier id="id">{isbn_id}</dc:identifier><dc:language>vi</dc:language><dc:subject>Lập trình</dc:subject></metadata></package>"#
    );
    let container = r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;
    let mut cur = std::io::Cursor::new(vec![]);
    {
        let mut z = zip::ZipWriter::new(&mut cur);
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        z.start_file("mimetype", stored).unwrap();
        z.write_all(b"application/epub+zip").unwrap();
        let deflated = zip::write::SimpleFileOptions::default();
        z.start_file("META-INF/container.xml", deflated).unwrap();
        z.write_all(container.as_bytes()).unwrap();
        z.start_file("OEBPS/content.opf", deflated).unwrap();
        z.write_all(opf.as_bytes()).unwrap();
        z.finish().unwrap();
    }
    cur.into_inner()
}

fn put(dir: &tempfile::TempDir, name: &str, data: &[u8]) -> PathBuf {
    let p = dir.path().join(name);
    std::fs::write(&p, data).unwrap();
    p
}

// ---- tests ----------------------------------------------------------------------------

#[test]
fn epub_metadata_including_isbn_and_vietnamese_subject() {
    let d = tempfile::tempdir().unwrap();
    let p = put(&d, "a.epub", &epub("Lập trình Rust", "Nguyễn Văn A", "urn:isbn:978-0-201-63361-0"));
    assert_eq!(sniff(&p), Format::Epub);
    let m = read_epub(&p).unwrap();
    assert_eq!(m.title.as_deref(), Some("Lập trình Rust"));
    assert_eq!(m.author.as_deref(), Some("Nguyễn Văn A"));
    assert_eq!(m.isbn.as_deref(), Some("9780201633610"));
    assert_eq!(m.subject.as_deref(), Some("Lập trình"));
    assert_eq!(m.language.as_deref(), Some("vi"));
}

#[test]
fn epub_without_isbn_and_broken_zip_do_not_panic() {
    let d = tempfile::tempdir().unwrap();
    let p = put(&d, "b.epub", &epub("T", "A", "some-uuid-not-an-isbn"));
    assert_eq!(read_epub(&p).unwrap().isbn, None);
    let bad = put(&d, "c.epub", b"PK\x03\x04 not really a zip");
    assert!(read_epub(&bad).is_err());
}

#[test]
fn pdf_with_text_is_not_a_scan_and_has_info_metadata() {
    let d = tempfile::tempdir().unwrap();
    let p = put(&d, "t.pdf", &text_pdf("Clean Code", "Robert C. Martin", "This page has a real text layer with many words"));
    assert_eq!(sniff(&p), Format::Pdf);
    let info = read_pdf(&p).unwrap();
    assert_eq!(info.meta.title.as_deref(), Some("Clean Code"));
    assert_eq!(info.meta.author.as_deref(), Some("Robert C. Martin"));
    assert_eq!(info.pages, 1);
    assert!(info.first_page_text_chars >= SCAN_TEXT_THRESHOLD, "{info:?}");
    assert!(!info.scan_pdf);
}

#[test]
fn image_only_pdf_is_flagged_as_scan() {
    let d = tempfile::tempdir().unwrap();
    let p = put(&d, "s.pdf", &scan_pdf(8, 8, &[0x80; 64]));
    let info = read_pdf(&p).unwrap();
    assert_eq!(info.first_page_text_chars, 0);
    assert_eq!(info.first_page_images, 1);
    assert!(info.scan_pdf);
    assert_eq!(info.meta.title, None);
}

#[test]
fn scan_pdf_thumbnail_is_a_png_within_the_size_limit() {
    let d = tempfile::tempdir().unwrap();
    let gray: Vec<u8> = (0..64u32 * 48).map(|i| (i % 251) as u8).collect();
    let p = put(&d, "s.pdf", &scan_pdf(64, 48, &gray));
    let png = pdf_thumbnail(&p, 32).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let img = image::load_from_memory(&png).unwrap();
    assert!(img.width() <= 32 && img.height() <= 32 && img.width() > 0);
}

#[test]
fn thumbnail_reports_clear_errors_for_text_pdf_and_unsupported_filters() {
    let d = tempfile::tempdir().unwrap();
    let p = put(&d, "t.pdf", &text_pdf("T", "A", "words words words words words words"));
    assert!(pdf_thumbnail(&p, 64).unwrap_err().contains("không có ảnh"));
    let ccitt = pdf(
        &[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /XObject << /Im0 5 0 R >> >> >>".to_vec(),
            stream("", b"q Q"),
            stream("/Type /XObject /Subtype /Image /Width 8 /Height 8 /ColorSpace /DeviceGray /BitsPerComponent 1 /Filter /CCITTFaxDecode", &[0; 8]),
        ],
        None,
    );
    let c = put(&d, "c.pdf", &ccitt);
    assert!(pdf_thumbnail(&c, 64).unwrap_err().contains("CCITTFaxDecode"));
}

#[test]
fn garbage_and_missing_files_return_errors_not_panics() {
    let d = tempfile::tempdir().unwrap();
    let junk = put(&d, "j.pdf", b"%PDF-1.4 this is not a pdf at all");
    assert!(read_pdf(&junk).is_err() || !read_pdf(&junk).unwrap().scan_pdf);
    assert!(read_pdf(Path::new("does-not-exist.pdf")).is_err());
    let junk_mobi = put(&d, "j.mobi", &[0u8; 200]);
    assert!(read_mobi(&junk_mobi).is_err());
    assert_eq!(sniff(Path::new("does-not-exist")), Format::Unknown);
}

#[test]
fn sniff_recognises_djvu_chm_and_mobi_magic() {
    let d = tempfile::tempdir().unwrap();
    let mut djvu = b"AT&TFORM\0\0\0\x10DJVU".to_vec();
    djvu.extend([0u8; 20]);
    assert_eq!(sniff(&put(&d, "a.djvu", &djvu)), Format::Djvu);
    let mut chm = b"ITSF".to_vec();
    chm.extend([0u8; 60]);
    assert_eq!(sniff(&put(&d, "a.chm", &chm)), Format::Chm);
    let mut mobi = vec![0u8; 60];
    mobi.extend(b"BOOKMOBI");
    mobi.extend([0u8; 20]);
    assert_eq!(sniff(&put(&d, "a.mobi", &mobi)), Format::Mobi);
}
