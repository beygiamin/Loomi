use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::mpsc::{self, Sender},
    thread,
};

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

pub struct LibraryUnitOfWork {
    transaction: DatabaseTransaction,
}

impl LibraryUnitOfWork {
    /// Commits all mutations made through this unit of work.
    ///
    /// # Returns
    /// `Ok(())` when the transaction commits successfully.
    ///
    /// # Errors
    /// Returns a database error when committing the transaction fails.
    pub fn commit(self) -> Result<(), LibraryError> {
        self.transaction.commit()?;
        Ok(())
    }

    /// Applies a movie scan and marks absent files missing only in completed roots.
    ///
    /// # Arguments
    /// * `scan` - Discovered movie files and completed-root metadata.
    ///
    /// # Returns
    /// The number of files newly marked missing.
    ///
    /// # Errors
    /// Returns a database error if any scan mutation fails.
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

    /// Applies a TV scan and marks absent episode files missing in completed roots.
    ///
    /// # Arguments
    /// * `scan` - Parsed episodes and completed-root metadata.
    ///
    /// # Returns
    /// The number of episode files newly marked missing.
    ///
    /// # Errors
    /// Returns a database or data-conversion error if any mutation fails.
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
    /// Opens a database connection, enables foreign keys, and applies migrations.
    ///
    /// # Arguments
    /// * `path` - Filesystem path of the SQLite database.
    ///
    /// # Returns
    /// An initialized database wrapper.
    ///
    /// # Errors
    /// Returns an error if the path, connection, schema, or migration is invalid.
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

    /// Begins a transaction for a sequence of library mutations.
    ///
    /// # Returns
    /// A unit of work that commits or rolls back the transaction.
    ///
    /// # Errors
    /// Returns a database error if a transaction cannot be started.
    pub fn begin_unit_of_work(&mut self) -> Result<LibraryUnitOfWork, LibraryError> {
        Ok(LibraryUnitOfWork {
            transaction: self.connection.begin()?,
        })
    }

    /// Lists roots for the requested media kind in normalized path order.
    ///
    /// # Arguments
    /// * `media_type` - Kind of media roots to return.
    ///
    /// # Returns
    /// Matching root records.
    ///
    /// # Errors
    /// Returns a database or conversion error if a root cannot be read.
    pub fn list_roots(&self, media_type: MediaType) -> Result<Vec<LibraryRoot>, LibraryError> {
        library_root::Entity::find()
            .filter(library_root::Column::MediaType.eq(media_type.as_database_value()))
            .order_by_asc(library_root::Column::PathKey)
            .all(&self.connection)?
            .into_iter()
            .map(library_root_from_model)
            .collect()
    }

    /// Registers a normalized root or returns its existing registration.
    ///
    /// # Arguments
    /// * `path` - Filesystem path of the root to register.
    /// * `media_type` - Kind of media stored under the root.
    ///
    /// # Returns
    /// The saved root record.
    ///
    /// # Errors
    /// Returns an error for storage failures, invalid paths, or media-kind conflicts.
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

    /// Removes a root registration without deleting indexed media files.
    ///
    /// # Arguments
    /// * `path` - Filesystem path of the root to remove.
    /// * `media_type` - Kind of media associated with the root.
    ///
    /// # Returns
    /// `Ok(())` after the matching registration is removed, if present.
    ///
    /// # Errors
    /// Returns a database or path-normalization error.
    pub fn remove_root(&self, path: &Path, media_type: MediaType) -> Result<(), LibraryError> {
        let (_, key) = normalized_path(path)?;
        library_root::Entity::delete_many()
            .filter(library_root::Column::PathKey.eq(key))
            .filter(library_root::Column::MediaType.eq(media_type.as_database_value()))
            .exec(&self.connection)?;
        Ok(())
    }

