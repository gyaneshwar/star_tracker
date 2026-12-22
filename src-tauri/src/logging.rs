//! Process logging and panic reporting.

use std::fs::{self, File};
use std::io;
use std::path::Path;

use env_logger::{Builder, Env, Target};

const LOG_FILE_NAME: &str = "star-tracker.log";

/// Initialises process logging, appending to a log file in `log_directory`.
///
/// Falls back to stderr when no directory is available or the log file cannot be
/// opened, so runtime errors are always reported somewhere.
pub fn init(log_directory: Option<&Path>) {
    let mut builder = Builder::from_env(Env::default().default_filter_or("info"));
    builder.format_timestamp_secs();

    match log_directory {
        Some(directory) => match open_log_file(directory) {
            Ok(file) => {
                builder.target(Target::Pipe(Box::new(file)));
            }
            Err(error) => {
                eprintln!(
                    "could not open log file in {}: {error}",
                    directory.display()
                );
            }
        },
        None => eprintln!("could not resolve log directory; logging to stderr"),
    }

    // Ignore an already-initialised logger (for example in a test harness).
    let _ = builder.try_init();
}

/// Routes panics through the logger before the default panic handler runs.
pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        log::error!("panic: {panic_info}");
        default_hook(panic_info);
    }));
}

fn open_log_file(directory: &Path) -> io::Result<File> {
    fs::create_dir_all(directory)?;
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join(LOG_FILE_NAME))
}
