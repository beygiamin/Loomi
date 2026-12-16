use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use crate::media::{
    tv_show::{TvShow, TvShowDetails},
    FileStatus, MediaFile, MediaType,
};

use super::{
    error::LibraryError,
    scanner::{scan_roots, tv_scan_outcome, ScanSummary},
    LibraryRepository, LibraryRoot,
};

struct Runtime {
    status: StorageStatus,
}

enum StorageStatus {
    Ready(LibraryRepository),
    Unavailable(String),
}

pub struct LibraryState {
    database_path: Option<PathBuf>,
    runtime: Mutex<Runtime>,
}

impl LibraryState {
    /// Creates library state and records whether local storage initialized successfully.
    ///
    /// # Arguments
    /// * `database_path` - Database path, or a message explaining why it is unavailable.
    ///
    /// # Returns
    /// A state object that can report storage errors and retry initialization.
    pub fn new(database_path: Result<PathBuf, String>) -> Self {
        match database_path {
            Ok(database_path) => match open_repository(&database_path) {
                Ok(repository) => Self {
                    database_path: Some(database_path),
                    runtime: Mutex::new(Runtime {
                        status: StorageStatus::Ready(repository),
                    }),
                },
                Err(error) => Self {
                    database_path: Some(database_path),
                    runtime: Mutex::new(Runtime {
                        status: StorageStatus::Unavailable(error.to_string()),
                    }),
                },
            },
            Err(error) => Self {
                database_path: None,
                runtime: Mutex::new(Runtime {
                    status: StorageStatus::Unavailable(format!(
                        "Unable to locate local library storage: {error}"
                    )),
                }),
            },
        }
    }

    /// Lists registered roots for one media kind.
    ///
    /// # Arguments
    /// * `media_type` - Kind of media roots to return.
    ///
    /// # Returns
    /// Matching root records.
    ///
    /// # Errors
    /// Returns an error when the storage lock or database operation fails.
    pub fn list_roots(&self, media_type: MediaType) -> Result<Vec<LibraryRoot>, LibraryError> {
        self.with_repository(|repository| repository.list_roots(media_type))
    }

    /// Registers a filesystem root for the requested media kind.
    ///
    /// # Arguments
    /// * `path` - Filesystem path of the root to register.
    /// * `media_type` - Kind of media stored under the root.
    ///
    /// # Returns
    /// The saved root record.
    ///
    /// # Errors
    /// Returns an error when storage is unavailable or registration fails.
    pub fn add_root(&self, path: &str, media_type: MediaType) -> Result<LibraryRoot, LibraryError> {
        self.with_repository(|repository| repository.add_root(Path::new(path), media_type))
    }

    /// Removes a root registration without deleting its media files.
    ///
    /// # Arguments
    /// * `path` - Filesystem path of the root to remove.
    /// * `media_type` - Kind of media associated with the root.
    ///
    /// # Returns
    /// `Ok(())` after the removal request completes.
    ///
    /// # Errors
    /// Returns an error when storage is unavailable or removal fails.
    pub fn remove_root(&self, path: &str, media_type: MediaType) -> Result<(), LibraryError> {
        self.with_repository(|repository| repository.remove_root(Path::new(path), media_type))
    }

    /// Lists persisted movie files.
    ///
    /// # Returns
    /// All stored movie-file records.
    ///
    /// # Errors
    /// Returns an error when storage is unavailable or the query fails.
    pub fn list_movie_files(&self) -> Result<Vec<MediaFile>, LibraryError> {
        self.with_repository(LibraryRepository::list_movie_files)
    }

    /// Lists persisted TV-show summaries.
    ///
    /// # Returns
    /// All stored TV shows.
    ///
    /// # Errors
    /// Returns an error when storage is unavailable or the query fails.
    pub fn list_tv_shows(&self) -> Result<Vec<TvShow>, LibraryError> {
        self.with_repository(LibraryRepository::list_tv_shows)
    }

    /// Loads a show's seasons, episodes, and associated files.
    ///
    /// # Arguments
    /// * `show_id` - Stable database identifier of the show.
    ///
    /// # Returns
    /// The detailed show, or `None` when the identifier is not present.
    ///
    /// # Errors
    /// Returns an error when storage is unavailable or loading fails.
    pub fn get_tv_show(&self, show_id: i64) -> Result<Option<TvShowDetails>, LibraryError> {
        self.with_repository(|repository| repository.get_tv_show(show_id))
    }

    /// Updates a movie file's persisted availability when its path is registered.
    ///
    /// # Arguments
    /// * `path` - Path used to identify the movie file.
    /// * `availability` - New availability state to store.
    ///
    /// # Returns
    /// `Ok(())` whether or not a matching file exists.
    ///
    /// # Errors
    /// Returns an error when storage is unavailable or the update fails.
    pub fn set_movie_file_availability(
        &self,
        path: &str,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        self.with_repository(|repository| {
            repository.set_movie_file_availability(Path::new(path), availability)
        })
    }

    /// Updates an episode file's persisted availability when its path is registered.
    ///
    /// # Arguments
    /// * `path` - Path used to identify the episode file.
    /// * `availability` - New availability state to store.
    ///
    /// # Returns
    /// `Ok(())` whether or not a matching file exists.
    ///
    /// # Errors
    /// Returns an error when storage is unavailable or the update fails.
    pub fn set_tv_episode_file_availability(
        &self,
        path: &str,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        self.with_repository(|repository| {
            repository.set_tv_episode_file_availability(Path::new(path), availability)
        })
    }

