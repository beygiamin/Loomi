use std::path::{Path, PathBuf};

use rusqlite::{params, types::Type, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};

use crate::media::{
    tv_show::{Episode, ScannedEpisode, Season, TvShow, TvShowDetails},
    FileStatus, MediaFile, MediaType,
};

use super::{
    error::LibraryError,
    path::normalized_path,
    scanner::{ScanOutcome, TvScanOutcome},
};

const SCHEMA_VERSION: i64 = 2;
const INITIAL_SCHEMA: &str = include_str!("migrations/001_initial.sql");
const TV_SHOW_SCHEMA: &str = include_str!("migrations/002_tv_shows.sql");

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryRoot {
    pub id: i64,
    pub path: String,
    pub media_type: MediaType,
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

    pub fn list_roots(&self, media_type: MediaType) -> Result<Vec<LibraryRoot>, LibraryError> {
        let mut statement = self.connection.prepare(
            "SELECT id, path, media_type FROM library_roots
                 WHERE media_type = ?1 ORDER BY path_key",
        )?;
        let roots = statement
            .query_map([media_type.as_database_value()], library_root_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(roots)
    }

    pub fn add_root(
        &self,
        path: &Path,
        media_type: MediaType,
    ) -> Result<LibraryRoot, LibraryError> {
        let (normalized, key) = normalized_path(path)?;

        self.connection.execute(
            "INSERT INTO library_roots (path, path_key, media_type) VALUES (?1, ?2, ?3)
             ON CONFLICT(path_key) DO NOTHING",
            params![normalized, key, media_type.as_database_value()],
        )?;

        self.connection
            .query_row(
                "SELECT id, path, media_type FROM library_roots WHERE path_key = ?1",
                [key],
                library_root_from_row,
            )
            .map_err(LibraryError::from)
            .and_then(|root| {
                if root.media_type == media_type {
                    Ok(root)
                } else {
                    Err(LibraryError::RootTypeConflict {
                        path: root.path,
                        existing: root.media_type.as_database_value(),
                        requested: media_type.as_database_value(),
                    })
                }
            })
    }

    pub fn remove_root(&self, path: &Path, media_type: MediaType) -> Result<(), LibraryError> {
        let (_, key) = normalized_path(path)?;
        self.connection.execute(
            "DELETE FROM library_roots WHERE path_key = ?1 AND media_type = ?2",
            params![key, media_type.as_database_value()],
        )?;
        Ok(())
    }

    pub fn list_movie_files(&self) -> Result<Vec<MediaFile>, LibraryError> {
        let mut statement = self.connection.prepare(
            "SELECT id, path, filename, file_size_bytes, availability
             FROM movie_files
             ORDER BY filename COLLATE NOCASE, path_key",
        )?;
        let files = statement
            .query_map([], media_file_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(files)
    }

    pub fn list_tv_shows(&self) -> Result<Vec<TvShow>, LibraryError> {
        let mut statement = self.connection.prepare(
            "SELECT id, title, overview, poster_path, backdrop_path, rating
             FROM tv_shows ORDER BY title COLLATE NOCASE",
        )?;
        let shows = statement
            .query_map([], |row| {
                Ok(TvShow {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    overview: row.get(2)?,
                    poster_path: row.get(3)?,
                    backdrop_path: row.get(4)?,
                    rating: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(shows)
    }

    pub fn get_tv_show(&self, show_id: i64) -> Result<Option<TvShowDetails>, LibraryError> {
        let show = self
            .connection
            .query_row(
                "SELECT id, title, overview, poster_path, backdrop_path, rating
                 FROM tv_shows WHERE id = ?1",
                [show_id],
                |row| {
                    Ok(TvShowDetails {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        overview: row.get(2)?,
                        poster_path: row.get(3)?,
                        backdrop_path: row.get(4)?,
                        rating: row.get(5)?,
                        seasons: Vec::new(),
                    })
                },
            )
            .optional()?;
        let Some(mut show) = show else {
            return Ok(None);
        };

        let season_rows = {
            let mut statement = self.connection.prepare(
                "SELECT id, season_number FROM tv_seasons
                 WHERE show_id = ?1 ORDER BY season_number",
            )?;
            let rows = statement
                .query_map([show_id], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, u32>(1)?))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            rows
        };

        for (season_id, season_number) in season_rows {
            let episodes = {
                let mut statement = self.connection.prepare(
                    "SELECT id, episode_number, title, overview FROM tv_episodes
                     WHERE season_id = ?1 ORDER BY episode_number",
                )?;
                let episode_rows = statement
                    .query_map([season_id], |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, u32>(1)?,
                            row.get::<_, String>(2)?,
                            row.get::<_, Option<String>>(3)?,
                        ))
                    })?
                    .collect::<Result<Vec<_>, _>>()?;

                episode_rows
                    .into_iter()
                    .map(|(id, episode_number, title, overview)| {
                        let mut statement = self.connection.prepare(
                            "SELECT id, path, filename, file_size_bytes, availability
                             FROM tv_episode_files
                             WHERE episode_id = ?1 ORDER BY filename COLLATE NOCASE, path_key",
                        )?;
                        let files = statement
                            .query_map([id], media_file_from_row)?
                            .collect::<Result<Vec<_>, _>>()?;
                        Ok(Episode {
                            id,
                            season_number,
                            episode_number,
                            title,
                            overview,
                            files,
                        })
                    })
                    .collect::<Result<Vec<_>, rusqlite::Error>>()?
            };

            show.seasons.push(Season {
                season_number,
                episodes,
            });
        }

        Ok(Some(show))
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

    pub fn set_tv_episode_file_availability(
        &self,
        path: &Path,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        let (_, key) = normalized_path(path)?;
        self.connection.execute(
            "UPDATE tv_episode_files SET availability = ?1 WHERE path_key = ?2",
            params![availability.as_database_value(), key],
        )?;
        Ok(())
    }

    pub fn upsert_movie_file(
        &self,
        path: &Path,
        file_size_bytes: Option<u64>,
        availability: FileStatus,
    ) -> Result<MediaFile, LibraryError> {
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

    pub fn apply_tv_scan(&mut self, scan: &TvScanOutcome) -> Result<usize, LibraryError> {
        let transaction = self.connection.transaction()?;

        for episode in &scan.episodes {
            upsert_episode_file_in(&transaction, episode)?;
        }

        let existing_path_keys = {
            let mut statement = transaction.prepare("SELECT path_key FROM tv_episode_files")?;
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
                "UPDATE tv_episode_files SET availability = 'missing'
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
) -> Result<MediaFile, LibraryError> {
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
            media_file_from_row,
        )
        .map_err(Into::into)
}

fn upsert_episode_file_in(
    connection: &Connection,
    episode: &ScannedEpisode,
) -> Result<(), LibraryError> {
    let (_, path_key) = normalized_path(Path::new(&episode.path))?;
    let filename = PathBuf::from(&episode.path)
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(LibraryError::MissingFileName)?
        .to_owned();
    let file_size_bytes =
        i64::try_from(episode.file_size_bytes).map_err(|_| LibraryError::FileSizeOutOfRange)?;
    let title_key = episode.show_title.to_lowercase();

    connection.execute(
        "INSERT INTO tv_shows (title, title_key) VALUES (?1, ?2)
         ON CONFLICT(title_key) DO NOTHING",
        params![episode.show_title, title_key],
    )?;
    let show_id: i64 = connection.query_row(
        "SELECT id FROM tv_shows WHERE title_key = ?1",
        [title_key],
        |row| row.get(0),
    )?;

    connection.execute(
        "INSERT INTO tv_seasons (show_id, season_number) VALUES (?1, ?2)
         ON CONFLICT(show_id, season_number) DO NOTHING",
        params![show_id, episode.season_number],
    )?;
    let season_id: i64 = connection.query_row(
        "SELECT id FROM tv_seasons WHERE show_id = ?1 AND season_number = ?2",
        params![show_id, episode.season_number],
        |row| row.get(0),
    )?;

    connection.execute(
        "INSERT INTO tv_episodes (season_id, episode_number, title)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(season_id, episode_number) DO NOTHING",
        params![
            season_id,
            episode.episode_number,
            format!("Episode {}", episode.episode_number)
        ],
    )?;
    let episode_id: i64 = connection.query_row(
        "SELECT id FROM tv_episodes WHERE season_id = ?1 AND episode_number = ?2",
        params![season_id, episode.episode_number],
        |row| row.get(0),
    )?;

    connection.execute(
        "INSERT INTO tv_episode_files
            (episode_id, path, path_key, filename, file_size_bytes, availability)
         VALUES (?1, ?2, ?3, ?4, ?5, 'available')
         ON CONFLICT(path_key) DO UPDATE SET
            episode_id = excluded.episode_id,
            filename = excluded.filename,
            file_size_bytes = excluded.file_size_bytes,
            availability = 'available'",
        params![
            episode_id,
            episode.path,
            path_key,
            filename,
            file_size_bytes
        ],
    )?;

    Ok(())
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

    if current_version < 2 {
        let transaction = connection.transaction()?;
        transaction.execute_batch(TV_SHOW_SCHEMA)?;
        transaction.pragma_update(None, "user_version", 2)?;
        transaction.commit()?;
    }

    Ok(())
}

fn apply_initial_schema(transaction: &Transaction<'_>) -> Result<(), rusqlite::Error> {
    transaction.execute_batch(INITIAL_SCHEMA)
}

fn media_file_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MediaFile> {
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

    Ok(MediaFile {
        id: row.get(0)?,
        path: row.get(1)?,
        filename: row.get(2)?,
        file_size_bytes,
        availability,
    })
}

fn media_type_from_row(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<MediaType> {
    let value: String = row.get(index)?;
    MediaType::from_database_value(&value).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            Type::Text,
            Box::new(LibraryError::InvalidMediaType(value)),
        )
    })
}

fn library_root_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<LibraryRoot> {
    Ok(LibraryRoot {
        id: row.get(0)?,
        path: row.get(1)?,
        media_type: media_type_from_row(row, 2)?,
    })
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use tempfile::tempdir;

    use super::*;
    use crate::test_support::TestFixture;

    fn database_path(directory: &Path) -> PathBuf {
        directory.join(TestFixture::LibraryDatabaseFilename.as_str())
    }

    #[test]
    fn roots_and_movie_files_survive_reopening_the_database() {
        let directory = tempdir().unwrap();
        let database_path = database_path(directory.path());
        let root_path = directory.path().join("movies");
        let file_path = root_path.join(TestFixture::MovieFilename.as_str());

        {
            let repository = LibraryRepository::open(&database_path).unwrap();
            repository.add_root(&root_path, MediaType::Movie).unwrap();
            repository
                .upsert_movie_file(&file_path, Some(1234), FileStatus::Available)
                .unwrap();
        }

        let reopened = LibraryRepository::open(&database_path).unwrap();
        assert_eq!(
            reopened.list_roots(MediaType::Movie).unwrap()[0].path,
            root_path.to_string_lossy()
        );
        assert_eq!(
            reopened.list_movie_files().unwrap(),
            vec![MediaFile {
                id: 1,
                path: file_path.to_string_lossy().into_owned(),
                filename: TestFixture::MovieFilename.as_str().to_owned(),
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
        repository.add_root(&root_path, MediaType::Movie).unwrap();
        let scanned =
            super::super::scanner::scan_roots(&repository.list_roots(MediaType::Movie).unwrap());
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

        let completed =
            super::super::scanner::scan_roots(&repository.list_roots(MediaType::Movie).unwrap());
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

        let first = repository.add_root(&root, MediaType::Movie).unwrap();
        let duplicate = repository.add_root(&alias, MediaType::Movie).unwrap();
        repository
            .upsert_movie_file(&file, None, FileStatus::Available)
            .unwrap();

        assert_eq!(first, duplicate);
        assert_eq!(repository.list_roots(MediaType::Movie).unwrap().len(), 1);

        repository.remove_root(&root, MediaType::Movie).unwrap();
        assert!(repository.list_roots(MediaType::Movie).unwrap().is_empty());
        assert_eq!(repository.list_movie_files().unwrap().len(), 1);
    }

    #[test]
    fn a_root_cannot_be_silently_reassigned_to_another_media_type() {
        let directory = tempdir().unwrap();
        let repository = LibraryRepository::open(&database_path(directory.path())).unwrap();
        let root = directory.path().join("media");

        repository.add_root(&root, MediaType::Movie).unwrap();
        assert!(matches!(
            repository.add_root(&root, MediaType::TvShow),
            Err(LibraryError::RootTypeConflict { .. })
        ));
        assert!(repository.list_roots(MediaType::TvShow).unwrap().is_empty());
    }

    #[test]
    fn migration_preserves_existing_movie_roots_and_files() {
        let directory = tempdir().unwrap();
        let database_path = database_path(directory.path());
        let root_path = directory.path().join("movies");
        let file_path = root_path.join("Existing.mkv");
        let connection = Connection::open(&database_path).unwrap();
        connection.execute_batch(INITIAL_SCHEMA).unwrap();
        connection
            .execute(
                "INSERT INTO library_roots (id, path, path_key)
                 VALUES (1, ?1, ?2)",
                params![root_path.to_string_lossy(), root_path.to_string_lossy()],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO movie_files
                    (id, path, path_key, filename, file_size_bytes, availability)
                 VALUES (1, ?1, ?1, 'Existing.mkv', 10, 'available')",
                [file_path.to_string_lossy()],
            )
            .unwrap();
        connection.pragma_update(None, "user_version", 1).unwrap();
        drop(connection);

        let repository = LibraryRepository::open(&database_path).unwrap();

        assert_eq!(
            repository.list_roots(MediaType::Movie).unwrap()[0].path,
            root_path.to_string_lossy()
        );
        assert!(repository.list_roots(MediaType::TvShow).unwrap().is_empty());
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
        let original_contents = TestFixture::InvalidSqliteDatabase.as_bytes();
        fs::write(&database_path, original_contents).unwrap();

        assert!(LibraryRepository::open(&database_path).is_err());
        assert_eq!(fs::read(&database_path).unwrap(), original_contents);
    }
}
