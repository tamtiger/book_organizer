//! Book Organizer desktop shell. Commands are thin: they hand work to [`core::Core`] on a
//! blocking thread so the UI never freezes.

pub mod core;

use std::sync::Arc;

use bo_core::recycle::WinRecycler;
use bo_core::service::{
    ApplyResultDto, ErrorDto, GroupDto, HistoryDto, PlanDto, SelectionDto, Service, SettingsDto, SimilarReportDto,
    UndoResultDto,
};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::core::{Core, ScanEvent};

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

#[tauri::command]
fn scan_start(
    app: AppHandle,
    core: Shared<'_>,
    roots: Vec<String>,
    excludes: Option<Vec<String>>,
) -> Result<(), ErrorDto> {
    let emit: Arc<dyn Fn(ScanEvent) + Send + Sync> = Arc::new(move |ev| {
        let _ = match ev {
            ScanEvent::Progress(p) => app.emit("scan-progress", p),
            ScanEvent::Finished(r) => app.emit("scan-finished", r),
            ScanEvent::Failed(e) => app.emit("scan-failed", e),
        };
    });
    core.scan_start(roots, excludes.unwrap_or_default(), emit)
}

#[tauri::command]
fn scan_cancel(core: Shared<'_>) -> bool {
    core.scan_cancel()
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
async fn undo(core: Shared<'_>, batch_id: i64) -> Result<UndoResultDto, ErrorDto> {
    blocking(&core, move |c| c.undo(batch_id)).await
}

#[tauri::command]
async fn similar_groups(core: Shared<'_>) -> Result<SimilarReportDto, ErrorDto> {
    blocking(&core, |c| c.similar_groups()).await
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

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let service = Service::new(dir.join("bo.db"), Arc::new(WinRecycler));
            let core = Arc::new(Core::new(Arc::new(service)));
            if let Err(e) = core.startup() {
                eprintln!("recover: {e}");
            }
            app.manage(core);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            scan_start,
            scan_cancel,
            groups,
            preview,
            apply,
            history,
            undo,
            similar_groups,
            dismiss_similar,
            get_settings,
            save_settings,
            reveal
        ])
        .run(tauri::generate_context!())
        .expect("không khởi động được ứng dụng");
}
