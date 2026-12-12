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

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use tempfile::tempdir;

    use super::*;
    use crate::test_support::TestFixture;

    #[test]
    fn initialization_errors_are_returned_instead_of_an_empty_library() {
        let state = LibraryState::new(Err(TestFixture::AppDataDirectoryUnavailable
            .as_str()
            .to_owned()));

        let error = state.list_roots(MediaType::Movie).unwrap_err();
        assert!(matches!(error, LibraryError::StorageUnavailable(_)));
        assert!(state.retry_initialization().is_err());
    }

    #[test]
    fn retry_initialization_recovers_after_the_database_becomes_valid() {
        let directory = tempdir().unwrap();
        let database_path: PathBuf = directory
            .path()
            .join(TestFixture::LibraryDatabaseFilename.as_str());
        fs::write(
            &database_path,
            TestFixture::InvalidSqliteDatabase.as_bytes(),
        )
        .unwrap();
        let state = LibraryState::new(Ok(database_path.clone()));

        assert!(matches!(
            state.list_roots(MediaType::Movie),
            Err(LibraryError::StorageUnavailable(_))
        ));

        fs::remove_file(&database_path).unwrap();
        state.retry_initialization().unwrap();

        assert!(state.list_roots(MediaType::Movie).unwrap().is_empty());
    }

    #[test]
    fn scan_indexes_nested_files_and_deduplicates_overlapping_roots() {
        let directory = tempdir().unwrap();
        let state = LibraryState::new(Ok(directory
            .path()
            .join(TestFixture::LibraryDatabaseFilename.as_str())));
        let root_path = directory.path().join("movies");
        let nested_path = root_path.join("nested");
        fs::create_dir_all(&nested_path).unwrap();
        let movie_path = nested_path.join("Movie.MKV");
        fs::write(&movie_path, b"movie").unwrap();
        state
            .add_root(root_path.to_str().unwrap(), MediaType::Movie)
            .unwrap();
        state
            .add_root(nested_path.to_str().unwrap(), MediaType::Movie)
            .unwrap();

        let summary = state.scan_library(MediaType::Movie).unwrap();

        assert_eq!(summary.roots_scanned, 2);
        assert_eq!(summary.files_discovered, 1);
        assert_eq!(state.list_movie_files().unwrap().len(), 1);
    }

    #[test]
    fn scan_keeps_entries_when_a_selected_root_cannot_be_traversed() {
        let directory = tempdir().unwrap();
        let state = LibraryState::new(Ok(directory
            .path()
            .join(TestFixture::LibraryDatabaseFilename.as_str())));
        let root_path = directory.path().join("movies");
        fs::create_dir(&root_path).unwrap();
        let movie_path = root_path.join("Movie.mkv");
        fs::write(&movie_path, b"movie").unwrap();
        state
            .add_root(root_path.to_str().unwrap(), MediaType::Movie)
            .unwrap();
        state.scan_library(MediaType::Movie).unwrap();
        fs::remove_dir_all(&root_path).unwrap();

        let summary = state.scan_library(MediaType::Movie).unwrap();

        assert_eq!(summary.roots_scanned, 0);
        assert_eq!(summary.error_count, 1);
        assert_eq!(
            state.list_movie_files().unwrap()[0].availability,
            FileStatus::Available
        );
    }

    #[test]
    fn tv_scans_build_seasons_and_episodes_without_touching_movies() {
        let directory = tempdir().unwrap();
        let state = LibraryState::new(Ok(directory
            .path()
            .join(TestFixture::LibraryDatabaseFilename.as_str())));
        let movies = directory.path().join("movies");
        let tv_root = directory.path().join("tv");
        fs::create_dir_all(&movies).unwrap();
        let season = tv_root
            .join(TestFixture::ExampleShowTitle.as_str())
            .join("Season 1");
        fs::create_dir_all(&season).unwrap();
        fs::write(movies.join(TestFixture::MovieFilename.as_str()), b"movie").unwrap();
        fs::write(season.join("Example.Show.S01E01.mkv"), b"episode").unwrap();
        fs::write(season.join("S01E02.mp4"), b"episode").unwrap();
        state
            .add_root(movies.to_str().unwrap(), MediaType::Movie)
            .unwrap();
        state
            .add_root(tv_root.to_str().unwrap(), MediaType::TvShow)
            .unwrap();

        let movie_summary = state.scan_library(MediaType::Movie).unwrap();
        assert_eq!(movie_summary.files_discovered, 1);
        assert!(state.list_tv_shows().unwrap().is_empty());

        let tv_summary = state.scan_library(MediaType::TvShow).unwrap();
        assert_eq!(tv_summary.files_discovered, 2);
        assert_eq!(state.list_movie_files().unwrap().len(), 1);

        let shows = state.list_tv_shows().unwrap();
        assert_eq!(shows.len(), 1);
        assert_eq!(shows[0].title, TestFixture::ExampleShowTitle.as_str());
        let details = state.get_tv_show(shows[0].id).unwrap().unwrap();
        assert_eq!(details.seasons.len(), 1);
        assert_eq!(details.seasons[0].season_number, 1);
        assert_eq!(details.seasons[0].episodes.len(), 2);
        assert_eq!(details.seasons[0].episodes[0].files.len(), 1);
    }

    #[test]
    fn direct_missing_file_checks_update_persisted_availability() {
        let directory = tempdir().unwrap();
        let state = LibraryState::new(Ok(directory
            .path()
            .join(TestFixture::LibraryDatabaseFilename.as_str())));
        let root = directory.path().join("movies");
        fs::create_dir(&root).unwrap();
        let path = root.join("Movie.mkv");
        fs::write(&path, b"movie").unwrap();
        state
            .add_root(root.to_str().unwrap(), MediaType::Movie)
            .unwrap();
        state.scan_library(MediaType::Movie).unwrap();
        fs::remove_file(&path).unwrap();

        state
            .set_movie_file_availability(path.to_str().unwrap(), FileStatus::Missing)
            .unwrap();

        assert_eq!(
            state.list_movie_files().unwrap()[0].availability,
            FileStatus::Missing
        );
    }
}
