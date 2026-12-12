use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::mpsc::{self, Sender},
    thread,
};

#[cfg(test)]
use rusqlite::Connection;
use sea_orm::sea_query::Expr;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, Database, DatabaseConnection,
    DatabaseTransaction, DbBackend, EntityTrait, QueryFilter, QueryOrder, QueryResult, Set,
    Statement, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use url::Url;

use super::entities::{library_root, movie_file, tv_episode, tv_episode_file, tv_season, tv_show};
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

type DatabaseJob = Box<dyn FnOnce(&mut LibraryDatabase) + Send>;

pub struct LibraryRepository {
    worker: Sender<DatabaseJob>,
}

struct LibraryDatabase {
    connection: DatabaseConnection,
}

/// Coordinates a single transactional write sequence for library mutations.
pub struct LibraryUnitOfWork {
    transaction: DatabaseTransaction,
}

impl LibraryUnitOfWork {
    pub fn commit(self) -> Result<(), LibraryError> {
        self.transaction.commit()?;
        Ok(())
    }

    pub fn apply_movie_scan(&mut self, scan: &ScanOutcome) -> Result<usize, LibraryError> {
        for file in &scan.files {
            upsert_movie_file_in(
                &self.transaction,
                Path::new(&file.path),
                Some(file.file_size_bytes),
                FileStatus::Available,
            )?;
        }

        let existing_files = movie_file::Entity::find().all(&self.transaction)?;
        let mut files_marked_missing = 0;

        for file in existing_files {
            if scan.seen_path_keys.contains(&file.path_key)
                || !scan
                    .completed_root_keys
                    .iter()
                    .any(|root_key| path_key_is_within_root(&file.path_key, root_key))
                || file.availability == FileStatus::Missing.as_database_value()
            {
                continue;
            }

            let mut active_model = movie_file::ActiveModel::from(file);
            active_model.availability = Set(FileStatus::Missing.as_database_value().to_owned());
            active_model.update(&self.transaction)?;
            files_marked_missing += 1;
        }

        Ok(files_marked_missing)
    }

    pub fn apply_tv_scan(&mut self, scan: &TvScanOutcome) -> Result<usize, LibraryError> {
        for episode in &scan.episodes {
            upsert_episode_file_in(&self.transaction, episode)?;
        }

        let existing_files = tv_episode_file::Entity::find().all(&self.transaction)?;
        let mut files_marked_missing = 0;

        for file in existing_files {
            if scan.seen_path_keys.contains(&file.path_key)
                || !scan
                    .completed_root_keys
                    .iter()
                    .any(|root_key| path_key_is_within_root(&file.path_key, root_key))
                || file.availability == FileStatus::Missing.as_database_value()
            {
                continue;
            }

            let mut active_model = tv_episode_file::ActiveModel::from(file);
            active_model.availability = Set(FileStatus::Missing.as_database_value().to_owned());
            active_model.update(&self.transaction)?;
            files_marked_missing += 1;
        }

        Ok(files_marked_missing)
    }
}

impl LibraryDatabase {
    pub fn open(path: &Path) -> Result<Self, LibraryError> {
        let absolute_path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir()?.join(path)
        };
        let file_url =
            Url::from_file_path(absolute_path).map_err(|_| LibraryError::InvalidPathEncoding)?;
        let connection = Database::connect(format!("sqlite://{}?mode=rwc", file_url.path()))?;
        connection.execute_unprepared("PRAGMA foreign_keys = ON")?;
        migrate(&connection)?;

