//! Window-free command layer: everything a Tauri command does lives here so it can be tested.

use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use bo_core::control::ScanControl;
use bo_core::service::{
    ApplyResultDto, AssignDto, AssignResultDto, BatchFileDto, BookPickDto, ClassificationExclusionDto,
    ClassificationReportDto, ClustersDto, ErrorDto, ExclusionChangeDto, ExportResultDto, GroupDto, HistoryDto,
    LastScanDto, MoveItemDto, MovePlanDto, PlanDto, ProgressDto, RecoverResultDto, RenamePlanDto, RenameRequestDto,
    RootDto, RulesetDto, ScanErrorDto, ScanResultDto, SelectionDto, Service, SettingsDto, SimilarReportDto,
    SuggestionApplyDto, SuggestionFilterDto, SuggestionPageDto, TagDto, TagResultDto, TemplateApplyDto, TopicDto,
    UndoResultDto,
};

#[derive(Debug, Clone)]
pub enum ScanEvent {
    Progress(ProgressDto),
    Finished(ScanResultDto),
    Failed(ErrorDto),
}

struct Running {
    ctl: ScanControl,
    handle: JoinHandle<()>,
}

/// What one tick of the folder watcher did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchOutcome {
    /// `watchMinutes` is 0.
    Disabled,
    /// Not enough time since the last automatic scan.
    NotDue,
    /// Nothing has been scanned yet, so there is nothing to repeat.
    NoFolders,
    /// None of the remembered folders can be reached (for example an unplugged drive).
    Offline,
    /// A scan or an apply/undo is running; try again at the next tick.
    Busy,
    Started,
}

pub struct Core {
    service: Arc<Service>,
    /// Serialises apply/undo so two batches can never race on the same group.
    writer: Mutex<()>,
    busy: Arc<AtomicBool>,
    running: Mutex<Option<Running>>,
    /// Held by a scan thread from "busy cleared" to "terminal event delivered", and by a starting
    /// scan from the busy check to the busy flag being set. A scan therefore never starts inside
    /// that window, so its progress can never overtake the previous scan's terminal event.
    /// (Taken with `try_lock` only: a write or the watcher never waits on a user callback.)
    ordering: Arc<Mutex<()>>,
    /// Control of the apply/move/rename/undo batch in flight, so `batch_cancel` can reach it.
    batch: Mutex<Option<ScanControl>>,
    last_watch: Mutex<Instant>,
}

fn busy_err() -> ErrorDto {
    ErrorDto::new(
        "busy",
        "Đang có một thao tác áp dụng hoặc hoàn tác khác chạy, hãy đợi nó xong.",
    )
}

impl Core {
    pub fn new(service: Arc<Service>) -> Self {
        Core {
            service,
            writer: Mutex::new(()),
            busy: Arc::new(AtomicBool::new(false)),
            running: Mutex::new(None),
            ordering: Arc::new(Mutex::new(())),
            batch: Mutex::new(None),
            // the first automatic scan comes one interval after start-up, not at once
            last_watch: Mutex::new(Instant::now()),
        }
    }

    /// Call once at startup: reconcile a batch left half-applied by a crash.
    pub fn startup(&self) -> Result<RecoverResultDto, ErrorDto> {
        self.service.recover()
    }

    /// Start a scan on a background thread. Refused while another scan runs.
    pub fn scan_start(
        &self,
        roots: Vec<String>,
        excludes: Vec<String>,
        emit: Arc<dyn Fn(ScanEvent) + Send + Sync>,
    ) -> Result<(), ErrorDto> {
        // a manual scan must not start in the middle of an apply/undo either
        let _w = self.writer.try_lock().map_err(|_| busy_err())?;
        self.scan_start_with(roots, excludes, emit, true)
    }

