//! Windows Recycle Bin: send to bin (`IFileOperation`), find entries (`$Recycle.Bin\<SID>\$I*`),
//! restore without overwriting, and report what a volume can do.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::Shell::{
    FOF_NOERRORUI, FOF_SILENT, FOFX_RECYCLEONDELETE, FileOperation, IFileOperation, IShellItem,
    SHCreateItemFromParsingName, SHQUERYRBINFO, SHQueryRecycleBinW,
};
use windows::core::{HSTRING, PCWSTR};
use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, MoveFileExW};

use crate::executor::{BinEntry, BinWindow, Recycler, RestoreError};
use crate::planner::VolumeCaps;
use crate::scanner::{long_path, plain_path};
use crate::store::{Result, Store};

const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
const ERROR_FILE_EXISTS: i32 = 80;
const ERROR_ALREADY_EXISTS: i32 = 183;

/// Win32 file APIs (`MoveFileExW`) stop at 260 characters unless the path carries the `\\?\`
/// prefix. The shell (`SHCreateItemFromParsingName`) rejects that prefix (E_INVALIDARG) but accepts
/// long plain paths, so only restore uses this; recycling passes the plain path.
fn api_path(p: &Path) -> PathBuf {
    if p.as_os_str().len() >= 248 {
        long_path(p)
    } else {
        p.to_path_buf()
    }
}

/// Seconds since 1970 from a bin entry's Windows FILETIME (100 ns ticks since 1601).
fn filetime_to_unix_secs(ft: u64) -> u64 {
    (ft / 10_000_000).saturating_sub(11_644_473_600)
}

struct ComGuard(bool);

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: balances the successful CoInitializeEx on this thread.
            unsafe { CoUninitialize() };
        }
    }
}

fn com_err(e: windows::core::Error) -> io::Error {
    io::Error::other(format!("COM 0x{:08X}", e.code().0 as u32))
}

/// The production [`Recycler`].
///
/// Deliberately does **not** pass `FOF_NOCONFIRMATION`: if Windows wants to ask "too big for the
/// bin, delete permanently?", the dialog stays visible instead of being auto-confirmed.
pub struct WinRecycler;

impl Recycler for WinRecycler {
    fn recycle(&self, path: &Path) -> io::Result<()> {
        // SAFETY: COM calls on this thread, initialised and released by ComGuard.
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let _guard = ComGuard(hr.is_ok());
            let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL).map_err(com_err)?;
            op.SetOperationFlags(FOFX_RECYCLEONDELETE | FOF_NOERRORUI | FOF_SILENT)
                .map_err(com_err)?;
            let item: IShellItem =
                SHCreateItemFromParsingName(&HSTRING::from(path.as_os_str()), None).map_err(com_err)?;
            op.DeleteItem(&item, None).map_err(com_err)?;
            op.PerformOperations().map_err(com_err)?;
            if op.GetAnyOperationsAborted().map_err(com_err)?.as_bool() {
                return Err(io::Error::other("thao tác bị hủy"));
            }
        }
        Ok(())
    }

    fn locate(&self, original_path: &str, size: u64) -> Option<BinEntry> {
        self.locate_in(original_path, size, None)
    }

    fn locate_in(&self, original_path: &str, size: u64, window: Option<BinWindow>) -> Option<BinEntry> {
        let want = plain_path(original_path).to_lowercase();
        let root = drive_root(&want)?;
        let mut best: Option<(u64, BinEntry)> = None;
        for sid in fs::read_dir(PathBuf::from(&root).join("$Recycle.Bin"))
            .ok()?
            .filter_map(|e| e.ok())
        {
            let Ok(files) = fs::read_dir(sid.path()) else { continue };
            for f in files.filter_map(|e| e.ok()) {
                let name = f.file_name().to_string_lossy().into_owned();
                let Some(suffix) = name.strip_prefix("$I") else {
                    continue;
                };
                let Ok(bytes) = fs::read(f.path()) else { continue };
                let Some(info) = parse_info(&bytes) else { continue };
                if info.size != size || plain_path(&info.path).to_lowercase() != want {
                    continue;
                }
                if window.is_some_and(|w| !w.contains(filetime_to_unix_secs(info.deleted))) {
                    continue;
                }
                let data = sid.path().join(format!("$R{suffix}"));
                if fs::symlink_metadata(&data).is_err() {
                    continue;
                }
                if best.as_ref().is_none_or(|(t, _)| info.deleted > *t) {
                    best = Some((
                        info.deleted,
                        BinEntry {
                            original_path: info.path,
                            size: info.size,
                            data_path: data,
                            info_path: Some(f.path()),
                        },
                    ));
                }
            }
        }
        best.map(|(_, e)| e)
    }

    fn restore(&self, entry: &BinEntry, to: &Path) -> std::result::Result<(), RestoreError> {
        let from: Vec<u16> = api_path(&entry.data_path)
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect();
        let dest: Vec<u16> = api_path(to).as_os_str().encode_wide().chain(Some(0)).collect();
        // Flags = 0: no MOVEFILE_REPLACE_EXISTING, so an existing file is never overwritten.
        // SAFETY: both buffers are NUL-terminated and outlive the call.
        let ok = unsafe { MoveFileExW(from.as_ptr(), dest.as_ptr(), 0) };
        if ok == 0 {
            return Err(match io::Error::last_os_error().raw_os_error() {
                Some(ERROR_FILE_EXISTS) | Some(ERROR_ALREADY_EXISTS) => RestoreError::Occupied,
                Some(code) => RestoreError::Io(format!("os error {code}")),
                None => RestoreError::Io("unknown".into()),
            });
        }
        if let Some(info) = &entry.info_path {
            let _ = fs::remove_file(info);
        }
        Ok(())
    }
}

