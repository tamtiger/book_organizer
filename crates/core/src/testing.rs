//! A stand-in [`Recycler`] that moves files into a private folder instead of the Windows
//! Recycle Bin. For tests and demos only; production uses `recycle::WinRecycler`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::executor::{BinEntry, BinWindow, Recycler, RestoreError, unix_secs};

pub struct DirRecycler {
    dir: PathBuf,
    /// (original path, size, stored copy, deletion time in Unix seconds)
    entries: Mutex<Vec<(String, u64, PathBuf, u64)>>,
}

impl DirRecycler {
    pub fn new(dir: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&dir)?;
        Ok(DirRecycler {
            dir,
            entries: Mutex::new(Vec::new()),
        })
    }
}

impl DirRecycler {
    /// Recycles `path` as if it had been deleted at `deleted_at` (Unix seconds), e.g. by someone
    /// else at another time.
    pub fn recycle_at(&self, path: &Path, deleted_at: u64) -> io::Result<()> {
        let size = fs::metadata(path)?.len();
        let mut e = self.entries.lock().unwrap();
        let dest = self.dir.join(format!("R{}", e.len()));
        fs::rename(path, &dest)?;
        e.push((path.to_string_lossy().into_owned(), size, dest, deleted_at));
        Ok(())
    }
}

impl Recycler for DirRecycler {
    fn recycle(&self, path: &Path) -> io::Result<()> {
        self.recycle_at(path, unix_secs())
    }

    fn locate(&self, original_path: &str, size: u64) -> Option<BinEntry> {
        self.locate_in(original_path, size, None)
    }

    fn locate_in(&self, original_path: &str, size: u64, window: Option<BinWindow>) -> Option<BinEntry> {
        self.entries
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|(o, s, d, t)| {
                o == original_path && *s == size && d.exists() && window.is_none_or(|w| w.contains(*t))
            })
            .map(|(o, s, d, _)| BinEntry {
                original_path: o.clone(),
                size: *s,
                data_path: d.clone(),
                info_path: None,
            })
    }

    fn restore(&self, entry: &BinEntry, to: &Path) -> Result<(), RestoreError> {
        if to.exists() {
            return Err(RestoreError::Occupied);
        }
        fs::rename(&entry.data_path, to).map_err(|e| RestoreError::Io(e.to_string()))
    }
}

/// Lets the service index test files of any common extension (`bin`, `txt`, `docx` besides the
/// book formats), since the default scan filter only keeps book formats.
pub fn with_test_extensions(svc: crate::service::Service) -> crate::service::Service {
    let mut s = svc.settings().expect("settings");
    s.scan_extensions
        .extend(["bin", "txt", "docx"].iter().map(|e| e.to_string()));
    svc.save_settings(&s).expect("save settings");
    svc
}