    /// Lists movie files ordered by filename and normalized path.
    ///
    /// # Returns
    /// All persisted movie-file records.
    ///
    /// # Errors
    /// Returns a database or stored-value conversion error.
    pub fn list_movie_files(&self) -> Result<Vec<MediaFile>, LibraryError> {
        movie_file::Entity::find()
            .order_by_asc(Expr::cust("filename COLLATE NOCASE"))
            .order_by_asc(movie_file::Column::PathKey)
            .all(&self.connection)?
            .into_iter()
            .map(media_file_from_movie_model)
            .collect()
    }

    /// Lists TV-show summaries ordered by title.
    ///
    /// # Returns
    /// All persisted show summaries.
    ///
    /// # Errors
    /// Returns a database error if the query fails.
    pub fn list_tv_shows(&self) -> Result<Vec<TvShow>, LibraryError> {
        Ok(tv_show::Entity::find()
            .order_by_asc(Expr::cust("title COLLATE NOCASE"))
            .all(&self.connection)?
            .into_iter()
            .map(tv_show_summary_from_model)
            .collect())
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
    /// Returns a database or relationship-conversion error.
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

    /// Updates a movie file's persisted availability when the path is registered.
    ///
    /// # Arguments
    /// * `path` - Path used to identify the movie file.
    /// * `availability` - New availability state to store.
    ///
    /// # Returns
    /// `Ok(())` whether or not a matching file exists.
    ///
    /// # Errors
    /// Returns a database or path-normalization error.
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

    /// Updates a TV episode file's persisted availability when its path is registered.
    ///
    /// # Arguments
    /// * `path` - Path used to identify the episode file.
    /// * `availability` - New availability state to store.
    ///
    /// # Returns
    /// `Ok(())` whether or not a matching file exists.
    ///
    /// # Errors
    /// Returns a database or path-normalization error.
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
/// Applies a movie scan in a single transaction.
    ///
    /// # Arguments
    /// * `scan` - Discovered movie files and completed-root metadata.
    ///
    /// # Returns
    /// The number of files newly marked missing.
    ///
    /// # Errors
    /// Returns an error if the transaction or any scan mutation fails.
    pub fn apply_scan(&mut self, scan: &ScanOutcome) -> Result<usize, LibraryError> {
        let mut unit_of_work = self.begin_unit_of_work()?;
        let files_marked_missing = unit_of_work.apply_movie_scan(scan)?;
        unit_of_work.commit()?;
        Ok(files_marked_missing)
    }

    /// Applies a TV scan in a single transaction.
    ///
    /// # Arguments
    /// * `scan` - Parsed episodes and completed-root metadata.
    ///
    /// # Returns
    /// The number of episode files newly marked missing.
    ///
    /// # Errors
    /// Returns an error if the transaction or any scan mutation fails.
    pub fn apply_tv_scan(&mut self, scan: &TvScanOutcome) -> Result<usize, LibraryError> {
        let mut unit_of_work = self.begin_unit_of_work()?;
        let files_marked_missing = unit_of_work.apply_tv_scan(scan)?;
        unit_of_work.commit()?;
        Ok(files_marked_missing)
    }
}

impl LibraryRepository {
    /// Opens library storage on a dedicated database worker thread.
    ///
    /// # Arguments
    /// * `path` - Filesystem path of the SQLite database.
    ///
    /// # Returns
    /// A repository that sends database operations to the worker.
    ///
    /// # Errors
    /// Returns an error if the worker cannot start or database initialization fails.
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

    /// Sends one operation to the database worker and waits for its result.
    ///
    /// # Arguments
    /// * `operation` - Database operation to execute on the worker.
    ///
    /// # Returns
    /// The operation's result.
    ///
    /// # Errors
    /// Returns an error if the worker channel closes or the operation fails.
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

    /// Lists roots for the requested media kind.
    ///
    /// # Arguments
    /// * `media_type` - Kind of media roots to return.
    ///
    /// # Returns
    /// Matching root records.
    ///
    /// # Errors
    /// Returns a database or conversion error.
    pub fn list_roots(&self, media_type: MediaType) -> Result<Vec<LibraryRoot>, LibraryError> {
        self.call(move |database| database.list_roots(media_type))
    }

