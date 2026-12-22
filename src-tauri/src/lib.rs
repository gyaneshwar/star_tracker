mod logging;
pub mod storage;

use tauri::Manager;

/// Starts the Star Tracker desktop application.
pub fn run() {
    logging::install_panic_hook();

    tauri::Builder::default()
        .setup(|app| {
            let log_directory = app.path().app_log_dir().ok();
            logging::init(log_directory.as_deref());

            if let Err(error) = initialize_database(app) {
                log::error!("failed to initialise database: {error}");
                return Err(error.into());
            }

            log::info!("Star Tracker started");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Star Tracker");
}

fn initialize_database(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data_directory = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_directory)?;

    let database_path = data_directory.join("star-tracker.db");
    let connection = storage::open_database(&database_path)?;
    app.manage(storage::Database::new(connection));

    Ok(())
}