    /// `remember` = replace the folders the watcher repeats (false for the watcher's own scans).
    fn scan_start_with(
        &self,
        roots: Vec<String>,
        excludes: Vec<String>,
        emit: Arc<dyn Fn(ScanEvent) + Send + Sync>,
        remember: bool,
    ) -> Result<(), ErrorDto> {
        let roots: Vec<PathBuf> = roots.into_iter().map(PathBuf::from).collect();
        Service::check_roots(&roots)?;
        // `running` is held from the busy flag to the new control being stored, so a cancel can
        // never reach the control of the previous scan.
        let mut slot = self.running.lock().unwrap_or_else(|e| e.into_inner());
        let running_err = || ErrorDto::new("scan_running", "Đang có một lần quét chạy, hãy đợi hoặc hủy nó.");
        let gate = match self.ordering.try_lock() {
            Ok(g) => g,
            Err(TryLockError::Poisoned(p)) => p.into_inner(),
            // the previous scan is still delivering its terminal event
            Err(TryLockError::WouldBlock) => return Err(running_err()),
        };
        if self
            .busy
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(running_err());
        }
        drop(gate);
        let ctl = ScanControl::new();
        let (svc, busy, ctl2) = (self.service.clone(), self.busy.clone(), ctl.clone());
        let ordering = self.ordering.clone();
        let handle = std::thread::spawn(move || {
            let work = catch_unwind(AssertUnwindSafe(|| {
                let mut progress = |p: &ProgressDto| emit(ScanEvent::Progress(p.clone()));
                if remember {
                    svc.scan(&roots, &excludes, &ctl2, &mut progress)
                } else {
                    svc.scan_watched(&roots, &excludes, &ctl2, &mut progress)
                }
            }));
            let event = match work {
                Ok(Ok(r)) => ScanEvent::Finished(r),
                Ok(Err(e)) => ScanEvent::Failed(e),
                Err(_) => ScanEvent::Failed(ErrorDto::new(
                    "scan_panicked",
                    "Lần quét gặp lỗi nội bộ và đã dừng, hãy thử quét lại.",
                )),
            };
            // Free the scan flag before telling anyone: whoever hears "finished" may act at once
            // (apply, a new scan) and must not be refused as "scan_running".
            // The ordering lock spans both steps so no other scan can start in between.
            let _order = ordering.lock().unwrap_or_else(|e| e.into_inner());
            busy.store(false, Ordering::SeqCst);
            emit(event);
        });
        *slot = Some(Running { ctl, handle });
        Ok(())
    }

    /// One tick of the folder watcher, called about once a minute: re-scans the folders of the last
    /// scan when the interval in the settings has passed. New files then show up in the new-books
    /// list. Folders that are not reachable are skipped (a scan of the others leaves the rows of the
    /// missing ones untouched).
    pub fn watch_tick(
        &self,
        now: Instant,
        emit: Arc<dyn Fn(ScanEvent) + Send + Sync>,
    ) -> Result<WatchOutcome, ErrorDto> {
        let minutes = self.service.settings()?.watch_minutes;
        if minutes == 0 {
            return Ok(WatchOutcome::Disabled);
        }
        let interval = Duration::from_secs(u64::from(minutes) * 60);
        if now.saturating_duration_since(*self.last_watch.lock().unwrap()) < interval {
            return Ok(WatchOutcome::NotDue);
        }
        let saved = self.service.last_scan_roots()?;
        if saved.is_empty() {
            return Ok(WatchOutcome::NoFolders);
        }
        // Hold the writer lock while the scan flag is set: apply/undo take the same lock first, so
        // a scan and a write can never start at the same moment.
        let Ok(_w) = self.writer.try_lock() else {
            return Ok(WatchOutcome::Busy);
        };
        if self.busy.load(Ordering::SeqCst) {
            return Ok(WatchOutcome::Busy);
        }
        if !saved.iter().any(|r| Path::new(r).is_dir()) {
            // Nothing to scan, but the unplugged folders must still be recorded as offline.
            let all: Vec<PathBuf> = saved.iter().map(PathBuf::from).collect();
            self.service.mark_roots_offline(&all)?;
            return Ok(WatchOutcome::Offline);
        }
        let excludes = self.service.last_scan_excludes()?;
        // All remembered folders go to the scan: the service skips the unreachable ones and marks
        // them offline (and back online when they return).
        match self.scan_start_with(saved, excludes, emit, false) {
            Ok(()) => {
                *self.last_watch.lock().unwrap() = now;
                Ok(WatchOutcome::Started)
            }
            Err(e) if e.code == "scan_running" => Ok(WatchOutcome::Busy),
            Err(e) => Err(e),
        }
    }

    /// Ask the running scan to stop. Returns `false` when nothing is running.
    pub fn scan_cancel(&self) -> bool {
        if !self.busy.load(Ordering::SeqCst) {
            return false;
        }
        match self.running.lock().unwrap().as_ref() {
            Some(r) => {
                r.ctl.cancel();
                true
            }
            None => false,
        }
    }

    /// Takes the writer lock (so two batches never race), refuses while a scan runs, publishes the
    /// batch's control for `batch_cancel` and runs `f` with it.
    fn write_batch<T>(&self, verb: &str, f: impl FnOnce(&ScanControl) -> Result<T, ErrorDto>) -> Result<T, ErrorDto> {
        let _w: MutexGuard<'_, ()> = match self.writer.try_lock() {
            Ok(g) => g,
            // a panic in an earlier batch must not make every later one "busy" for ever
            Err(TryLockError::Poisoned(p)) => p.into_inner(),
            Err(TryLockError::WouldBlock) => return Err(busy_err()),
        };
        // (the lock comes first: the watcher sets the scan flag while holding it)
        if self.is_scanning() {
            return Err(ErrorDto::new(
                "scan_running",
                &format!("Đang quét: hãy đợi quét xong hoặc hủy trước khi {verb}."),
            ));
        }
        struct Clear<'a>(&'a Mutex<Option<ScanControl>>);
        impl Drop for Clear<'_> {
            fn drop(&mut self) {
                *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
        }
        let ctl = ScanControl::new();
        *self.batch.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctl.clone());
        let _clear = Clear(&self.batch);
        f(&ctl)
    }

    /// Ask the running apply/move/rename/undo batch to stop between files. Files already handled
    /// stay handled (and undoable). Returns `false` when no batch is running.
    pub fn batch_cancel(&self) -> bool {
        match self.batch.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            Some(c) => {
                c.cancel();
                true
            }
            None => false,
        }
    }

    pub fn is_scanning(&self) -> bool {
        self.busy.load(Ordering::SeqCst)
    }

    /// Block until the current scan thread ends (used by tests and on shutdown).
    pub fn wait_scan(&self) {
        let r = self.running.lock().unwrap().take();
        if let Some(r) = r {
            let _ = r.handle.join();
        }
    }

    pub fn groups(&self) -> Result<Vec<GroupDto>, ErrorDto> {
        self.service.groups()
    }

    pub fn preview(&self, sels: &[SelectionDto]) -> Result<PlanDto, ErrorDto> {
        self.service.preview(sels)
    }

    pub fn apply(&self, sels: &[SelectionDto]) -> Result<ApplyResultDto, ErrorDto> {
        self.write_batch("áp dụng", |ctl| self.service.apply(sels, ctl))
    }

    pub fn similar_groups(&self) -> Result<SimilarReportDto, ErrorDto> {
        self.service.similar_groups()
    }

    pub fn batch_files(&self, batch_id: i64) -> Result<Vec<BatchFileDto>, ErrorDto> {
        self.service.batch_files(batch_id)
    }

    pub fn check_root(&self, path: &str) -> Result<(), ErrorDto> {
        self.service.check_root(path)
    }

    pub fn restore_similar(&self, group_id: &str) -> Result<(), ErrorDto> {
        self.service.restore_similar(group_id)
    }

    pub fn dismiss_similar(&self, group_id: &str) -> Result<(), ErrorDto> {
        self.service.dismiss_similar(group_id)
    }

    pub fn settings(&self) -> Result<SettingsDto, ErrorDto> {
        self.service.settings()
    }

    pub fn save_settings(&self, s: &SettingsDto) -> Result<SettingsDto, ErrorDto> {
        self.service.save_settings(s)
    }

    /// Shows an indexed file in Explorer. `launch` is injectable so tests never start a process.
    pub fn reveal_with(&self, path: &str, launch: impl FnOnce(&Path) -> io::Result<()>) -> Result<(), ErrorDto> {
        let target = self.service.reveal_target(path)?;
        launch(&target).map_err(|_| ErrorDto::new("reveal_failed", "Không mở được Explorer."))
    }

    pub fn reveal(&self, path: &str) -> Result<(), ErrorDto> {
        self.reveal_with(path, explorer_select)
    }

    /// Opens an indexed, existing file with its default Windows application. `launch` is injectable
    /// so tests never start a process.
    pub fn open_file_with(&self, path: &str, launch: impl FnOnce(&Path) -> io::Result<()>) -> Result<(), ErrorDto> {
        let target = self.service.reveal_target(path)?;
        launch(&target).map_err(|_| ErrorDto::new("open_failed", "Không mở được file bằng ứng dụng mặc định."))
    }

    pub fn open_file(&self, path: &str) -> Result<(), ErrorDto> {
        self.open_file_with(path, shell_open)
    }

    pub fn topics(&self) -> Result<Vec<TopicDto>, ErrorDto> {
        self.service.topics()
    }

    pub fn apply_template(&self) -> Result<TemplateApplyDto, ErrorDto> {
        self.service.apply_template()
    }

    pub fn apply_suggestions(&self, f: &SuggestionFilterDto) -> Result<SuggestionApplyDto, ErrorDto> {
        self.service.apply_suggestions(f)
    }

    pub fn undo_suggestions(&self, batch_id: i64) -> Result<u64, ErrorDto> {
        self.service.undo_suggestions(batch_id)
    }

    pub fn tag_files(&self, t: &TagDto) -> Result<TagResultDto, ErrorDto> {
        self.service.tag_files(t)
    }

    pub fn classification_exclusions(&self) -> Result<Vec<ClassificationExclusionDto>, ErrorDto> {
        self.service.classification_exclusions()
    }

    pub fn exclude_file(&self, file_id: i64) -> Result<ExclusionChangeDto, ErrorDto> {
        self.service.exclude_file(file_id)
    }

    pub fn exclude_folder(&self, file_id: i64) -> Result<ExclusionChangeDto, ErrorDto> {
        self.service.exclude_folder(file_id)
    }

    pub fn restore_classification_exclusion(&self, id: i64) -> Result<(), ErrorDto> {
        self.service.restore_classification_exclusion(id)
    }

    pub fn add_topic(&self, name: &str, parent_id: Option<i64>) -> Result<TopicDto, ErrorDto> {
        self.service.add_topic(name, parent_id, &[])
    }

    pub fn rename_topic(&self, id: i64, name: &str) -> Result<(), ErrorDto> {
        self.service.rename_topic(id, name)
    }

    pub fn delete_topic(&self, id: i64) -> Result<(), ErrorDto> {
        self.service.delete_topic(id)
    }

    pub fn assign(&self, a: &AssignDto) -> Result<AssignResultDto, ErrorDto> {
        self.service.assign(a)
    }

    pub fn assign_folder(&self, file_id: i64, topic_id: Option<i64>) -> Result<AssignResultDto, ErrorDto> {
        self.service.assign_folder(file_id, topic_id)
    }

    pub fn suggestions(&self, f: &SuggestionFilterDto) -> Result<SuggestionPageDto, ErrorDto> {
        self.service.suggestions(f)
    }

    pub fn suggestion_ids(&self, f: &SuggestionFilterDto) -> Result<Vec<BookPickDto>, ErrorDto> {
        self.service.suggestion_ids(f)
    }

    pub fn export_csv(
        &self,
        kind: &str,
        dest: &str,
        filter: &SuggestionFilterDto,
        overwrite: bool,
    ) -> Result<ExportResultDto, ErrorDto> {
        self.service.export_csv(kind, dest, filter, overwrite)
    }

    pub fn last_scan_roots(&self) -> Result<Vec<String>, ErrorDto> {
        self.service.last_scan_roots()
    }

    pub fn last_scan(&self) -> Result<LastScanDto, ErrorDto> {
        Ok(LastScanDto {
            roots: self.service.last_scan_roots()?,
            excludes: self.service.last_scan_excludes()?,
        })
    }

    pub fn mark_new_reviewed(&self) -> Result<(), ErrorDto> {
        self.service.mark_new_reviewed()
    }

    pub fn clusters(&self) -> Result<ClustersDto, ErrorDto> {
        self.service.clusters()
    }

    pub fn classification_report(&self) -> Result<ClassificationReportDto, ErrorDto> {
        self.service.classification_report()
    }

    pub fn thumbnail(&self, file_id: i64) -> Result<String, ErrorDto> {
        self.service.thumbnail(file_id)
    }

    pub fn preview_move(&self, dest_root: &str, items: &[MoveItemDto]) -> Result<MovePlanDto, ErrorDto> {
        self.service.preview_move(dest_root, items)
    }

    /// Moves files; refused while a scan runs or another write is in progress, like `apply`.
    pub fn apply_move(&self, dest_root: &str, items: &[MoveItemDto]) -> Result<ApplyResultDto, ErrorDto> {
        self.write_batch("di chuyển", |ctl| self.service.apply_move(dest_root, items, ctl))
    }

    pub fn rename_preview(&self, req: &RenameRequestDto) -> Result<RenamePlanDto, ErrorDto> {
        self.service.rename_preview(req)
    }

    /// Renames files; refused while a scan runs or another write is in progress, like `apply`.
    pub fn apply_rename(&self, req: &RenameRequestDto) -> Result<ApplyResultDto, ErrorDto> {
        self.write_batch("đổi tên", |ctl| self.service.apply_rename(req, ctl))
    }

    pub fn rulesets(&self) -> Result<Vec<RulesetDto>, ErrorDto> {
        self.service.rulesets()
    }

    pub fn save_ruleset(&self, name: &str, rules: &[bo_core::rename::Rule]) -> Result<RulesetDto, ErrorDto> {
        self.service.save_ruleset(name, rules)
    }

    pub fn delete_ruleset(&self, id: i64) -> Result<(), ErrorDto> {
        self.service.delete_ruleset(id)
    }

    pub fn history(&self) -> Result<HistoryDto, ErrorDto> {
        self.service.history()
    }

    pub fn roots(&self) -> Result<Vec<RootDto>, ErrorDto> {
        self.service.roots()
    }

    /// Forgets an offline folder (database rows only; nothing on disk is touched).
    pub fn forget_root(&self, root_id: i64) -> Result<(), ErrorDto> {
        self.write_batch("quên thư mục", |_| self.service.forget_root(root_id))
    }

    pub fn scan_errors(&self, limit: usize) -> Result<Vec<ScanErrorDto>, ErrorDto> {
        self.service.scan_errors(limit)
    }

    pub fn undo(&self, batch_id: i64) -> Result<UndoResultDto, ErrorDto> {
        self.write_batch("hoàn tác", |ctl| self.service.undo_ctl(batch_id, ctl))
    }
}

