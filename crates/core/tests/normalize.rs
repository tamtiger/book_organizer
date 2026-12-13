use bo_core::normalize::normalize_name;

fn key(s: &str) -> String {
    normalize_name(s).key
}

#[test]
fn strips_diacritics_case_extension_and_separators() {
    assert_eq!(key("Đắc Nhân Tâm.pdf"), "dac nhan tam");
    assert_eq!(key("dac_nhan-TAM.EPUB"), "dac nhan tam");
    // NFD and NFC spellings of the same Vietnamese name agree
    let nfd = "Đa\u{0306}\u{0301}c Nhân Tâm.pdf";
    assert_eq!(key(nfd), "dac nhan tam");
}

#[test]
fn name_order_does_not_change_the_key_but_tokens_keep_order() {
    assert_eq!(
        key("Clean Code - Robert Martin.pdf"),
        key("Robert Martin - Clean Code.pdf")
    );
    assert_eq!(normalize_name("b a.pdf").tokens, vec!["b", "a"]);
}

#[test]
fn copy_suffixes_and_junk_words_are_removed() {
    for n in [
        "Clean Code (1).pdf",
        "Clean Code (12).pdf",
        "Clean Code - Copy.pdf",
        "Clean Code - Copy (2).pdf",
        "Copy of Clean Code.pdf",
        "Clean Code final.pdf",
        "Clean Code bản sao.pdf",
    ] {
        assert_eq!(key(n), "clean code", "{n}");
    }
}

#[test]
fn version_tokens_are_kept_apart_from_the_base_name() {
    let n = normalize_name("Clean Code 2nd Edition (2019).pdf");
    assert_eq!(n.key, "clean code");
    assert_eq!(n.version_tokens, vec!["e2", "y2019"]);
    assert_eq!(normalize_name("Algorithms v2.pdf").version_tokens, vec!["v2"]);
    assert_eq!(normalize_name("Linear Algebra vol 3.pdf").version_tokens, vec!["vol3"]);
    assert_eq!(normalize_name("Giải tích tập 2.pdf").version_tokens, vec!["vol2"]);
    assert_eq!(normalize_name("Kinh tế học ed. 4.pdf").version_tokens, vec!["e4"]);
    assert_eq!(normalize_name("Kinh tế học lần 3.pdf").version_tokens, vec!["e3"]);
    assert_eq!(normalize_name("Clean Code.pdf").version_tokens, Vec::<String>::new());
    // a non-year number stays part of the name
    assert_eq!(key("Catch 22.pdf"), "22 catch");
    assert_eq!(key("Book 1999999.pdf"), "1999999 book");
}

#[test]
fn names_differing_only_in_version_share_a_key() {
    assert_eq!(key("Clean Code 2008.pdf"), key("Clean Code 2019.pdf"));
    assert_ne!(
        normalize_name("Clean Code 2008.pdf").version_tokens,
        normalize_name("Clean Code 2019.pdf").version_tokens
    );
}

#[test]
fn a_name_without_a_known_extension_is_kept_whole() {
    assert_eq!(key("README"), "readme");
    assert_eq!(key("a.b.c.pdf"), "a b c");
    assert_eq!(key("Dr. Strange"), "dr strange");
}