    /// Scans registered roots, updates persisted files, and returns scan counts.
    ///
    /// # Arguments
    /// * `media_type` - Kind of media roots to scan.
    ///
    /// # Returns
    /// Counts, discovered-file totals, and any traversal errors.
    ///
    /// # Errors
    /// Returns an error when storage cannot be read or scan results cannot be saved.
    pub fn scan_library(&self, media_type: MediaType) -> Result<ScanSummary, LibraryError> {
        let roots = self.list_roots(media_type)?;
        let scan = scan_roots(&roots);
        let (
            files_discovered,
            files_marked_missing,
            roots_total,
            roots_scanned,
            error_count,
            errors,
        ) = match media_type {
            MediaType::Movie => {
                let files_discovered = scan.files.len();
                let roots_total = scan.roots_total;
                let roots_scanned = scan.completed_root_keys.len();
                let error_count = scan.error_count;
                let errors = scan.errors.clone();
                let files_marked_missing =
                    self.with_repository_mut(|repository| repository.apply_scan(scan))?;
                (
                    files_discovered,
                    files_marked_missing,
                    roots_total,
                    roots_scanned,
                    error_count,
                    errors,
                )
            }
            MediaType::TvShow => {
                let scan = tv_scan_outcome(scan);
                let files_discovered = scan.episodes.len();
                let roots_total = scan.roots_total;
                let roots_scanned = scan.completed_root_keys.len();
                let error_count = scan.error_count;
                let errors = scan.errors.clone();
                let files_marked_missing =
                    self.with_repository_mut(|repository| repository.apply_tv_scan(scan))?;
                (
                    files_discovered,
                    files_marked_missing,
                    roots_total,
                    roots_scanned,
                    error_count,
                    errors,
                )
            }
        };

        Ok(ScanSummary {
            roots_total,
            roots_scanned,
            files_discovered,
            files_marked_missing,
            error_count,
            errors,
        })
    }

    /// Retries opening local storage after initialization failed.
    ///
    /// # Returns
    /// `Ok(())` when storage is already ready or reopens successfully.
    ///
    /// # Errors
    /// Returns an error when the lock is poisoned or storage remains unavailable.
    pub fn retry_initialization(&self) -> Result<(), LibraryError> {
        let mut runtime = self
            .runtime
            .lock()
            .map_err(|_| LibraryError::LockPoisoned)?;
        let StorageStatus::Unavailable(error) = &runtime.status else {
            return Ok(());
        };
        let unavailable_error = error.clone();
        let Some(database_path) = self.database_path.as_deref() else {
            return Err(LibraryError::StorageUnavailable(unavailable_error));
        };

        match open_repository(database_path) {
            Ok(repository) => {
                runtime.status = StorageStatus::Ready(repository);
                Ok(())
            }
            Err(error) => {
                runtime.status = StorageStatus::Unavailable(error.to_string());
                Err(error)
            }
        }
    }

    /// Runs a read operation while holding the runtime lock and checking storage status.
    ///
    /// # Arguments
    /// * `operation` - Read operation to run against the ready repository.
    ///
    /// # Returns
    /// The operation's result.
    ///
    /// # Errors
    /// Returns an error when the lock is poisoned, storage is unavailable, or the operation fails.
    fn with_repository<T>(
        &self,
        operation: impl FnOnce(&LibraryRepository) -> Result<T, LibraryError>,
    ) -> Result<T, LibraryError> {
        let runtime = self
            .runtime
            .lock()
            .map_err(|_| LibraryError::LockPoisoned)?;
        match &runtime.status {
            StorageStatus::Ready(repository) => operation(repository),
            StorageStatus::Unavailable(error) => {
                Err(LibraryError::StorageUnavailable(error.clone()))
            }
        }
    }

    /// Runs a mutation while holding the runtime lock and checking storage status.
    ///
    /// # Arguments
    /// * `operation` - Mutation to run against the ready repository.
    ///
    /// # Returns
    /// The operation's result.
    ///
    /// # Errors
    /// Returns an error when the lock is poisoned, storage is unavailable, or the operation fails.
    fn with_repository_mut<T>(
        &self,
        operation: impl FnOnce(&mut LibraryRepository) -> Result<T, LibraryError>,
    ) -> Result<T, LibraryError> {
        let mut runtime = self
            .runtime
            .lock()
            .map_err(|_| LibraryError::LockPoisoned)?;
        match &mut runtime.status {
            StorageStatus::Ready(repository) => operation(repository),
            StorageStatus::Unavailable(error) => {
                Err(LibraryError::StorageUnavailable(error.clone()))
            }
        }
    }
}

/// Creates the storage directory and opens the library repository.
///
/// # Arguments
/// * `database_path` - Filesystem path of the SQLite database.
///
/// # Returns
/// An initialized repository.
///
/// # Errors
/// Returns an error if the directory cannot be created or the database cannot be opened.
fn open_repository(database_path: &Path) -> Result<LibraryRepository, LibraryError> {
    if let Some(parent) = database_path.parent() {
        fs::create_dir_all(parent).map_err(LibraryError::CreateStorageDirectory)?;
    }

    LibraryRepository::open(database_path)
}