/// `explorer.exe /select,"<path>"`: the path was validated against the index and contains no quote.
fn explorer_select(path: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn()
        .map(|_| ())
}

/// Opens a file with the Windows default application through `ShellExecuteW`, never through a shell.
fn shell_open(path: &Path) -> io::Result<()> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }
    let op = wide(OsStr::new("open"));
    let file = wide(path.as_os_str());
    // SAFETY: both strings are NUL-terminated, live for the call and the other pointers are NULL.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if result as isize > 32 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// Wraps `sink` so scan progress reaches it at most once per `min_interval` (by `clock`).
///
/// A phase change goes through at once. A progress event swallowed by the throttle is kept and
/// delivered just before the next terminal event (`Finished`/`Failed`), so the last progress is
/// never lost and a terminal event is never dropped or delayed.
pub fn throttled(
    min_interval: Duration,
    clock: Arc<dyn Fn() -> Instant + Send + Sync>,
    sink: Arc<dyn Fn(ScanEvent) + Send + Sync>,
) -> Arc<dyn Fn(ScanEvent) + Send + Sync> {
    #[derive(Default)]
    struct State {
        last: Option<Instant>,
        phase: String,
        pending: Option<ProgressDto>,
    }
    let state = Mutex::new(State::default());
    Arc::new(move |ev| match ev {
        ScanEvent::Progress(p) => {
            let now = clock();
            let send = {
                let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                let due =
                    st.phase != p.phase || st.last.is_none_or(|l| now.saturating_duration_since(l) >= min_interval);
                if due {
                    st.last = Some(now);
                    st.phase = p.phase.clone();
                    st.pending = None;
                    Some(p)
                } else {
                    st.pending = Some(p);
                    None
                }
            };
            if let Some(p) = send {
                sink(ScanEvent::Progress(p));
            }
        }
        terminal => {
            let pending = state.lock().unwrap_or_else(|e| e.into_inner()).pending.take();
            if let Some(p) = pending {
                sink(ScanEvent::Progress(p));
            }
            sink(terminal);
        }
    })
}
