use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri_plugin_updater::UpdaterExt;

const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
static UPDATE_IN_PROGRESS: AtomicBool = AtomicBool::new(false);

struct UpdateGuard;

impl UpdateGuard {
    fn acquire() -> Option<Self> {
        UPDATE_IN_PROGRESS
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .ok()
            .map(|_| Self)
    }
}

impl Drop for UpdateGuard {
    fn drop(&mut self) {
        UPDATE_IN_PROGRESS.store(false, Ordering::Release);
    }
}

async fn check_for_updates(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let Some(_guard) = UpdateGuard::acquire() else {
        return Ok(());
    };
    let Some(update) = app.updater()?.check().await? else {
        return Ok(());
    };

    let version = update.version.clone();
    eprintln!("Downloading Capycoins update {version}");
    update.download_and_install(|_, _| {}, || {}).await?;
    eprintln!("Installed Capycoins update {version}; restarting");
    app.restart();
}

#[tauri::command]
async fn check_and_install_update(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let _guard = UpdateGuard::acquire()
        .ok_or_else(|| "An update is already in progress. Try again shortly.".to_string())?;
    let update = app
        .updater()
        .map_err(|error| error.to_string())?
        .check()
        .await
        .map_err(|error| error.to_string())?;
    let Some(update) = update else {
        return Ok(None);
    };

    let version = update.version.clone();
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|error| error.to_string())?;
    eprintln!("Installed Capycoins update {version}; restarting");
    let restart_app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(250)).await;
        drop(_guard);
        restart_app.restart();
    });
    Ok(Some(version))
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    if let Err(error) = check_for_updates(&app_handle).await {
                        eprintln!("Capycoins update check failed: {error}");
                    }
                    tokio::time::sleep(UPDATE_CHECK_INTERVAL).await;
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, check_and_install_update])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