        Ok(Self { connection })
    }

    pub fn begin_unit_of_work(&mut self) -> Result<LibraryUnitOfWork, LibraryError> {
        Ok(LibraryUnitOfWork {
            transaction: self.connection.begin()?,
        })
    }

    pub fn list_roots(&self, media_type: MediaType) -> Result<Vec<LibraryRoot>, LibraryError> {
        library_root::Entity::find()
            .filter(library_root::Column::MediaType.eq(media_type.as_database_value()))
            .order_by_asc(library_root::Column::PathKey)
            .all(&self.connection)?
            .into_iter()
            .map(library_root_from_model)
            .collect()
    }

    pub fn add_root(
        &self,
        path: &Path,
        media_type: MediaType,
    ) -> Result<LibraryRoot, LibraryError> {
        let (normalized, key) = normalized_path(path)?;
        let existing = library_root::Entity::find()
            .filter(library_root::Column::PathKey.eq(key.clone()))
            .one(&self.connection)?;

        let root = match existing {
            Some(root) => root,
            None => library_root::ActiveModel {
                path: Set(normalized),
                path_key: Set(key),
                media_type: Set(media_type.as_database_value().to_owned()),
                ..Default::default()
            }
            .insert(&self.connection)?,
        };
        let root = library_root_from_model(root)?;

        if root.media_type == media_type {
            Ok(root)
        } else {
            Err(LibraryError::RootTypeConflict {
                path: root.path,
                existing: root.media_type.as_database_value(),
                requested: media_type.as_database_value(),
            })
        }
    }

    pub fn remove_root(&self, path: &Path, media_type: MediaType) -> Result<(), LibraryError> {
        let (_, key) = normalized_path(path)?;
        library_root::Entity::delete_many()
            .filter(library_root::Column::PathKey.eq(key))
            .filter(library_root::Column::MediaType.eq(media_type.as_database_value()))
            .exec(&self.connection)?;
        Ok(())
    }

    pub fn list_movie_files(&self) -> Result<Vec<MediaFile>, LibraryError> {
        movie_file::Entity::find()
            .order_by_asc(Expr::cust("filename COLLATE NOCASE"))
            .order_by_asc(movie_file::Column::PathKey)
            .all(&self.connection)?
            .into_iter()
            .map(media_file_from_movie_model)
            .collect()
    }

    pub fn list_tv_shows(&self) -> Result<Vec<TvShow>, LibraryError> {
        Ok(tv_show::Entity::find()
            .order_by_asc(Expr::cust("title COLLATE NOCASE"))
            .all(&self.connection)?
            .into_iter()
            .map(tv_show_summary_from_model)
            .collect())
    }

    pub fn get_tv_show(&self, show_id: i64) -> Result<Option<TvShowDetails>, LibraryError> {
        let Some(show_model) = tv_show::Entity::find_by_id(show_id).one(&self.connection)? else {
            return Ok(None);
        };
        let mut show = TvShowDetails {
            id: show_model.id,
            title: show_model.title,
            overview: show_model.overview,
            poster_path: show_model.poster_path,
            backdrop_path: show_model.backdrop_path,
            rating: show_model.rating,
            seasons: Vec::new(),
        };

        let hierarchy_rows = self
            .connection
            .query_all_raw(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT s.id AS season_id, s.season_number,
                    e.id AS episode_id, e.episode_number, e.title, e.overview
             FROM tv_seasons AS s
             LEFT JOIN tv_episodes AS e ON e.season_id = s.id
             WHERE s.show_id = ?
             ORDER BY s.season_number, e.episode_number",
                vec![show_id.into()],
            ))?;

        let mut season_indices = HashMap::new();
        let mut episode_indices = HashMap::new();
        for row in hierarchy_rows {
            let season_id: i64 = row.try_get("", "season_id")?;
            let season_number = stored_number(row.try_get("", "season_number")?, "season_number")?;
            let season_index = if let Some(index) = season_indices.get(&season_id) {
                *index
            } else {
                let index = show.seasons.len();
                show.seasons.push(Season {
                    season_number,
                    episodes: Vec::new(),
                });
                season_indices.insert(season_id, index);
                index
            };

            let episode_id: Option<i64> = row.try_get("", "episode_id")?;
            if let Some(id) = episode_id {
                let episode_number =
                    stored_number(row.try_get("", "episode_number")?, "episode_number")?;
                let episode = Episode {
                    id,
                    season_number,
                    episode_number,
                    title: row.try_get("", "title")?,
                    overview: row.try_get("", "overview")?,
                    files: Vec::new(),
                };
                let episode_index = show.seasons[season_index].episodes.len();
                episode_indices.insert(id, (season_index, episode_index));
                show.seasons[season_index].episodes.push(episode);
            }
        }

        let file_rows = self
            .connection
            .query_all_raw(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT f.id AS file_id, f.path, f.filename, f.file_size_bytes,
                    f.availability, e.id AS episode_id
             FROM tv_episode_files AS f
             JOIN tv_episodes AS e ON e.id = f.episode_id
             JOIN tv_seasons AS s ON s.id = e.season_id
             WHERE s.show_id = ?
             ORDER BY s.season_number, e.episode_number,
                      f.filename COLLATE NOCASE, f.path_key",
                vec![show_id.into()],
            ))?;

        for row in file_rows {
            let episode_id: i64 = row.try_get("", "episode_id")?;
            let (season_index, episode_index) = episode_indices.get(&episode_id).copied().ok_or(
                LibraryError::InconsistentLibraryRelationship(
                    "episode file without loaded episode",
                ),
            )?;
            show.seasons[season_index].episodes[episode_index]
                .files
                .push(media_file_from_query_result(&row, "file_id")?);
        }

        Ok(Some(show))
    }

    pub fn set_movie_file_availability(
        &self,
        path: &Path,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        let (_, key) = normalized_path(path)?;
        let model = movie_file::Entity::find()
            .filter(movie_file::Column::PathKey.eq(key))
            .one(&self.connection)?;
        if let Some(model) = model {
            let mut active_model = movie_file::ActiveModel::from(model);
            active_model.availability = Set(availability.as_database_value().to_owned());
            active_model.update(&self.connection)?;
        }
        Ok(())
    }

    pub fn set_tv_episode_file_availability(
        &self,
        path: &Path,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        let (_, key) = normalized_path(path)?;
        let model = tv_episode_file::Entity::find()
            .filter(tv_episode_file::Column::PathKey.eq(key))
            .one(&self.connection)?;
        if let Some(model) = model {
            let mut active_model = tv_episode_file::ActiveModel::from(model);
            active_model.availability = Set(availability.as_database_value().to_owned());
            active_model.update(&self.connection)?;
        }
        Ok(())
    }

    #[cfg(test)]
    fn upsert_movie_file(
        &self,
        path: &Path,
        file_size_bytes: Option<u64>,
        availability: FileStatus,
    ) -> Result<MediaFile, LibraryError> {
        upsert_movie_file_in(&self.connection, path, file_size_bytes, availability)
    }

    pub fn apply_scan(&mut self, scan: &ScanOutcome) -> Result<usize, LibraryError> {
        let mut unit_of_work = self.begin_unit_of_work()?;
        let files_marked_missing = unit_of_work.apply_movie_scan(scan)?;
        unit_of_work.commit()?;
        Ok(files_marked_missing)
    }

    pub fn apply_tv_scan(&mut self, scan: &TvScanOutcome) -> Result<usize, LibraryError> {
        let mut unit_of_work = self.begin_unit_of_work()?;
        let files_marked_missing = unit_of_work.apply_tv_scan(scan)?;
        unit_of_work.commit()?;
        Ok(files_marked_missing)
    }

    #[cfg(test)]
    fn schema_version(&self) -> Result<i64, LibraryError> {
        schema_version(&self.connection)
    }
}

