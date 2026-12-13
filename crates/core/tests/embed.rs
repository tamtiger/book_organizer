use bo_core::embed::*;

fn e(t: &str) -> SparseVec {
    embed(t)
}

#[test]
fn vectors_are_deterministic_sorted_and_unit_length() {
    let a = e("Lập trình Rust cơ bản");
    assert_eq!(a, e("Lập trình Rust cơ bản"));
    assert!(a.idx.windows(2).all(|w| w[0] < w[1]));
    let n: f32 = a.val.iter().map(|x| x * x).sum();
    assert!((n - 1.0).abs() < 1e-4, "{n}");
    assert!((cosine(&a, &a) - 1.0).abs() < 1e-4);
}

#[test]
fn diacritics_case_and_noise_words_do_not_matter() {
    let a = e("Đắc nhân tâm");
    let b = e("DAC NHAN TAM");
    assert!(cosine(&a, &b) > 0.99, "{}", cosine(&a, &b));
    assert!(
        e("the and of").is_empty() && e("").is_empty() && e("2019 123").is_empty(),
        "chỉ từ vô nghĩa thì không có vector"
    );
}

#[test]
fn related_titles_are_closer_than_unrelated_ones() {
    let rust = e("Lập trình Rust nâng cao");
    let rust2 = e("Rust lập trình hệ thống");
    let cook = e("Nấu ăn gia đình món Việt");
    assert!(cosine(&rust, &rust2) > 0.3, "{}", cosine(&rust, &rust2));
    assert!(cosine(&rust, &cook) < 0.1, "{}", cosine(&rust, &cook));
    // character n-grams catch shared stems across word forms
    assert!(cosine(&e("programming"), &e("programmer")) > 0.2);
}

#[test]
fn text_of_prefers_title_then_file_name_and_weights_subject() {
    assert_eq!(text_of(Some("Clean Code"), None, "file"), "Clean Code");
    assert_eq!(text_of(None, None, "file name"), "file name");
    assert_eq!(
        text_of(Some("  "), Some(" Lập trình "), "stem"),
        "stem Lập trình Lập trình"
    );
}

#[test]
fn centroid_similarity_matches_the_explicit_mean_and_leave_one_out() {
    let docs = ["lập trình rust", "lập trình python", "lập trình java cơ bản"];
    let vs: Vec<SparseVec> = docs.iter().map(|d| e(d)).collect();
    let mut c = Centroid::default();
    for v in &vs {
        c.add(v);
    }
    assert_eq!(c.n, 3);
    let refs: Vec<&SparseVec> = vs.iter().collect();
    let m = mean(&refs);
    let q = e("lập trình go");
    assert!((c.similarity(&q) - cosine(&m, &q)).abs() < 1e-4);
    // leave-one-out equals the centroid built without that member
    let (sim, n) = c.similarity_without(&vs[0]);
    let mut c2 = Centroid::default();
    c2.add(&vs[1]);
    c2.add(&vs[2]);
    assert_eq!(n, 2);
    assert!(
        (sim - c2.similarity(&vs[0])).abs() < 1e-4,
        "{sim} vs {}",
        c2.similarity(&vs[0])
    );
    // an empty centroid never divides by zero
    assert_eq!(Centroid::default().similarity(&q), 0.0);
    let mut one = Centroid::default();
    one.add(&q);
    assert_eq!(one.similarity_without(&q), (0.0, 0));
}
