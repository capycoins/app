use std::time::Duration;
use tauri_plugin_updater::UpdaterExt;

const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

async fn check_for_updates(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let Some(update) = app.updater()?.check().await? else {
        return Ok(());
    };

    let version = update.version.clone();
    eprintln!("Downloading Capycoins update {version}");
    update.download_and_install(|_, _| {}, || {}).await?;
    eprintln!("Installed Capycoins update {version}; restarting");
    app.restart();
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
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
