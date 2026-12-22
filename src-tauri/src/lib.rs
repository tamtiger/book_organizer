//! Book Organizer desktop shell. Commands are thin: they hand work to [`core::Core`] on a
//! blocking thread so the UI never freezes.

pub mod core;

use std::sync::Arc;

use bo_core::recycle::WinRecycler;
use bo_core::service::{
    ApplyResultDto, AssignDto, AssignResultDto, BatchFileDto, BookPickDto, ClassificationExclusionDto,
    ClassificationReportDto, ClustersDto, ErrorDto, ExclusionChangeDto, ExportResultDto, GroupDto, HistoryDto,
    LastScanDto, MoveItemDto, MovePlanDto, PlanDto, RenamePlanDto, RenameRequestDto, RootDto, RulesetDto, ScanErrorDto,
    SelectionDto, Service, SettingsDto, SimilarReportDto, SuggestionApplyDto, SuggestionFilterDto, SuggestionPageDto,
    TagDto, TagResultDto, TemplateApplyDto, TopicDto, UndoResultDto,
};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::core::{Core, ScanEvent, throttled};

/// At most 20 progress events a second reach the window.
const PROGRESS_INTERVAL: std::time::Duration = std::time::Duration::from_millis(50);

type Shared<'a> = State<'a, Arc<Core>>;

fn internal() -> ErrorDto {
    ErrorDto::new("internal", "Đã xảy ra lỗi nội bộ, hãy thử lại.")
}

async fn blocking<T, F>(core: &Arc<Core>, f: F) -> Result<T, ErrorDto>
where
    T: Send + 'static,
    F: FnOnce(Arc<Core>) -> Result<T, ErrorDto> + Send + 'static,
{
    let core = core.clone();
    tauri::async_runtime::spawn_blocking(move || f(core))
        .await
        .map_err(|_| internal())?
}

/// Forwards scan events to the window, with progress limited to 20 a second.
fn scan_emitter(app: AppHandle) -> Arc<dyn Fn(ScanEvent) + Send + Sync> {
    let sink: Arc<dyn Fn(ScanEvent) + Send + Sync> = Arc::new(move |ev| {
        let _ = match ev {
            ScanEvent::Progress(p) => app.emit("scan-progress", p),
            ScanEvent::Finished(r) => app.emit("scan-finished", r),
            ScanEvent::Failed(e) => app.emit("scan-failed", e),
        };
    });
    throttled(PROGRESS_INTERVAL, Arc::new(std::time::Instant::now), sink)
}

/// `Core::scan_start` checks the folders first (`is_dir` can stall on an offline network drive),
/// so it runs on a blocking thread; bad folders still come back as the same error.
#[tauri::command]
async fn scan_start(
    app: AppHandle,
    core: Shared<'_>,
    roots: Vec<String>,
    excludes: Option<Vec<String>>,
) -> Result<(), ErrorDto> {
    blocking(&core, move |c| {
        c.scan_start(roots, excludes.unwrap_or_default(), scan_emitter(app))
    })
    .await
}

#[tauri::command]
fn scan_cancel(core: Shared<'_>) -> bool {
    core.scan_cancel()
}

/// Stops the running apply/move/rename/undo batch between files; `false` when none is running.
#[tauri::command]
fn batch_cancel(core: Shared<'_>) -> bool {
    core.batch_cancel()
}

#[tauri::command]
async fn groups(core: Shared<'_>) -> Result<Vec<GroupDto>, ErrorDto> {
    blocking(&core, |c| c.groups()).await
}

#[tauri::command]
async fn preview(core: Shared<'_>, selections: Vec<SelectionDto>) -> Result<PlanDto, ErrorDto> {
    blocking(&core, move |c| c.preview(&selections)).await
}

#[tauri::command]
async fn apply(core: Shared<'_>, selections: Vec<SelectionDto>) -> Result<ApplyResultDto, ErrorDto> {
    blocking(&core, move |c| c.apply(&selections)).await
}

#[tauri::command]
async fn history(core: Shared<'_>) -> Result<HistoryDto, ErrorDto> {
    blocking(&core, |c| c.history()).await
}

#[tauri::command]
async fn list_roots(core: Shared<'_>) -> Result<Vec<RootDto>, ErrorDto> {
    blocking(&core, |c| c.roots()).await
}

#[tauri::command]
async fn forget_root(core: Shared<'_>, root_id: i64) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.forget_root(root_id)).await
}

#[tauri::command]
async fn scan_errors(core: Shared<'_>, limit: usize) -> Result<Vec<ScanErrorDto>, ErrorDto> {
    blocking(&core, move |c| c.scan_errors(limit)).await
}

#[tauri::command]
async fn undo(core: Shared<'_>, batch_id: i64) -> Result<UndoResultDto, ErrorDto> {
    blocking(&core, move |c| c.undo(batch_id)).await
}

