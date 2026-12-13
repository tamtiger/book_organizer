//! Guesses title, author and year from a file name and its folder (docs/05, signal 3).
//! The default order is the user's own naming template `Tên sách - Tác giả (năm).ext`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NameOrder {
    #[default]
    TitleAuthor,
    AuthorTitle,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameHint {
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<i32>,
    /// The parent folder's name, a weak topic hint.
    pub folder: Option<String>,
}

fn strip_ext(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 && name.len() - i <= 6 && name[i + 1..].chars().all(|c| c.is_ascii_alphanumeric()) => {
            &name[..i]
        }
        _ => name,
    }
}

/// Removes a trailing `(n)` (n up to 3 digits) and a trailing `- Copy`.
fn strip_copy(s: &str) -> String {
    let mut s = s.trim().to_string();
    loop {
        let before = s.clone();
        let lower = s.to_lowercase();
        for suf in [" - copy", "- copy", " copy"] {
            if lower.ends_with(suf) {
                s.truncate(s.len() - suf.len());
                break;
            }
        }
        let t = s.trim_end();
        if t.ends_with(')')
            && let Some(open) = t.rfind('(')
        {
            let inner = &t[open + 1..t.len() - 1];
            if (1..=3).contains(&inner.len()) && inner.chars().all(|c| c.is_ascii_digit()) {
                s = t[..open].to_string();
            }
        }
        s = s.trim().to_string();
        if s == before {
            return s;
        }
    }
}

/// A trailing `(2008)` or `[2008]`, returned with the text before it.
fn take_year(s: &str) -> (String, Option<i32>) {
    let t = s.trim_end();
    for (open, close) in [('(', ')'), ('[', ']')] {
        if t.ends_with(close)
            && let Some(i) = t.rfind(open)
        {
            let inner = &t[i + 1..t.len() - 1];
            if inner.len() == 4
                && let Ok(y) = inner.parse::<i32>()
                && (1900..=2100).contains(&y)
            {
                return (t[..i].trim().to_string(), Some(y));
            }
        }
    }
    (t.to_string(), None)
}

fn some(s: &str) -> Option<String> {
    let t = s.trim().trim_matches('-').trim();
    (!t.is_empty()).then(|| t.to_string())
}

pub fn parse(file_name: &str, parent_folder: Option<&str>, order: NameOrder) -> NameHint {
    let stem = strip_copy(strip_ext(file_name));
    let (stem, year) = take_year(&stem);
    let stem = stem.replace('_', " ");
    let (first, second) = match stem.split_once(" - ") {
        Some((a, b)) => (some(a), some(b)),
        None => (some(&stem), None),
    };
    let (title, author) = match (order, second) {
        (_, None) => (first, None),
        (NameOrder::TitleAuthor, Some(b)) => (first, Some(b)),
        (NameOrder::AuthorTitle, Some(b)) => (Some(b), first),
    };
    let folder = parent_folder
        .map(|f| f.trim())
        .filter(|f| f.len() > 1 && !f.ends_with(':') && !f.contains('\\'))
        .map(String::from);
    NameHint {
        title,
        author,
        year,
        folder,
    }
}
