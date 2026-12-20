use super::*;

pub(super) const RESERVED: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2",
    "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Whether `name` is a legal single Windows path component (file or folder name).
pub fn valid_component(name: &str) -> bool {
    if name.is_empty() || name.chars().count() > MAX_COMPONENT_CHARS || name.ends_with('.') || name.ends_with(' ') {
        return false;
    }
    if name.chars().any(|c| c.is_control() || "<>:\"/\\|?*".contains(c)) {
        return false;
    }
    let stem = name.split('.').next().unwrap_or("").trim_end().to_lowercase();
    !RESERVED.contains(&stem.as_str())
}

/// Turns arbitrary text (a topic name) into a safe folder name; never empty.
pub fn sanitize_component(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let mut s = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    if s.is_empty() {
        s = "_".into();
    }
    if RESERVED.contains(&s.split('.').next().unwrap_or("").trim_end().to_lowercase().as_str()) {
        s.insert(0, '_');
    }
    s.chars().take(MAX_COMPONENT_CHARS).collect()
}

/// Validates `to` and returns it rebuilt from its components (single `\` separators, no `.`),
/// so what is checked is exactly what is used. Only drive and UNC prefixes are accepted.
/// `max_chars` is the longest path allowed: normally [`MAX_PATH_CHARS`], but a rename may keep a
/// path that is already longer as long as it does not grow.
pub(super) fn check_destination_max(to: &str, max_chars: usize) -> std::result::Result<String, MoveBlock> {
    use std::path::Prefix;
    let p = Path::new(to);
    if !p.is_absolute() {
        return Err(MoveBlock::BadPath);
    }
    let mut out = String::new();
    let mut names = 0;
    for c in p.components() {
        match c {
            Component::Prefix(pf) => match pf.kind() {
                Prefix::Disk(_) | Prefix::UNC(..) => out.push_str(&pf.as_os_str().to_string_lossy()),
                _ => return Err(MoveBlock::BadPath),
            },
            Component::RootDir => out.push('\\'),
            Component::Normal(n) => {
                let n = n.to_string_lossy();
                if !valid_component(&n) {
                    return Err(MoveBlock::BadName);
                }
                if !out.ends_with('\\') {
                    out.push('\\');
                }
                out.push_str(&n);
                names += 1;
            }
            _ => return Err(MoveBlock::BadPath),
        }
    }
    if names == 0 || !p.has_root() {
        return Err(MoveBlock::BadPath);
    }
    if out.chars().count() > max_chars {
        return Err(MoveBlock::PathTooLong);
    }
    Ok(out)
}

/// Trailing separators removed and `/` turned into `\`; for folders compared or stored as roots.
pub fn normalize_dir(p: &str) -> String {
    p.trim().replace('/', "\\").trim_end_matches('\\').to_string()
}

pub(super) fn with_suffix(to: &str, n: u32) -> String {
    let p = Path::new(to);
    let stem = p
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = p
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let name = format!("{stem} ({n}){ext}");
    p.with_file_name(name).to_string_lossy().into_owned()
}

/// `parent` + `name`: a parent that already ends in a separator (a drive root `D:\`) is not given a
/// second one.
pub fn child_path(parent: &str, name: &str) -> String {
    if parent.ends_with(['\\', '/']) {
        format!("{parent}{name}")
    } else {
        format!("{parent}\\{name}")
    }
}

/// Comparison key of a path: NFC and lowercase, so names that look identical collide (NTFS
/// itself folds case but not Unicode normalization forms).
pub(super) fn key(path: &str) -> String {
    path.nfc().collect::<String>().to_lowercase()
}

pub(super) fn dest_volume(to: &str) -> Option<u32> {
    let mut dir = Path::new(to).parent();
    while let Some(d) = dir {
        if let Ok(id) = file_identity(d) {
            return Some(id.volume);
        }
        dir = d.parent();
    }
    None
}
