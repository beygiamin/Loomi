use sea_orm::DbErr;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LibraryError {
    #[error("database operation failed: {0}")]
    Database(#[from] DbErr),
    #[error("filesystem operation failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("unable to create the local library storage directory: {0}")]
    CreateStorageDirectory(#[source] std::io::Error),
    #[error("path is not valid UTF-8")]
    InvalidPathEncoding,
    #[error("movie file path must include a filename")]
    MissingFileName,
    #[error("file size exceeds the database integer range")]
    FileSizeOutOfRange,
    #[error("database schema version {found} is newer than supported version {supported}")]
    UnsupportedSchemaVersion { found: i64, supported: i64 },
    #[error("database did not return a SQLite schema version")]
    SchemaVersionUnavailable,
    #[error("stored {field} value is outside the supported range: {value}")]
    InvalidStoredNumber { field: &'static str, value: i64 },
    #[error("database contains an inconsistent library relationship: {0}")]
    InconsistentLibraryRelationship(&'static str),
    #[error("{0}")]
    StorageUnavailable(String),
    #[error("local library state lock was poisoned")]
    LockPoisoned,
    #[error("library database worker is unavailable")]
    DatabaseWorkerUnavailable,
    #[error("invalid stored availability value: {0}")]
    InvalidAvailability(String),
    #[error("invalid stored media type value: {0}")]
    InvalidMediaType(String),
    #[error("media folder '{path}' is already registered as {existing}, not {requested}")]
    RootTypeConflict {
        path: String,
        existing: &'static str,
        requested: &'static str,
    },
}