#[tauri::command]
async fn similar_groups(core: Shared<'_>) -> Result<SimilarReportDto, ErrorDto> {
    blocking(&core, |c| c.similar_groups()).await
}

#[tauri::command]
async fn batch_files(core: Shared<'_>, batch_id: i64) -> Result<Vec<BatchFileDto>, ErrorDto> {
    blocking(&core, move |c| c.batch_files(batch_id)).await
}

#[tauri::command]
async fn check_root(core: Shared<'_>, path: String) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.check_root(&path)).await
}

#[tauri::command]
async fn restore_similar(core: Shared<'_>, group_id: String) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.restore_similar(&group_id)).await
}

#[tauri::command]
async fn dismiss_similar(core: Shared<'_>, group_id: String) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.dismiss_similar(&group_id)).await
}

#[tauri::command]
async fn get_settings(core: Shared<'_>) -> Result<SettingsDto, ErrorDto> {
    blocking(&core, |c| c.settings()).await
}

#[tauri::command]
async fn save_settings(core: Shared<'_>, settings: SettingsDto) -> Result<SettingsDto, ErrorDto> {
    blocking(&core, move |c| c.save_settings(&settings)).await
}

#[tauri::command]
async fn reveal(core: Shared<'_>, path: String) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.reveal(&path)).await
}

#[tauri::command]
async fn open_file(core: Shared<'_>, path: String) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.open_file(&path)).await
}

#[tauri::command]
async fn get_topics(core: Shared<'_>) -> Result<Vec<TopicDto>, ErrorDto> {
    blocking(&core, |c| c.topics()).await
}

#[tauri::command]
async fn apply_template(core: Shared<'_>) -> Result<TemplateApplyDto, ErrorDto> {
    blocking(&core, |c| c.apply_template()).await
}

#[tauri::command]
async fn last_scan(core: Shared<'_>) -> Result<LastScanDto, ErrorDto> {
    blocking(&core, |c| c.last_scan()).await
}

#[tauri::command]
async fn apply_suggestions(core: Shared<'_>, filter: SuggestionFilterDto) -> Result<SuggestionApplyDto, ErrorDto> {
    blocking(&core, move |c| c.apply_suggestions(&filter)).await
}

#[tauri::command]
async fn undo_suggestions(core: Shared<'_>, batch_id: i64) -> Result<u64, ErrorDto> {
    blocking(&core, move |c| c.undo_suggestions(batch_id)).await
}

#[tauri::command]
async fn tag_files(core: Shared<'_>, request: TagDto) -> Result<TagResultDto, ErrorDto> {
    blocking(&core, move |c| c.tag_files(&request)).await
}

#[tauri::command]
async fn classification_exclusions(core: Shared<'_>) -> Result<Vec<ClassificationExclusionDto>, ErrorDto> {
    blocking(&core, |c| c.classification_exclusions()).await
}

#[tauri::command]
async fn exclude_file(core: Shared<'_>, file_id: i64) -> Result<ExclusionChangeDto, ErrorDto> {
    blocking(&core, move |c| c.exclude_file(file_id)).await
}

#[tauri::command]
async fn exclude_folder(core: Shared<'_>, file_id: i64) -> Result<ExclusionChangeDto, ErrorDto> {
    blocking(&core, move |c| c.exclude_folder(file_id)).await
}

#[tauri::command]
async fn restore_classification_exclusion(core: Shared<'_>, id: i64) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.restore_classification_exclusion(id)).await
}

#[tauri::command]
async fn add_topic(core: Shared<'_>, name: String, parent_id: Option<i64>) -> Result<TopicDto, ErrorDto> {
    blocking(&core, move |c| c.add_topic(&name, parent_id)).await
}

#[tauri::command]
async fn rename_topic(core: Shared<'_>, id: i64, name: String) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.rename_topic(id, &name)).await
}

#[tauri::command]
async fn delete_topic(core: Shared<'_>, id: i64) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.delete_topic(id)).await
}

#[tauri::command]
async fn assign(core: Shared<'_>, request: AssignDto) -> Result<AssignResultDto, ErrorDto> {
    blocking(&core, move |c| c.assign(&request)).await
}

#[tauri::command]
async fn assign_folder(core: Shared<'_>, file_id: i64, topic_id: Option<i64>) -> Result<AssignResultDto, ErrorDto> {
    blocking(&core, move |c| c.assign_folder(file_id, topic_id)).await
}

#[tauri::command]
async fn suggestions(core: Shared<'_>, filter: SuggestionFilterDto) -> Result<SuggestionPageDto, ErrorDto> {
    blocking(&core, move |c| c.suggestions(&filter)).await
}

#[tauri::command]
async fn suggestion_ids(core: Shared<'_>, filter: SuggestionFilterDto) -> Result<Vec<BookPickDto>, ErrorDto> {
    blocking(&core, move |c| c.suggestion_ids(&filter)).await
}

