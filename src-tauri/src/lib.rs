mod library;
pub mod media;

#[cfg(test)]
mod test_support;

use crate::media::{
    movie::open_movie_file as validate_and_open_movie_file,
    tv_show::{open_episode_file as validate_and_open_episode_file, TvShow, TvShowDetails},
    FileStatus, MediaFile, MediaType,
};
use library::{LibraryRoot, LibraryState, ScanSummary};
use tauri::{Manager, State};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
/// Lists registered library roots for one media kind.
///
/// # Arguments
/// * `media_type` - Kind of media roots to return.
/// * `state` - Managed library state used to query storage.
///
/// # Returns
/// Matching root records.
///
/// # Errors
/// Returns the storage error as a string when the query fails.
fn list_library_roots(
    media_type: MediaType,
    state: State<'_, LibraryState>,
) -> Result<Vec<LibraryRoot>, String> {
    state
        .list_roots(media_type)
        .map_err(|error| error.to_string())
}

#[tauri::command]
/// Registers a filesystem root for the requested media kind.
///
/// # Arguments
/// * `path` - Filesystem path of the root to register.
/// * `media_type` - Kind of media stored under the root.
/// * `state` - Managed library state used to persist the root.
///
/// # Returns
/// The saved root record.
///
/// # Errors
/// Returns the storage error as a string when registration fails.
fn add_library_root(
    path: String,
    media_type: MediaType,
    state: State<'_, LibraryState>,
) -> Result<LibraryRoot, String> {
    state
        .add_root(&path, media_type)
        .map_err(|error| error.to_string())
}

#[tauri::command]
/// Removes a root registration without deleting any files from disk.
///
/// # Arguments
/// * `path` - Filesystem path of the root to remove.
/// * `media_type` - Kind of media associated with the root.
/// * `state` - Managed library state used to remove the record.
///
/// # Returns
/// `Ok(())` when the removal request completes.
///
/// # Errors
/// Returns the storage error as a string when removal fails.
fn remove_library_root(
    path: String,
    media_type: MediaType,
    state: State<'_, LibraryState>,
) -> Result<(), String> {
    state
        .remove_root(&path, media_type)
        .map_err(|error| error.to_string())
}

#[tauri::command]
/// Lists persisted movie files.
///
/// # Arguments
/// * `state` - Managed library state used to query storage.
///
/// # Returns
/// The stored movie-file records.
///
/// # Errors
/// Returns the storage error as a string when the query fails.
fn list_movie_files(state: State<'_, LibraryState>) -> Result<Vec<MediaFile>, String> {
    state.list_movie_files().map_err(|error| error.to_string())
}

#[tauri::command]
/// Lists persisted TV-show summaries.
///
/// # Arguments
/// * `state` - Managed library state used to query storage.
///
/// # Returns
/// The stored TV shows.
///
/// # Errors
/// Returns the storage error as a string when the query fails.
fn list_tv_shows(state: State<'_, LibraryState>) -> Result<Vec<TvShow>, String> {
    state.list_tv_shows().map_err(|error| error.to_string())
}

#[tauri::command]
/// Loads detailed information for one TV show.
///
/// # Arguments
/// * `id` - Stable database identifier of the show.
/// * `state` - Managed library state used to query storage.
///
/// # Returns
/// The show details, or `None` when the identifier is not present.
///
/// # Errors
/// Returns the storage error as a string when the query fails.
fn get_tv_show(id: i64, state: State<'_, LibraryState>) -> Result<Option<TvShowDetails>, String> {
    state.get_tv_show(id).map_err(|error| error.to_string())
}

#[tauri::command]
/// Scans registered roots for movie files or TV episodes.
///
/// # Arguments
/// * `media_type` - Kind of media to scan.
/// * `app` - Tauri application handle used to access managed state.
///
/// # Returns
/// Scan counts and any errors collected during traversal.
///
/// # Errors
/// Returns an error string if scanning or its blocking task fails.
async fn scan_library(media_type: MediaType, app: tauri::AppHandle) -> Result<ScanSummary, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<LibraryState>()
            .scan_library(media_type)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("The library scan task failed: {error}"))?
}

#[tauri::command]
/// Validates and opens a TV episode file with the system's default application.
///
/// # Arguments
/// * `path` - Filesystem path of the episode file.
/// * `app` - Tauri application handle used to invoke the system opener.
/// * `state` - Managed library state used to persist confirmed absence.
///
/// # Returns
/// `Ok(())` when the file opens successfully.
///
/// # Errors
/// Returns an error string when validation, opening, or availability persistence fails.
fn open_tv_episode_file(
    path: String,
    app: tauri::AppHandle,
    state: State<'_, LibraryState>,
) -> Result<(), String> {
    match validate_and_open_episode_file(&path, |path| {
        app.opener()
            .open_path(path.to_owned(), None::<String>)
            .map_err(|error| error.to_string())
    }) {
        Ok(()) => Ok(()),
        Err(error) => {
            if error.confirms_unavailable() {
                if let Err(persist_error) =
                    state.set_tv_episode_file_availability(&path, FileStatus::Missing)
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
/// Validates and opens a movie file with the system's default application.
///
/// # Arguments
/// * `path` - Filesystem path of the movie file.
/// * `app` - Tauri application handle used to invoke the system opener.
/// * `state` - Managed library state used to persist confirmed absence.
///
/// # Returns
/// `Ok(())` when the file opens successfully.
///
/// # Errors
/// Returns an error string when validation, opening, or availability persistence fails.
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
/// Retries initialization of local library storage.
///
/// # Arguments
/// * `state` - Managed library state whose database initialization is retried.
///
/// # Returns
/// `Ok(())` when storage is ready or successfully reopened.
///
/// # Errors
/// Returns an error string when storage remains unavailable.
fn retry_library_storage(state: State<'_, LibraryState>) -> Result<(), String> {
    state
        .retry_initialization()
        .map_err(|error| error.to_string())
}

/// Starts the Loomi Tauri application.
///
/// # Panics
/// Panics if the Tauri application cannot be started.
///
/// # Returns
/// No value; the application runs until it exits.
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
            list_tv_shows,
            get_tv_show,
            scan_library,
            open_movie_file,
            open_tv_episode_file,
            retry_library_storage
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use tauri::Manager;

    use super::{list_library_roots, LibraryState};
    use crate::media::MediaType;

    const STORAGE_INITIALIZATION_FAILURE: &str = "test storage unavailable";
    const EXPECTED_STORAGE_ERROR: &str =
        "Unable to locate local library storage: test storage unavailable";

    #[test]
    fn list_library_roots_returns_storage_error_as_string() {
        let app = tauri::test::mock_app();
        app.manage(LibraryState::new(Err(
            STORAGE_INITIALIZATION_FAILURE.to_owned()
        )));

        let error = list_library_roots(MediaType::Movie, app.state()).unwrap_err();

        assert_eq!(error, EXPECTED_STORAGE_ERROR);
    }
}
