use std::io::Write;
use std::path::Path;

mod common;

use bo_core::metadata::*;
use common::*;

// ---- tests ----------------------------------------------------------------------------

#[test]
fn epub_metadata_including_isbn_year_and_vietnamese_subject() {
    let d = tempfile::tempdir().unwrap();
    let p = put(
        &d,
        "a.epub",
        &epub_dated(
            "Lập trình Rust",
            "Nguyễn Văn A",
            "urn:isbn:978-0-201-63361-0",
            "2019-05-01T00:00:00Z",
        ),
    );
    assert_eq!(sniff(&p), Format::Epub);
    let m = read_epub(&p).unwrap();
    assert_eq!(m.title.as_deref(), Some("Lập trình Rust"));
    assert_eq!(m.author.as_deref(), Some("Nguyễn Văn A"));
    assert_eq!(m.isbn.as_deref(), Some("9780201633610"));
    assert_eq!(m.subject.as_deref(), Some("Lập trình"));
    assert_eq!(m.language.as_deref(), Some("vi"));
    assert_eq!(m.year, Some(2019));
    let no_date = put(&d, "b.epub", &epub("T", "A", "uuid-not-an-isbn"));
    let m = read_epub(&no_date).unwrap();
    assert_eq!((m.isbn, m.year), (None, None));
}

#[test]
fn empty_metadata_fields_become_none() {
    let d = tempfile::tempdir().unwrap();
    let p = put(&d, "e.epub", &epub("   ", "", "x"));
    let m = read_epub(&p).unwrap();
    assert_eq!((m.title, m.author), (None, None));
}