impl LibraryRepository {
    pub fn open(path: &Path) -> Result<Self, LibraryError> {
        let database_path = path.to_path_buf();
        let (job_sender, job_receiver) = mpsc::channel::<DatabaseJob>();
        let (startup_sender, startup_receiver) = mpsc::channel::<Result<(), LibraryError>>();

        thread::Builder::new()
            .name("loomi-library-database".to_owned())
            .spawn(move || match LibraryDatabase::open(&database_path) {
                Ok(mut database) => {
                    if startup_sender.send(Ok(())).is_ok() {
                        for job in job_receiver {
                            job(&mut database);
                        }
                    }
                }
                Err(error) => {
                    let _ = startup_sender.send(Err(error));
                }
            })?;

        match startup_receiver
            .recv()
            .map_err(|_| LibraryError::DatabaseWorkerUnavailable)?
        {
            Ok(()) => Ok(Self { worker: job_sender }),
            Err(error) => Err(error),
        }
    }

    fn call<R, F>(&self, operation: F) -> Result<R, LibraryError>
    where
        R: Send + 'static,
        F: FnOnce(&mut LibraryDatabase) -> Result<R, LibraryError> + Send + 'static,
    {
        let (response_sender, response_receiver) = mpsc::channel();
        self.worker
            .send(Box::new(move |database| {
                let _ = response_sender.send(operation(database));
            }))
            .map_err(|_| LibraryError::DatabaseWorkerUnavailable)?;
        response_receiver
            .recv()
            .map_err(|_| LibraryError::DatabaseWorkerUnavailable)?
    }