#[tauri::command]
async fn export_csv(
    core: Shared<'_>,
    kind: String,
    dest: String,
    filter: Option<SuggestionFilterDto>,
    overwrite: bool,
) -> Result<ExportResultDto, ErrorDto> {
    blocking(&core, move |c| {
        c.export_csv(&kind, &dest, &filter.unwrap_or_default(), overwrite)
    })
    .await
}

#[tauri::command]
async fn mark_new_reviewed(core: Shared<'_>) -> Result<(), ErrorDto> {
    blocking(&core, |c| c.mark_new_reviewed()).await
}

#[tauri::command]
async fn clusters(core: Shared<'_>) -> Result<ClustersDto, ErrorDto> {
    blocking(&core, |c| c.clusters()).await
}

#[tauri::command]
async fn classification_report(core: Shared<'_>) -> Result<ClassificationReportDto, ErrorDto> {
    blocking(&core, |c| c.classification_report()).await
}

#[tauri::command]
async fn thumbnail(core: Shared<'_>, file_id: i64) -> Result<String, ErrorDto> {
    blocking(&core, move |c| c.thumbnail(file_id)).await
}

#[tauri::command]
async fn preview_move(core: Shared<'_>, dest_root: String, items: Vec<MoveItemDto>) -> Result<MovePlanDto, ErrorDto> {
    blocking(&core, move |c| c.preview_move(&dest_root, &items)).await
}

#[tauri::command]
async fn apply_move(core: Shared<'_>, dest_root: String, items: Vec<MoveItemDto>) -> Result<ApplyResultDto, ErrorDto> {
    blocking(&core, move |c| c.apply_move(&dest_root, &items)).await
}

#[tauri::command]
async fn rename_preview(core: Shared<'_>, request: RenameRequestDto) -> Result<RenamePlanDto, ErrorDto> {
    blocking(&core, move |c| c.rename_preview(&request)).await
}

#[tauri::command]
async fn apply_rename(core: Shared<'_>, request: RenameRequestDto) -> Result<ApplyResultDto, ErrorDto> {
    blocking(&core, move |c| c.apply_rename(&request)).await
}

#[tauri::command]
async fn get_rulesets(core: Shared<'_>) -> Result<Vec<RulesetDto>, ErrorDto> {
    blocking(&core, |c| c.rulesets()).await
}

#[tauri::command]
async fn save_ruleset(
    core: Shared<'_>,
    name: String,
    rules: Vec<bo_core::rename::Rule>,
) -> Result<RulesetDto, ErrorDto> {
    blocking(&core, move |c| c.save_ruleset(&name, &rules)).await
}

#[tauri::command]
async fn delete_ruleset(core: Shared<'_>, id: i64) -> Result<(), ErrorDto> {
    blocking(&core, move |c| c.delete_ruleset(id)).await
}

/// Re-scans the last scanned folders at the interval set in the settings (about one tick a minute).
fn spawn_watcher(app: AppHandle, core: Arc<Core>) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
            if let Err(e) = core.watch_tick(std::time::Instant::now(), scan_emitter(app.clone())) {
                eprintln!("watch: {e}");
            }
        }
    });
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Debug builds only: `BO_DATA_DIR` points the database elsewhere (tools/e2e/smoke_app.py
            // uses a throwaway folder so the smoke test never touches the user's data).
            let dir = match std::env::var_os("BO_DATA_DIR") {
                Some(d) if cfg!(debug_assertions) => std::path::PathBuf::from(d),
                _ => app.path().app_data_dir()?,
            };
            std::fs::create_dir_all(&dir)?;
            let service = Service::new(dir.join("bo.db"), Arc::new(WinRecycler));
            let core = Arc::new(Core::new(Arc::new(service)));
            if let Err(e) = core.startup() {
                eprintln!("recover: {e}");
            }
            app.manage(core.clone());
            spawn_watcher(app.handle().clone(), core);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            scan_start,
            scan_cancel,
            batch_cancel,
            groups,
            preview,
            apply,
            history,
            scan_errors,
            list_roots,
            forget_root,
            undo,
            similar_groups,
            dismiss_similar,
            restore_similar,
            batch_files,
            check_root,
            get_settings,
            save_settings,
            reveal,
            open_file,
            get_topics,
            apply_template,
            apply_suggestions,
            last_scan,
            undo_suggestions,
            tag_files,
            classification_exclusions,
            exclude_file,
            exclude_folder,
            restore_classification_exclusion,
            add_topic,
            rename_topic,
            delete_topic,
            assign,
            assign_folder,
            suggestions,
            suggestion_ids,
            thumbnail,
            clusters,
            classification_report,
            mark_new_reviewed,
            export_csv,
            preview_move,
            apply_move,
            rename_preview,
            apply_rename,
            get_rulesets,
            save_ruleset,
            delete_ruleset
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}
