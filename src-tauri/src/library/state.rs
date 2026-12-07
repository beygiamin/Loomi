use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use crate::movie::{FileStatus, MovieFile};

use super::{
    error::LibraryError,
    scanner::{scan_roots, ScanSummary},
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

    pub fn list_roots(&self) -> Result<Vec<LibraryRoot>, LibraryError> {
        self.with_repository(LibraryRepository::list_roots)
    }

    pub fn add_root(&self, path: &str) -> Result<LibraryRoot, LibraryError> {
        self.with_repository(|repository| repository.add_root(Path::new(path)))
    }

    pub fn remove_root(&self, path: &str) -> Result<(), LibraryError> {
        self.with_repository(|repository| repository.remove_root(Path::new(path)))
    }

    pub fn list_movie_files(&self) -> Result<Vec<MovieFile>, LibraryError> {
        self.with_repository(LibraryRepository::list_movie_files)
    }

    pub fn upsert_movie_file(
        &self,
        path: &str,
        file_size_bytes: Option<u64>,
        availability: FileStatus,
    ) -> Result<MovieFile, LibraryError> {
        self.with_repository(|repository| {
            repository.upsert_movie_file(Path::new(path), file_size_bytes, availability)
        })
    }

    pub fn set_movie_file_availability(
        &self,
        path: &str,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        self.with_repository(|repository| {
            repository.set_movie_file_availability(Path::new(path), availability)
        })
    }

    pub fn scan_movie_files(&self) -> Result<ScanSummary, LibraryError> {
        let roots = self.list_roots()?;
        let scan = scan_roots(&roots);
        let files_discovered = scan.files.len();
        let roots_total = scan.roots_total;
        let roots_scanned = scan.completed_root_keys.len();
        let error_count = scan.error_count;
        let errors = scan.errors.clone();
        let files_marked_missing =
            self.with_repository_mut(|repository| repository.apply_scan(&scan))?;

        Ok(ScanSummary {
            roots_total,
            roots_scanned,
            files_discovered,
            files_marked_missing,
            error_count,
            errors,
        })
    }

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

    #[test]
    fn initialization_errors_are_returned_instead_of_an_empty_library() {
        let state = LibraryState::new(Err("app data directory unavailable".to_owned()));

        let error = state.list_roots().unwrap_err();
        assert!(matches!(error, LibraryError::StorageUnavailable(_)));
        assert!(state.retry_initialization().is_err());
    }

    #[test]
    fn retry_initialization_recovers_after_the_database_becomes_valid() {
        let directory = tempdir().unwrap();
        let database_path: PathBuf = directory.path().join("library.sqlite3");
        fs::write(&database_path, b"not a sqlite database").unwrap();
        let state = LibraryState::new(Ok(database_path.clone()));

        assert!(matches!(
            state.list_roots(),
            Err(LibraryError::StorageUnavailable(_))
        ));

        fs::remove_file(&database_path).unwrap();
        state.retry_initialization().unwrap();

        assert!(state.list_roots().unwrap().is_empty());
    }

    #[test]
    fn scan_indexes_nested_files_and_deduplicates_overlapping_roots() {
        let directory = tempdir().unwrap();
        let state = LibraryState::new(Ok(directory.path().join("library.sqlite3")));
        let root_path = directory.path().join("movies");
        let nested_path = root_path.join("nested");
        fs::create_dir_all(&nested_path).unwrap();
        let movie_path = nested_path.join("Movie.MKV");
        fs::write(&movie_path, b"movie").unwrap();
        state.add_root(root_path.to_str().unwrap()).unwrap();
        state.add_root(nested_path.to_str().unwrap()).unwrap();

        let summary = state.scan_movie_files().unwrap();

        assert_eq!(summary.roots_scanned, 2);
        assert_eq!(summary.files_discovered, 1);
        assert_eq!(state.list_movie_files().unwrap().len(), 1);
    }

    #[test]
    fn scan_keeps_entries_when_a_selected_root_cannot_be_traversed() {
        let directory = tempdir().unwrap();
        let state = LibraryState::new(Ok(directory.path().join("library.sqlite3")));
        let root_path = directory.path().join("movies");
        fs::create_dir(&root_path).unwrap();
        let movie_path = root_path.join("Movie.mkv");
        fs::write(&movie_path, b"movie").unwrap();
        state.add_root(root_path.to_str().unwrap()).unwrap();
        state.scan_movie_files().unwrap();
        fs::remove_dir_all(&root_path).unwrap();

        let summary = state.scan_movie_files().unwrap();

        assert_eq!(summary.roots_scanned, 0);
        assert_eq!(summary.error_count, 1);
        assert_eq!(
            state.list_movie_files().unwrap()[0].availability,
            FileStatus::Available
        );
    }

    #[test]
    fn direct_missing_file_checks_update_persisted_availability() {
        let directory = tempdir().unwrap();
        let state = LibraryState::new(Ok(directory.path().join("library.sqlite3")));
        let path = directory.path().join("Movie.mkv");
        fs::write(&path, b"movie").unwrap();
        state
            .upsert_movie_file(path.to_str().unwrap(), Some(5), FileStatus::Available)
            .unwrap();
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
