use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use crate::movie::{FileStatus, MovieFile};

use super::{error::LibraryError, LibraryRepository, LibraryRoot};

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
}