    /// Registers a media root or returns its existing registration.
    ///
    /// # Arguments
    /// * `path` - Filesystem path of the root to register.
    /// * `media_type` - Kind of media stored under the root.
    ///
    /// # Returns
    /// The saved root record.
    ///
    /// # Errors
    /// Returns an error for storage failures, invalid paths, or media-kind conflicts.
    pub fn add_root(
        &self,
        path: &Path,
        media_type: MediaType,
    ) -> Result<LibraryRoot, LibraryError> {
        let path = path.to_path_buf();
        self.call(move |database| database.add_root(&path, media_type))
    }

    /// Removes a root registration without deleting indexed media files.
    ///
    /// # Arguments
    /// * `path` - Filesystem path of the root to remove.
    /// * `media_type` - Kind of media associated with the root.
    ///
    /// # Returns
    /// `Ok(())` after the removal request completes.
    ///
    /// # Errors
    /// Returns a database or path-normalization error.
    pub fn remove_root(&self, path: &Path, media_type: MediaType) -> Result<(), LibraryError> {
        let path = path.to_path_buf();
        self.call(move |database| database.remove_root(&path, media_type))
    }

    /// Lists persisted movie files.
    ///
    /// # Returns
    /// All stored movie-file records.
    ///
    /// # Errors
    /// Returns a database or conversion error.
    pub fn list_movie_files(&self) -> Result<Vec<MediaFile>, LibraryError> {
        self.call(|database| database.list_movie_files())
    }