    pub fn list_roots(&self, media_type: MediaType) -> Result<Vec<LibraryRoot>, LibraryError> {
        self.call(move |database| database.list_roots(media_type))
    }

    pub fn add_root(
        &self,
        path: &Path,
        media_type: MediaType,
    ) -> Result<LibraryRoot, LibraryError> {
        let path = path.to_path_buf();
        self.call(move |database| database.add_root(&path, media_type))
    }

    pub fn remove_root(&self, path: &Path, media_type: MediaType) -> Result<(), LibraryError> {
        let path = path.to_path_buf();
        self.call(move |database| database.remove_root(&path, media_type))
    }

    pub fn list_movie_files(&self) -> Result<Vec<MediaFile>, LibraryError> {
        self.call(|database| database.list_movie_files())
    }

    pub fn list_tv_shows(&self) -> Result<Vec<TvShow>, LibraryError> {
        self.call(|database| database.list_tv_shows())
    }

    pub fn get_tv_show(&self, show_id: i64) -> Result<Option<TvShowDetails>, LibraryError> {
        self.call(move |database| database.get_tv_show(show_id))
    }

    pub fn set_movie_file_availability(
        &self,
        path: &Path,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        let path = path.to_path_buf();
        self.call(move |database| database.set_movie_file_availability(&path, availability))
    }

    pub fn set_tv_episode_file_availability(
        &self,
        path: &Path,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        let path = path.to_path_buf();
        self.call(move |database| database.set_tv_episode_file_availability(&path, availability))
    }

    #[cfg(test)]
    fn upsert_movie_file(
        &self,
        path: &Path,
        file_size_bytes: Option<u64>,
        availability: FileStatus,
    ) -> Result<MediaFile, LibraryError> {
        let path = path.to_path_buf();
        self.call(move |database| database.upsert_movie_file(&path, file_size_bytes, availability))
    }

    pub fn apply_scan(&mut self, scan: ScanOutcome) -> Result<usize, LibraryError> {
        self.call(move |database| database.apply_scan(&scan))
    }

    pub fn apply_tv_scan(&mut self, scan: TvScanOutcome) -> Result<usize, LibraryError> {
        self.call(move |database| database.apply_tv_scan(&scan))
    }

    #[cfg(test)]
    fn schema_version(&self) -> Result<i64, LibraryError> {
        self.call(|database| database.schema_version())
    }

    #[cfg(test)]
    fn execute_statement_for_test(&self, statement: Statement) -> Result<(), LibraryError> {
        self.call(move |database| {
            database.connection.execute_raw(statement)?;
            Ok(())
        })
    }
}

