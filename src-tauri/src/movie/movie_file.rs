use serde::{Deserialize, Serialize};

/// A movie file stored at one local path.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieFile {
    /// Stable database identifier for this file record.
    pub id: i64,
    /// Normalized absolute path to the file.
    pub path: String,
    /// File name at the end of [`Self::path`].
    pub filename: String,
    /// File size in bytes, when known.
    pub file_size_bytes: Option<u64>,
    /// Last persisted availability state.
    pub availability: FileStatus,
}

/// Whether the file at a [`MovieFile::path`] was last known to be accessible.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileStatus {
    /// The file was available during its last check.
    Available,
    /// The file was confirmed missing during its last check.
    Missing,
    /// The file's availability has not been determined.
    Unknown,
}

impl FileStatus {
    pub(crate) fn as_database_value(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Missing => "missing",
            Self::Unknown => "unknown",
        }
    }

    pub(crate) fn from_database_value(value: &str) -> Option<Self> {
        match value {
            "available" => Some(Self::Available),
            "missing" => Some(Self::Missing),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}