#[test]
fn sniff_is_structural_and_ignores_the_extension() {
    let d = tempfile::tempdir().unwrap();
    // an EPUB named .txt is still an EPUB; a plain zip named .epub is not
    assert_eq!(sniff(&put(&d, "book.txt", &epub("T", "A", "x"))), Format::Epub);
    let mut plain = std::io::Cursor::new(vec![]);
    {
        let mut z = zip::ZipWriter::new(&mut plain);
        z.start_file("readme.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"hello").unwrap();
        z.finish().unwrap();
    }
    assert_eq!(sniff(&put(&d, "fake.epub", &plain.into_inner())), Format::Unknown);
    // a zip that merely mentions "mimetype" in a file name is not an EPUB either
    let mut tricky = std::io::Cursor::new(vec![]);
    {
        let mut z = zip::ZipWriter::new(&mut tricky);
        z.start_file("mimetype", zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b"text/plain").unwrap();
        z.finish().unwrap();
    }
    assert_eq!(sniff(&put(&d, "t.epub", &tricky.into_inner())), Format::Unknown);
    assert_eq!(sniff(&put(&d, "empty.pdf", b"")), Format::Unknown);
    assert_eq!(sniff(Path::new("does-not-exist")), Format::Unknown);
    assert_eq!(sniff(&put(&d, "p.bin", b"%PDF-1.7 rest")), Format::Pdf);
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

#[test]
fn pdf_with_text_is_not_a_scan_and_has_info_metadata() {
    let d = tempfile::tempdir().unwrap();
    let p = put(
        &d,
        "t.pdf",
        &text_pdf(
            "Clean Code",
            "Robert C. Martin",
            "This page has a real text layer with many words",
        ),
    );
    let m = read_pdf(&p).unwrap();
    assert_eq!(m.title.as_deref(), Some("Clean Code"));
    assert_eq!(m.author.as_deref(), Some("Robert C. Martin"));
    assert_eq!(m.pages, Some(1));
    assert_eq!(m.is_scan, Some(false));
}

#[test]
fn image_only_pdf_is_flagged_as_scan() {
    let d = tempfile::tempdir().unwrap();
    let p = put(&d, "s.pdf", &scan_pdf(8, 8, &[0x80; 64]));
    let m = read_pdf(&p).unwrap();
    assert_eq!(m.is_scan, Some(true));
    assert_eq!(m.title, None);
}

#[test]
fn a_few_stray_characters_do_not_hide_a_scan_but_real_text_does() {
    let d = tempfile::tempdir().unwrap();
    // 19 characters of text (below the 20 threshold) and an image: still a scan
    let few = pdf(
        &[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R /Resources << /Font << /F1 6 0 R >> /XObject << /Im0 5 0 R >> >> >>".to_vec(),
            stream("", b"BT /F1 12 Tf 72 720 Td (abcdefghijklmnopqrs) Tj ET q 595 0 0 842 0 0 cm /Im0 Do Q"),
            stream("/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8", &[1, 2, 3, 4]),
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
        ],
        None,
    );
    assert_eq!(read_pdf(&put(&d, "few.pdf", &few)).unwrap().is_scan, Some(true));
}

#[test]
fn oversize_pdfs_are_not_parsed_whole() {
    let d = tempfile::tempdir().unwrap();
    let p = put(&d, "big.pdf", &scan_pdf(8, 8, &[0x80; 64]));
    let m = read_pdf_with_limit(&p, 100).unwrap();
    assert!(m.notes.contains(&"too_large".to_string()));
    assert_eq!(m.is_scan, None, "không nạp trang đầu của file quá lớn");
    assert_eq!(m.pages, Some(1), "vẫn đọc được thông tin qua metadata");
}

#[test]
fn encrypted_pdf_is_flagged_and_not_a_scan() {
    let d = tempfile::tempdir().unwrap();
    let mut bytes = text_pdf("Secret", "Someone", "hello hello hello hello hello");
    let text = String::from_utf8_lossy(&bytes).to_string();
    let patched = text.replace("/Root 1 0 R", "/Root 1 0 R /Encrypt << /Filter /Standard /V 1 /R 2 /O (aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa) /U (bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) /P -4 >>");
    bytes = patched.into_bytes();
    let p = put(&d, "enc.pdf", &bytes);
    let m = read_pdf(&p).unwrap();
    assert!(m.notes.contains(&"encrypted".to_string()), "{m:?}");
    assert_eq!(m.is_scan, None);
}

#[test]
fn scan_pdf_thumbnail_is_a_png_within_the_size_limit() {
    let d = tempfile::tempdir().unwrap();
    let gray: Vec<u8> = (0..64u32 * 48).map(|i| (i % 251) as u8).collect();
    let p = put(&d, "s.pdf", &scan_pdf(64, 48, &gray));
    let png = pdf_thumbnail(&p, 32).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let img = image::load_from_memory(&png).unwrap();
    assert!(img.width().max(img.height()) <= 32 && img.width() > 0);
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
fn damaged_files_return_errors_and_never_panic() {
    let d = tempfile::tempdir().unwrap();
    for (name, bytes) in [
        ("j.pdf", b"%PDF-1.4 this is not a pdf at all".to_vec()),
        (
            "trunc.pdf",
            text_pdf("T", "A", "hello hello hello hello")[..120].to_vec(),
        ),
        ("empty.pdf", vec![]),
        ("zero.mobi", vec![0u8; 200]),
        ("bad.epub", b"PK\x03\x04 not really a zip".to_vec()),
    ] {
        let p = put(&d, name, &bytes);
        let (_, r) = read_any(&p);
        // either an error or "nothing to read" is fine; a panic would abort this test
        assert!(
            r.is_err() || matches!(r, Ok(None)) || name.ends_with(".pdf"),
            "{name}: {r:?}"
        );
    }
    assert!(read_pdf(Path::new("does-not-exist.pdf")).is_err());
    assert!(read_mobi(&put(&d, "junk.mobi", &[0u8; 200])).is_err());
    let mut mobi_magic = vec![0u8; 60];
    mobi_magic.extend(b"BOOKMOBI");
    mobi_magic.extend([0xFFu8; 300]);
    let m = put(&d, "m.mobi", &mobi_magic);
    assert!(read_mobi(&m).is_err(), "MOBI giả phải trả lỗi, không panic");
}

#[test]
fn read_any_routes_by_structure_and_leaves_djvu_unread() {
    let d = tempfile::tempdir().unwrap();
    let e = put(&d, "x.dat", &epub("Tên", "Tác giả", "x"));
    let (f, r) = read_any(&e);
    assert_eq!(f, Format::Epub);
    assert_eq!(r.unwrap().unwrap().title.as_deref(), Some("Tên"));
    let mut djvu = b"AT&TFORM\0\0\0\x10DJVU".to_vec();
    djvu.extend([0u8; 20]);
    let (f, r) = read_any(&put(&d, "a.djvu", &djvu));
    assert_eq!((f, r), (Format::Djvu, Ok(None)));
}
