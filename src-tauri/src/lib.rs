mod library;
pub mod movie;

use crate::movie::open_movie_file as validate_and_open_movie_file;
use library::{FileStatus, LibraryRoot, LibraryState, MovieFile, ScanSummary};
use tauri::{Manager, State};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
fn list_library_roots(state: State<'_, LibraryState>) -> Result<Vec<LibraryRoot>, String> {
    state.list_roots().map_err(|error| error.to_string())
}

#[tauri::command]
fn add_library_root(path: String, state: State<'_, LibraryState>) -> Result<LibraryRoot, String> {
    state.add_root(&path).map_err(|error| error.to_string())
}

#[tauri::command]
fn remove_library_root(path: String, state: State<'_, LibraryState>) -> Result<(), String> {
    state.remove_root(&path).map_err(|error| error.to_string())
}

#[tauri::command]
fn list_movie_files(state: State<'_, LibraryState>) -> Result<Vec<MovieFile>, String> {
    state.list_movie_files().map_err(|error| error.to_string())
}

#[tauri::command]
async fn scan_library(app: tauri::AppHandle) -> Result<ScanSummary, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<LibraryState>()
            .scan_movie_files()
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("The library scan task failed: {error}"))?
}

#[tauri::command]
fn open_movie_file(
    path: String,
    app: tauri::AppHandle,
    state: State<'_, LibraryState>,
) -> Result<(), String> {
    match validate_and_open_movie_file(&path, |path| {
        app.opener()
            .open_path(path.to_owned(), None::<String>)
            .map_err(|error| error.to_string())
    }) {
        Ok(()) => Ok(()),
        Err(error) => {
            if error.confirms_unavailable() {
                if let Err(persist_error) =
                    state.set_movie_file_availability(&path, FileStatus::Missing)
                {
                    return Err(format!(
                        "{error} The library availability could not be updated: {persist_error}"
                    ));
                }
            }

            Err(error.to_string())
        }
    }
}

#[tauri::command]
fn upsert_movie_file(
    path: String,
    file_size_bytes: Option<u64>,
    availability: FileStatus,
    state: State<'_, LibraryState>,
) -> Result<MovieFile, String> {
    state
        .upsert_movie_file(&path, file_size_bytes, availability)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn retry_library_storage(state: State<'_, LibraryState>) -> Result<(), String> {
    state
        .retry_initialization()
        .map_err(|error| error.to_string())
}

/// Starts the Loomi Tauri application.
///
/// # Panics
/// Panics if the Tauri application cannot be started.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let database_path = app
                .path()
                .app_data_dir()
                .map(|directory| directory.join("library.sqlite3"))
                .map_err(|error| error.to_string());
            app.manage(LibraryState::new(database_path));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_library_roots,
            add_library_root,
            remove_library_root,
            list_movie_files,
            scan_library,
            open_movie_file,
            upsert_movie_file,
            retry_library_storage
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