    /// Lists persisted TV-show summaries.
    ///
    /// # Returns
    /// All stored show summaries.
    ///
    /// # Errors
    /// Returns a database error.
    pub fn list_tv_shows(&self) -> Result<Vec<TvShow>, LibraryError> {
        self.call(|database| database.list_tv_shows())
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
    /// Returns a database or relationship-conversion error.
    pub fn get_tv_show(&self, show_id: i64) -> Result<Option<TvShowDetails>, LibraryError> {
        self.call(move |database| database.get_tv_show(show_id))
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
    /// Returns a database or path-normalization error.
    pub fn set_movie_file_availability(
        &self,
        path: &Path,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        let path = path.to_path_buf();
        self.call(move |database| database.set_movie_file_availability(&path, availability))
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
    /// Returns a database or path-normalization error.
    pub fn set_tv_episode_file_availability(
        &self,
        path: &Path,
        availability: FileStatus,
    ) -> Result<(), LibraryError> {
        let path = path.to_path_buf();
        self.call(move |database| database.set_tv_episode_file_availability(&path, availability))
    }
/// Applies a movie scan in a single transaction.
    ///
    /// # Arguments
    /// * `scan` - Discovered files and completed-root metadata.
    ///
    /// # Returns
    /// The number of files newly marked missing.
    ///
    /// # Errors
    /// Returns an error if the scan transaction fails.
    pub fn apply_scan(&mut self, scan: ScanOutcome) -> Result<usize, LibraryError> {
        self.call(move |database| database.apply_scan(&scan))
    }

    /// Applies a TV scan in a single transaction.
    ///
    /// # Arguments
    /// * `scan` - Parsed episodes and completed-root metadata.
    ///
    /// # Returns
    /// The number of episode files newly marked missing.
    ///
    /// # Errors
    /// Returns an error if the scan transaction fails.
    pub fn apply_tv_scan(&mut self, scan: TvScanOutcome) -> Result<usize, LibraryError> {
        self.call(move |database| database.apply_tv_scan(&scan))
    }
}

/// Inserts a movie-file record or updates the existing record for its path.
///
/// # Arguments
/// * `connection` - Database connection or transaction used for the mutation.
/// * `path` - Filesystem path of the movie file.
/// * `file_size_bytes` - Optional size to persist.
/// * `availability` - Availability state to persist.
///
/// # Returns
/// The saved media-file record.
///
/// # Errors
/// Returns an error for invalid paths, out-of-range sizes, or database failures.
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

/// Inserts or updates an episode file and its show, season, and episode records.
///
/// # Arguments
/// * `connection` - Database connection or transaction used for the mutation.
/// * `episode` - Parsed episode metadata and file path.
///
/// # Returns
/// `Ok(())` when all related records are persisted.
///
/// # Errors
/// Returns an error for invalid paths, out-of-range sizes, or database failures.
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

/// Checks whether a normalized path key refers to a root or its descendant.
///
/// # Arguments
/// * `path_key` - Key for the candidate file or directory.
/// * `root_key` - Key for the registered root.
///
/// # Returns
/// `true` when the candidate is the root or lies beneath it.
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

/// Applies any database migrations required by the current schema version.
///
/// # Arguments
/// * `connection` - Database connection to migrate.
///
/// # Returns
/// `Ok(())` when the schema is current.
///
/// # Errors
/// Returns an error when the schema is newer than supported or a migration fails.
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

/// Reads the SQLite schema version stored in `user_version`.
///
/// # Arguments
/// * `connection` - Database connection to query.
///
/// # Returns
/// The stored schema version.
///
/// # Errors
/// Returns an error when the pragma result is unavailable or invalid.
fn schema_version(connection: &DatabaseConnection) -> Result<i64, LibraryError> {
    let row = connection
        .query_one_raw(Statement::from_string(
            DbBackend::Sqlite,
            "PRAGMA user_version".to_owned(),
        ))?
        .ok_or(LibraryError::SchemaVersionUnavailable)?;
    Ok(row.try_get_by_index(0)?)
}

/// Converts a movie-file database model into the API media-file model.
///
/// # Arguments
/// * `model` - Persisted movie-file row.
///
/// # Returns
/// The corresponding media-file model.
///
/// # Errors
/// Returns an error when a stored field is outside the supported range.
fn media_file_from_movie_model(model: movie_file::Model) -> Result<MediaFile, LibraryError> {
    media_file_from_values(
        model.id,
        model.path,
        model.filename,
        model.file_size_bytes,
        model.availability,
    )
}

/// Converts selected query columns into a media-file model.
///
/// # Arguments
/// * `row` - Query result containing media-file columns.
/// * `id_column` - Name of the selected identifier column.
///
/// # Returns
/// The corresponding media-file model.
///
/// # Errors
/// Returns an error if a column is missing or its stored value is invalid.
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

/// Validates raw database values and constructs a media-file model.
///
/// # Arguments
/// * `id` - Stable file identifier.
/// * `path` - Stored filesystem path.
/// * `filename` - Stored filename.
/// * `size` - Optional stored file size.
/// * `availability_value` - Stored availability string.
///
/// # Returns
/// The corresponding media-file model.
///
/// # Errors
/// Returns an error when size or availability values are unsupported.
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

/// Converts a library-root database model into the API representation.
///
/// # Arguments
/// * `model` - Persisted library-root row.
///
/// # Returns
/// The corresponding library-root record.
///
/// # Errors
/// Returns an error when the stored media kind is invalid.
fn library_root_from_model(model: library_root::Model) -> Result<LibraryRoot, LibraryError> {
    let media_type = MediaType::from_database_value(&model.media_type)
        .ok_or_else(|| LibraryError::InvalidMediaType(model.media_type))?;
    Ok(LibraryRoot {
        id: model.id,
        path: model.path,
        media_type,
    })
}

/// Converts a show database model into a summary for the API.
///
/// # Arguments
/// * `model` - Persisted TV-show row.
///
/// # Returns
/// The corresponding TV-show summary.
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

/// Converts a stored signed number into the supported nonnegative range.
///
/// # Arguments
/// * `value` - Number loaded from the database.
/// * `field` - Name used to report conversion failures.
///
/// # Returns
/// The value as `u32`.
///
/// # Errors
/// Returns an error when the value is negative or exceeds the `u32` range.
fn stored_number(value: i64, field: &'static str) -> Result<u32, LibraryError> {
    u32::try_from(value).map_err(|_| LibraryError::InvalidStoredNumber { field, value })
}