struct Info {
    size: u64,
    deleted: u64,
    path: String,
}

/// Parse a `$I` file (version 1: fixed 520-byte path; version 2: length-prefixed path).
fn parse_info(b: &[u8]) -> Option<Info> {
    let u64_at = |o: usize| b.get(o..o + 8).map(|s| u64::from_le_bytes(s.try_into().unwrap()));
    let version = u64_at(0)?;
    let (size, deleted) = (u64_at(8)?, u64_at(16)?);
    let raw = match version {
        1 => b.get(24..)?,
        2 => {
            let n = u32::from_le_bytes(b.get(24..28)?.try_into().ok()?) as usize;
            b.get(28..28 + n * 2)?
        }
        _ => return None,
    };
    let units: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .take_while(|&u| u != 0)
        .collect();
    Some(Info {
        size,
        deleted,
        path: String::from_utf16(&units).ok()?,
    })
}

fn drive_root(path: &str) -> Option<String> {
    let p = plain_path(path);
    let b = p.as_bytes();
    (b.len() >= 3 && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')).then(|| format!("{}:\\", &p[..1]))
}

/// What the Recycle Bin can do for the volume holding `path`. Network paths and unknown drive
/// kinds are `recycle_ok = false`.
pub fn volume_caps(path: &Path) -> VolumeCaps {
    let blocked = VolumeCaps {
        recycle_ok: false,
        max_bin_bytes: None,
    };
    let s = path.to_string_lossy();
    let Some(root) = drive_root(&s) else { return blocked };
    let wide: Vec<u16> = root.encode_utf16().chain(Some(0)).collect();
    // SAFETY: `wide` is NUL-terminated and outlives both calls; `info` is a valid out pointer.
    let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
    if kind != DRIVE_FIXED && kind != DRIVE_REMOVABLE {
        return blocked;
    }
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    let ok = unsafe { SHQueryRecycleBinW(PCWSTR(wide.as_ptr()), &mut info) }.is_ok();
    VolumeCaps {
        recycle_ok: ok,
        max_bin_bytes: None,
    }
}

/// Capabilities for every volume present in the store, keyed by `volume_id`.
pub fn caps_for(store: &Store) -> Result<BTreeMap<String, VolumeCaps>> {
    let mut st = store
        .conn()
        .prepare("SELECT volume_id, MIN(path) FROM files WHERE volume_id IS NOT NULL GROUP BY volume_id")?;
    let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut out = BTreeMap::new();
    for r in rows {
        let (vol, path) = r?;
        out.insert(vol, volume_caps(Path::new(&path)));
    }
    Ok(out)
}
