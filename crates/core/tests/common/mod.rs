#![allow(dead_code)] // shared by several test crates; each uses a subset
use std::io::Write;
use std::path::PathBuf;

// ---- synthetic file builders (mirror tools/fixtures/generate.py) ----------------------

pub fn pdf(objects: &[Vec<u8>], info: Option<(&str, &str)>) -> Vec<u8> {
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
    buf.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R{trailer_info} >>\nstartxref\n{xref}\n%%EOF\n",
            objs.len() + 1
        )
        .bytes(),
    );
    buf
}

pub fn stream(dict: &str, data: &[u8]) -> Vec<u8> {
    let mut v = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
    v.extend(data);
    v.extend(b"\nendstream");
    v
}

pub fn text_pdf(title: &str, author: &str, body: &str) -> Vec<u8> {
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

pub fn scan_pdf(w: u32, h: u32, gray: &[u8]) -> Vec<u8> {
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

pub fn epub(title: &str, author: &str, isbn_id: &str) -> Vec<u8> {
    epub_dated(title, author, isbn_id, "")
}

pub fn epub_dated(title: &str, author: &str, isbn_id: &str, date: &str) -> Vec<u8> {
    epub_full(title, author, isbn_id, date, "Lập trình")
}

/// `subject` empty means no `dc:subject` element.
pub fn epub_full(title: &str, author: &str, isbn_id: &str, date: &str, subject: &str) -> Vec<u8> {
    let subject_tag = if subject.is_empty() {
        String::new()
    } else {
        format!("<dc:subject>{subject}</dc:subject>")
    };
    let date_tag = if date.is_empty() {
        String::new()
    } else {
        format!("<dc:date>{date}</dc:date>")
    };
    let opf = format!(
        r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>{title}</dc:title><dc:creator>{author}</dc:creator><dc:identifier id="id">{isbn_id}</dc:identifier><dc:language>vi</dc:language>{subject_tag}{date_tag}</metadata></package>"#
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

pub fn put(dir: &tempfile::TempDir, name: &str, data: &[u8]) -> PathBuf {
    let p = dir.path().join(name);
    std::fs::write(&p, data).unwrap();
    p
}
