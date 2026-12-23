//! Star Tracker desktop application core.

mod commands;
pub mod domain;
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

            initialize_tracker(app)?;
            log::info!("Star Tracker started");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::configuration,
            commands::update_configuration,
            commands::countdown,
            commands::pause_countdown,
            commands::resume_countdown,
            commands::todo_list,
            commands::add_todo,
            commands::reorder_todo,
            commands::delete_todo,
            commands::complete_todo,
            commands::start_in_progress,
            commands::pause_in_progress,
            commands::in_progress_timing,
            commands::save_check_in,
            commands::skip_check_in,
            commands::login,
            commands::log_off_preview,
            commands::log_off,
            commands::current_session,
            commands::calendar_report,
            commands::day_report,
            commands::week_report,
            commands::month_report,
            commands::year_report,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        log::error!("Star Tracker stopped with error: {error}");
        std::process::exit(1);
    }
}

fn initialize_tracker(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data_directory = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_directory)?;

    let database_path = data_directory.join("star-tracker.db");
    let connection = storage::open_database(&database_path)?;
    app.manage(Mutex::new(domain::Tracker::new(connection)));

    Ok(())
}
