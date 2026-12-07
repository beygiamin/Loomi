use std::path::{Path, PathBuf};

use rusqlite::{params, types::Type, Connection, Transaction};
use serde::{Deserialize, Serialize};

use crate::movie::{FileStatus, MovieFile};

use super::{error::LibraryError, path::normalized_path, scanner::ScanOutcome};

const SCHEMA_VERSION: i64 = 1;
const INITIAL_SCHEMA: &str = include_str!("migrations/001_initial.sql");

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRoot {
    pub id: i64,
    pub path: String,
}

pub struct LibraryRepository {
    connection: Connection,
}

impl LibraryRepository {
    pub fn open(path: &Path) -> Result<Self, LibraryError> {
        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }

    fn from_connection(mut connection: Connection) -> Result<Self, LibraryError> {
        migrate(&mut connection)?;

        Ok(Self { connection })
    }

    pub fn list_roots(&self) -> Result<Vec<LibraryRoot>, LibraryError> {
        let mut statement = self
            .connection
            .prepare("SELECT id, path FROM library_roots ORDER BY path_key")?;
        let roots = statement
            .query_map([], |row| {
                Ok(LibraryRoot {
                    id: row.get(0)?,
                    path: row.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(roots)
    }

    pub fn add_root(&self, path: &Path) -> Result<LibraryRoot, LibraryError> {
        let (normalized, key) = normalized_path(path)?;

        self.connection.execute(
            "INSERT INTO library_roots (path, path_key) VALUES (?1, ?2)
             ON CONFLICT(path_key) DO NOTHING",
            params![normalized, key],
        )?;

        self.connection
            .query_row(
                "SELECT id, path FROM library_roots WHERE path_key = ?1",
                [key],
                |row| {
                    Ok(LibraryRoot {
                        id: row.get(0)?,
                        path: row.get(1)?,
                    })
                },
            )
            .map_err(Into::into)
    }

    pub fn remove_root(&self, path: &Path) -> Result<(), LibraryError> {
        let (_, key) = normalized_path(path)?;
        self.connection
            .execute("DELETE FROM library_roots WHERE path_key = ?1", [key])?;
        Ok(())
    }

    pub fn list_movie_files(&self) -> Result<Vec<MovieFile>, LibraryError> {
        let mut statement = self.connection.prepare(
            "SELECT id, path, filename, file_size_bytes, availability
             FROM movie_files
             ORDER BY filename COLLATE NOCASE, path_key",
        )?;
        let files = statement
            .query_map([], movie_file_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(files)
    }

    pub fn set_movie_file_availability(
        &self,
        path: &Path,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        let (_, key) = normalized_path(path)?;
        self.connection.execute(
            "UPDATE movie_files SET availability = ?1 WHERE path_key = ?2",
            params![availability.as_database_value(), key],
        )?;
        Ok(())
    }

    pub fn upsert_movie_file(
        &self,
        path: &Path,
        file_size_bytes: Option<u64>,
        availability: FileStatus,
    ) -> Result<MovieFile, LibraryError> {
        upsert_movie_file_in(&self.connection, path, file_size_bytes, availability)
    }

    pub fn apply_scan(&mut self, scan: &ScanOutcome) -> Result<usize, LibraryError> {
        let transaction = self.connection.transaction()?;

        for file in &scan.files {
            upsert_movie_file_in(
                &transaction,
                Path::new(&file.path),
                Some(file.file_size_bytes),
                FileStatus::Available,
            )?;
        }

        let existing_path_keys = {
            let mut statement = transaction.prepare("SELECT path_key FROM movie_files")?;
            let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        let mut files_marked_missing = 0;

        for path_key in existing_path_keys {
            if scan.seen_path_keys.contains(&path_key)
                || !scan
                    .completed_root_keys
                    .iter()
                    .any(|root_key| path_key_is_within_root(&path_key, root_key))
            {
                continue;
            }

            files_marked_missing += transaction.execute(
                "UPDATE movie_files SET availability = 'missing'
                 WHERE path_key = ?1 AND availability != 'missing'",
                [path_key],
            )?;
        }

        transaction.commit()?;
        Ok(files_marked_missing)
    }

    #[cfg(test)]
    fn schema_version(&self) -> Result<i64, LibraryError> {
        self.connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(Into::into)
    }
}

fn upsert_movie_file_in(
    connection: &Connection,
    path: &Path,
    file_size_bytes: Option<u64>,
    availability: FileStatus,
) -> Result<MovieFile, LibraryError> {
    let (normalized, key) = normalized_path(path)?;
    let filename = PathBuf::from(&normalized)
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(LibraryError::MissingFileName)?
        .to_owned();
    let file_size_bytes = file_size_bytes
        .map(i64::try_from)
        .transpose()
        .map_err(|_| LibraryError::FileSizeOutOfRange)?;

    connection.execute(
        "INSERT INTO movie_files
            (path, path_key, filename, file_size_bytes, availability)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(path_key) DO UPDATE SET
            filename = excluded.filename,
            file_size_bytes = excluded.file_size_bytes,
            availability = excluded.availability",
        params![
            normalized,
            key,
            filename,
            file_size_bytes,
            availability.as_database_value()
        ],
    )?;

    connection
        .query_row(
            "SELECT id, path, filename, file_size_bytes, availability
             FROM movie_files WHERE path_key = ?1",
            [key],
            movie_file_from_row,
        )
        .map_err(Into::into)
}

fn path_key_is_within_root(path_key: &str, root_key: &str) -> bool {
    if path_key == root_key {
        return true;
    }

    let root_prefix = format!(
        "{}{}",
        root_key.trim_end_matches(std::path::MAIN_SEPARATOR),
        std::path::MAIN_SEPARATOR
    );
    path_key.starts_with(&root_prefix)
}

fn migrate(connection: &mut Connection) -> Result<(), LibraryError> {
    let current_version: i64 =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if current_version > SCHEMA_VERSION {
        return Err(LibraryError::UnsupportedSchemaVersion {
            found: current_version,
            supported: SCHEMA_VERSION,
        });
    }

    if current_version < 1 {
        let transaction = connection.transaction()?;
        apply_initial_schema(&transaction)?;
        transaction.pragma_update(None, "user_version", 1)?;
        transaction.commit()?;
    }

    Ok(())
}

fn apply_initial_schema(transaction: &Transaction<'_>) -> Result<(), rusqlite::Error> {
    transaction.execute_batch(INITIAL_SCHEMA)
}

fn movie_file_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MovieFile> {
    let size: Option<i64> = row.get(3)?;
    let file_size_bytes = size
        .map(|value| {
            u64::try_from(value).map_err(|_| {
                rusqlite::Error::FromSqlConversionFailure(
                    3,
                    Type::Integer,
                    Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "negative file size",
                    )),
                )
            })
        })
        .transpose()?;
    let availability_value: String = row.get(4)?;
    let availability = FileStatus::from_database_value(&availability_value).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            4,
            Type::Text,
            Box::new(LibraryError::InvalidAvailability(availability_value)),
        )
    })?;

    Ok(MovieFile {
        id: row.get(0)?,
        path: row.get(1)?,
        filename: row.get(2)?,
        file_size_bytes,
        availability,
    })
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use tempfile::tempdir;

    use super::*;

    fn database_path(directory: &Path) -> PathBuf {
        directory.join("library.sqlite3")
    }

    #[test]
    fn roots_and_movie_files_survive_reopening_the_database() {
        let directory = tempdir().unwrap();
        let database_path = database_path(directory.path());
        let root_path = directory.path().join("movies");
        let file_path = root_path.join("A Movie.mkv");

        {
            let repository = LibraryRepository::open(&database_path).unwrap();
            repository.add_root(&root_path).unwrap();
            repository
                .upsert_movie_file(&file_path, Some(1234), FileStatus::Available)
                .unwrap();
        }

        let reopened = LibraryRepository::open(&database_path).unwrap();
        assert_eq!(
            reopened.list_roots().unwrap()[0].path,
            root_path.to_string_lossy()
        );
        assert_eq!(
            reopened.list_movie_files().unwrap(),
            vec![MovieFile {
                id: 1,
                path: file_path.to_string_lossy().into_owned(),
                filename: "A Movie.mkv".to_owned(),
                file_size_bytes: Some(1234),
                availability: FileStatus::Available,
            }]
        );
    }

    #[test]
    fn normalized_path_upserts_keep_one_movie_file_record() {
        let directory = tempdir().unwrap();
        let repository = LibraryRepository::open(&database_path(directory.path())).unwrap();
        let root = directory.path();
        let first_path = root.join("Movie.mkv");
        let normalized_alias = root.join("folder").join("..").join("Movie.mkv");

        let first = repository
            .upsert_movie_file(&first_path, Some(100), FileStatus::Available)
            .unwrap();
        let second = repository
            .upsert_movie_file(&normalized_alias, Some(200), FileStatus::Missing)
            .unwrap();
        let distinct = repository
            .upsert_movie_file(
                &root.join("copy").join("Movie.mkv"),
                Some(300),
                FileStatus::Available,
            )
            .unwrap();

        assert_eq!(first.id, second.id);
        assert_eq!(second.file_size_bytes, Some(200));
        assert_eq!(second.availability, FileStatus::Missing);
        assert_ne!(second.id, distinct.id);
        assert_eq!(repository.list_movie_files().unwrap().len(), 2);
    }

    #[test]
    fn scan_marks_absent_files_missing_only_for_completed_roots() {
        let directory = tempdir().unwrap();
        let database_path = database_path(directory.path());
        let root_path = directory.path().join("movies");
        fs::create_dir(&root_path).unwrap();
        let existing_path = root_path.join("Movie.mkv");
        fs::write(&existing_path, b"movie").unwrap();
        let mut repository = LibraryRepository::open(&database_path).unwrap();
        repository.add_root(&root_path).unwrap();
        let scanned = super::super::scanner::scan_roots(&repository.list_roots().unwrap());
        let marked_missing = repository.apply_scan(&scanned).unwrap();
        assert_eq!(marked_missing, 0);

        fs::remove_file(&existing_path).unwrap();
        let incomplete = super::super::scanner::ScanOutcome {
            roots_total: 1,
            ..super::super::scanner::ScanOutcome::default()
        };
        repository.apply_scan(&incomplete).unwrap();
        assert_eq!(
            repository.list_movie_files().unwrap()[0].availability,
            FileStatus::Available
        );

        let completed = super::super::scanner::scan_roots(&repository.list_roots().unwrap());
        let marked_missing = repository.apply_scan(&completed).unwrap();
        assert_eq!(marked_missing, 1);
        assert_eq!(
            repository.list_movie_files().unwrap()[0].availability,
            FileStatus::Missing
        );
    }

    #[test]
    fn upsert_movie_file_rejects_paths_without_a_filename() {
        let directory = tempdir().unwrap();
        let repository = LibraryRepository::open(&database_path(directory.path())).unwrap();

        assert!(matches!(
            repository.upsert_movie_file(
                Path::new(&std::path::MAIN_SEPARATOR.to_string()),
                None,
                FileStatus::Unknown
            ),
            Err(LibraryError::MissingFileName)
        ));
    }

    #[test]
    fn root_paths_are_unique_and_removing_a_root_keeps_movie_files() {
        let directory = tempdir().unwrap();
        let repository = LibraryRepository::open(&database_path(directory.path())).unwrap();
        let root = directory.path().join("movies");
        let alias = directory.path().join("folder").join("..").join("movies");
        let file = root.join("Movie.mkv");

        let first = repository.add_root(&root).unwrap();
        let duplicate = repository.add_root(&alias).unwrap();
        repository
            .upsert_movie_file(&file, None, FileStatus::Available)
            .unwrap();

        assert_eq!(first, duplicate);
        assert_eq!(repository.list_roots().unwrap().len(), 1);

        repository.remove_root(&root).unwrap();
        assert!(repository.list_roots().unwrap().is_empty());
        assert_eq!(repository.list_movie_files().unwrap().len(), 1);
    }

    #[test]
    fn new_database_migrates_to_current_schema_version() {
        let directory = tempdir().unwrap();
        let database_path = database_path(directory.path());

        let repository = LibraryRepository::open(&database_path).unwrap();

        assert_eq!(repository.schema_version().unwrap(), SCHEMA_VERSION);
    }

    #[test]
    fn migration_refuses_newer_schema_without_downgrading_it() {
        let directory = tempdir().unwrap();
        let database_path = database_path(directory.path());
        let repository = LibraryRepository::open(&database_path).unwrap();
        drop(repository);
        let connection = Connection::open(&database_path).unwrap();
        connection
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(connection);

        let result = LibraryRepository::open(&database_path);
        assert!(matches!(
            result,
            Err(LibraryError::UnsupportedSchemaVersion { .. })
        ));

        let connection = Connection::open(&database_path).unwrap();
        let version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION + 1);
    }

    #[test]
    fn initialization_failure_does_not_replace_the_database_file() {
        let directory = tempdir().unwrap();
        let database_path = database_path(directory.path());
        let original_contents = b"not a sqlite database";
        fs::write(&database_path, original_contents).unwrap();

        assert!(LibraryRepository::open(&database_path).is_err());
        assert_eq!(fs::read(&database_path).unwrap(), original_contents);
    }
}
