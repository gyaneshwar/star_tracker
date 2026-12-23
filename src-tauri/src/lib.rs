//! Star Tracker desktop application core.

mod logging;
pub mod storage;

use std::sync::Mutex;

use tauri::Manager;

/// Starts the Star Tracker desktop application.
pub fn run() {
    let result = tauri::Builder::default()
        .setup(|app| {
            let log_directory = app.path().app_log_dir().ok();
            logging::init(log_directory.as_deref());
            logging::install_panic_hook();

            initialize_database(app)?;
            log::info!("Star Tracker started");
            Ok(())
        })
        .run(tauri::generate_context!());

    if let Err(error) = result {
        log::error!("Star Tracker stopped with error: {error}");
        std::process::exit(1);
    }
}

fn initialize_database(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data_directory = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_directory)?;

    let database_path = data_directory.join("star-tracker.db");
    let connection = storage::open_database(&database_path)?;
    app.manage(Mutex::new(connection));

    Ok(())
}