fn upsert_movie_file_in<C: ConnectionTrait>(
    connection: &C,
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

    let existing = movie_file::Entity::find()
        .filter(movie_file::Column::PathKey.eq(key.clone()))
        .one(connection)?;
    let model = match existing {
        Some(model) => {
            let mut active_model = movie_file::ActiveModel::from(model);
            active_model.filename = Set(filename);
            active_model.file_size_bytes = Set(file_size_bytes);
            active_model.availability = Set(availability.as_database_value().to_owned());
            active_model.update(connection)?
        }
        None => movie_file::ActiveModel {
            path: Set(normalized),
            path_key: Set(key),
            filename: Set(filename),
            file_size_bytes: Set(file_size_bytes),
            availability: Set(availability.as_database_value().to_owned()),
            ..Default::default()
        }
        .insert(connection)?,
    };

    media_file_from_movie_model(model)
}

fn upsert_episode_file_in<C: ConnectionTrait>(
    connection: &C,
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

    let show = match tv_show::Entity::find()
        .filter(tv_show::Column::TitleKey.eq(title_key.clone()))
        .one(connection)?
    {
        Some(show) => show,
        None => tv_show::ActiveModel {
            title: Set(episode.show_title.clone()),
            title_key: Set(title_key),
            ..Default::default()
        }
        .insert(connection)?,
    };

    let season = match tv_season::Entity::find()
        .filter(tv_season::Column::ShowId.eq(show.id))
        .filter(tv_season::Column::SeasonNumber.eq(i64::from(episode.season_number)))
        .one(connection)?
    {
        Some(season) => season,
        None => tv_season::ActiveModel {
            show_id: Set(show.id),
            season_number: Set(i64::from(episode.season_number)),
            ..Default::default()
        }
        .insert(connection)?,
    };

    let stored_episode = match tv_episode::Entity::find()
        .filter(tv_episode::Column::SeasonId.eq(season.id))
        .filter(tv_episode::Column::EpisodeNumber.eq(i64::from(episode.episode_number)))
        .one(connection)?
    {
        Some(episode) => episode,
        None => tv_episode::ActiveModel {
            season_id: Set(season.id),
            episode_number: Set(i64::from(episode.episode_number)),
            title: Set(format!("Episode {}", episode.episode_number)),
            ..Default::default()
        }
        .insert(connection)?,
    };

    let existing_file = tv_episode_file::Entity::find()
        .filter(tv_episode_file::Column::PathKey.eq(path_key.clone()))
        .one(connection)?;
    match existing_file {
        Some(file) => {
            let mut active_model = tv_episode_file::ActiveModel::from(file);
            active_model.episode_id = Set(stored_episode.id);
            active_model.path = Set(episode.path.clone());
            active_model.filename = Set(filename);
            active_model.file_size_bytes = Set(Some(file_size_bytes));
            active_model.availability = Set(FileStatus::Available.as_database_value().to_owned());
            active_model.update(connection)?;
        }
        None => {
            tv_episode_file::ActiveModel {
                episode_id: Set(stored_episode.id),
                path: Set(episode.path.clone()),
                path_key: Set(path_key),
                filename: Set(filename),
                file_size_bytes: Set(Some(file_size_bytes)),
                availability: Set(FileStatus::Available.as_database_value().to_owned()),
                ..Default::default()
            }
            .insert(connection)?;
        }
    }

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

fn migrate(connection: &DatabaseConnection) -> Result<(), LibraryError> {
    let current_version = schema_version(connection)?;
    if current_version > SCHEMA_VERSION {
        return Err(LibraryError::UnsupportedSchemaVersion {
            found: current_version,
            supported: SCHEMA_VERSION,
        });
    }

    if current_version < 1 {
        let transaction = connection.begin()?;
        transaction.execute_unprepared(INITIAL_SCHEMA)?;
        transaction.execute_unprepared("PRAGMA user_version = 1")?;
        transaction.commit()?;
    }

    if current_version < 2 {
        let transaction = connection.begin()?;
        transaction.execute_unprepared(TV_SHOW_SCHEMA)?;
        transaction.execute_unprepared("PRAGMA user_version = 2")?;
        transaction.commit()?;
    }

    Ok(())
}

fn schema_version(connection: &DatabaseConnection) -> Result<i64, LibraryError> {
    let row = connection
        .query_one_raw(Statement::from_string(
            DbBackend::Sqlite,
            "PRAGMA user_version".to_owned(),
        ))?
        .ok_or(LibraryError::SchemaVersionUnavailable)?;
    Ok(row.try_get_by_index(0)?)
}

fn media_file_from_movie_model(model: movie_file::Model) -> Result<MediaFile, LibraryError> {
    media_file_from_values(
        model.id,
        model.path,
        model.filename,
        model.file_size_bytes,
        model.availability,
    )
}

fn media_file_from_query_result(
    row: &QueryResult,
    id_column: &str,
) -> Result<MediaFile, LibraryError> {
    media_file_from_values(
        row.try_get("", id_column)?,
        row.try_get("", "path")?,
        row.try_get("", "filename")?,
        row.try_get("", "file_size_bytes")?,
        row.try_get("", "availability")?,
    )
}

fn media_file_from_values(
    id: i64,
    path: String,
    filename: String,
    size: Option<i64>,
    availability_value: String,
) -> Result<MediaFile, LibraryError> {
    let file_size_bytes = size
        .map(|value| u64::try_from(value).map_err(|_| LibraryError::FileSizeOutOfRange))
        .transpose()?;
    let availability = FileStatus::from_database_value(&availability_value)
        .ok_or_else(|| LibraryError::InvalidAvailability(availability_value))?;

    Ok(MediaFile {
        id,
        path,
        filename,
        file_size_bytes,
        availability,
    })
}

fn library_root_from_model(model: library_root::Model) -> Result<LibraryRoot, LibraryError> {
    let media_type = MediaType::from_database_value(&model.media_type)
        .ok_or_else(|| LibraryError::InvalidMediaType(model.media_type))?;
    Ok(LibraryRoot {
        id: model.id,
        path: model.path,
        media_type,
    })
}

fn tv_show_summary_from_model(model: tv_show::Model) -> TvShow {
    TvShow {
        id: model.id,
        title: model.title,
        overview: model.overview,
        poster_path: model.poster_path,
        backdrop_path: model.backdrop_path,
        rating: model.rating,
    }
}

fn stored_number(value: i64, field: &'static str) -> Result<u32, LibraryError> {
    u32::try_from(value).map_err(|_| LibraryError::InvalidStoredNumber { field, value })
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    use rusqlite::params;
    use tempfile::tempdir;

    use super::*;
    use crate::test_support::TestFixture;

    fn database_path(directory: &Path) -> PathBuf {
        directory.join(TestFixture::LibraryDatabaseFilename.as_str())
    }

    #[test]
    fn tv_show_details_loads_relationships_and_preserves_empty_children() {
        let directory = tempdir().unwrap();
        let mut repository = LibraryRepository::open(&database_path(directory.path())).unwrap();
        let scan = TvScanOutcome {
            episodes: vec![
                ScannedEpisode {
                    show_title: "Example Show".to_owned(),
                    season_number: 1,
                    episode_number: 2,
                    path: "/tv/Example.Show.S01E02.mkv".to_owned(),
                    file_size_bytes: 200,
                },
                ScannedEpisode {
                    show_title: "Example Show".to_owned(),
                    season_number: 1,
                    episode_number: 1,
                    path: "/tv/Example.Show.S01E01-B.mkv".to_owned(),
                    file_size_bytes: 110,
                },
                ScannedEpisode {
                    show_title: "Example Show".to_owned(),
                    season_number: 1,
                    episode_number: 1,
                    path: "/tv/Example.Show.S01E01-A.mkv".to_owned(),
                    file_size_bytes: 100,
                },
                ScannedEpisode {
                    show_title: "Example Show".to_owned(),
                    season_number: 0,
                    episode_number: 0,
                    path: "/tv/Example.Show.S00E00.mkv".to_owned(),
                    file_size_bytes: 50,
                },
            ],
            ..TvScanOutcome::default()
        };
        repository.apply_tv_scan(scan).unwrap();

        let show_id = repository.list_tv_shows().unwrap()[0].id;
        repository
            .execute_statement_for_test(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT INTO tv_episodes (season_id, episode_number, title)
                 SELECT id, 3, 'Episode 3' FROM tv_seasons
                 WHERE show_id = ? AND season_number = 1",
                vec![show_id.into()],
            ))
            .unwrap();
        repository
            .execute_statement_for_test(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT INTO tv_seasons (show_id, season_number) VALUES (?, 4)",
                vec![show_id.into()],
            ))
            .unwrap();

        let show = repository.get_tv_show(show_id).unwrap().unwrap();

        assert_eq!(
            show.seasons
                .iter()
                .map(|season| season.season_number)
                .collect::<Vec<_>>(),
            vec![0, 1, 4]
        );

        let season_one = show.find_season(1).unwrap();
        assert_eq!(
            season_one
                .episodes
                .iter()
                .map(|episode| episode.episode_number)
                .collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        assert_eq!(
            season_one
                .find_episode(1)
                .unwrap()
                .files()
                .iter()
                .map(|file| file.filename.as_str())
                .collect::<Vec<_>>(),
            vec!["Example.Show.S01E01-A.mkv", "Example.Show.S01E01-B.mkv"]
        );
        assert!(season_one.find_episode(3).unwrap().files().is_empty());
        assert!(show.find_season(4).unwrap().episodes().is_empty());
    }

    #[test]
    fn tv_scan_rolls_back_prior_rows_when_a_later_path_is_invalid() {
        let directory = tempdir().unwrap();
        let mut repository = LibraryRepository::open(&database_path(directory.path())).unwrap();
        let scan = TvScanOutcome {
            episodes: vec![
                ScannedEpisode {
                    show_title: "Example Show".to_owned(),
                    season_number: 1,
                    episode_number: 1,
                    path: "/tv/Example.Show.S01E01.mkv".to_owned(),
                    file_size_bytes: 100,
                },
                ScannedEpisode {
                    show_title: "Example Show".to_owned(),
                    season_number: 1,
                    episode_number: 2,
                    path: "/".to_owned(),
                    file_size_bytes: 200,
                },
            ],
            ..TvScanOutcome::default()
        };

        let error = repository.apply_tv_scan(scan).unwrap_err();

        assert!(matches!(error, LibraryError::MissingFileName));
        assert!(repository.list_tv_shows().unwrap().is_empty());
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
        let marked_missing = repository.apply_scan(scanned).unwrap();
        assert_eq!(marked_missing, 0);

        fs::remove_file(&existing_path).unwrap();
        let incomplete = super::super::scanner::ScanOutcome {
            roots_total: 1,
            ..super::super::scanner::ScanOutcome::default()
        };
        repository.apply_scan(incomplete).unwrap();
        assert_eq!(
            repository.list_movie_files().unwrap()[0].availability,
            FileStatus::Available
        );

        let completed =
            super::super::scanner::scan_roots(&repository.list_roots(MediaType::Movie).unwrap());
        let marked_missing = repository.apply_scan(completed).unwrap();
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
    fn repository_connection_enforces_tv_parent_foreign_keys() {
        let directory = tempdir().unwrap();
        let repository = LibraryRepository::open(&database_path(directory.path())).unwrap();

        let result = repository.execute_statement_for_test(Statement::from_string(
            DbBackend::Sqlite,
            "INSERT INTO tv_seasons (show_id, season_number) VALUES (999, 0)".to_owned(),
        ));

        assert!(result.is_err(), "a season without a show must be rejected");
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
