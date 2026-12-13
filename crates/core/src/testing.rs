//! A stand-in [`Recycler`] that moves files into a private folder instead of the Windows
//! Recycle Bin. For tests and demos only; production uses `recycle::WinRecycler`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::executor::{BinEntry, Recycler, RestoreError};

pub struct DirRecycler {
    dir: PathBuf,
    entries: Mutex<Vec<(String, u64, PathBuf)>>,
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

impl Recycler for DirRecycler {
    fn recycle(&self, path: &Path) -> io::Result<()> {
        let size = fs::metadata(path)?.len();
        let mut e = self.entries.lock().unwrap();
        let dest = self.dir.join(format!("R{}", e.len()));
        fs::rename(path, &dest)?;
        e.push((path.to_string_lossy().into_owned(), size, dest));
        Ok(())
    }

    fn locate(&self, original_path: &str, size: u64) -> Option<BinEntry> {
        self.entries
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|(o, s, d)| o == original_path && *s == size && d.exists())
            .map(|(o, s, d)| BinEntry {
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
