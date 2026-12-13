use bo_core::namehint::{NameHint, NameOrder, parse};

fn p(name: &str) -> NameHint {
    parse(name, Some("Lập trình"), NameOrder::TitleAuthor)
}

#[test]
fn default_pattern_is_title_dash_author_with_year() {
    let h = p("Clean Code - Robert C. Martin (2008).pdf");
    assert_eq!(h.title.as_deref(), Some("Clean Code"));
    assert_eq!(h.author.as_deref(), Some("Robert C. Martin"));
    assert_eq!(h.year, Some(2008));
    assert_eq!(h.folder.as_deref(), Some("Lập trình"));
}

#[test]
fn author_title_order_swaps_the_two_parts() {
    let h = parse("Robert C. Martin - Clean Code.pdf", None, NameOrder::AuthorTitle);
    assert_eq!(
        (h.title.as_deref(), h.author.as_deref()),
        (Some("Clean Code"), Some("Robert C. Martin"))
    );
}

#[test]
fn a_name_without_dash_is_only_a_title() {
    let h = p("Đắc nhân tâm.pdf");
    assert_eq!(
        (h.title.as_deref(), h.author, h.year),
        (Some("Đắc nhân tâm"), None, None)
    );
    // a hyphen inside a word is not a separator
    assert_eq!(p("Spider-Man.epub").title.as_deref(), Some("Spider-Man"));
}

#[test]
fn copy_suffixes_and_underscores_are_cleaned_and_years_only_in_range() {
    assert_eq!(p("Clean_Code_(1).pdf").title.as_deref(), Some("Clean Code"));
    assert_eq!(p("Clean Code - Copy.pdf").title.as_deref(), Some("Clean Code"));
    assert_eq!(p("Clean Code (12345).pdf").year, None);
    assert_eq!(p("Clean Code [2019].pdf").year, Some(2019));
    assert_eq!(p("Clean Code (1850).pdf").year, None);
}

#[test]
fn folder_hint_ignores_drive_roots_and_empty_names() {
    assert_eq!(parse("a.pdf", Some("D:"), NameOrder::default()).folder, None);
    assert_eq!(parse("a.pdf", None, NameOrder::default()).folder, None);
    assert_eq!(parse("a.pdf", Some(""), NameOrder::default()).folder, None);
}

#[test]
fn degenerate_names_do_not_panic() {
    for n in [
        "",
        ".pdf",
        " - .pdf",
        "-.pdf",
        "( ).pdf",
        "A - B - C.pdf",
        "tên rất dài ".repeat(50).as_str(),
    ] {
        let _ = p(n);
    }
    let h = p("A - B - C.pdf");
    assert_eq!((h.title.as_deref(), h.author.as_deref()), (Some("A"), Some("B - C")));
}
