use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaFile {
    pub id: i64,
    pub path: String,
    pub filename: String,
    pub file_size_bytes: Option<u64>,
    pub availability: FileStatus,
}

impl MediaFile {
    /// Checks whether the file was last recorded as available.
    ///
    /// # Returns
    /// `true` when the availability state is [`FileStatus::Available`].
    pub fn is_available(&self) -> bool {
        self.availability == FileStatus::Available
    }

    /// Checks whether the file was last recorded as missing.
    ///
    /// # Returns
    /// `true` when the availability state is [`FileStatus::Missing`].
    pub fn is_missing(&self) -> bool {
        self.availability == FileStatus::Missing
    }

    /// Finds a file by its stable identifier.
    ///
    /// # Arguments
    /// * `files` - Collection to search.
    /// * `id` - Identifier of the requested file.
    ///
    /// # Returns
    /// A reference to the matching file, or `None` when no file matches.
    pub fn find_by_id(files: &[Self], id: i64) -> Option<&Self> {
        files.iter().find(|file| file.id == id)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileStatus {
    Available,
    Missing,
    Unknown,
}

impl FileStatus {
    /// Converts the availability state to its database representation.
    ///
    /// # Returns
    /// The stable lowercase value stored in the database.
    pub(crate) fn as_database_value(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Missing => "missing",
            Self::Unknown => "unknown",
        }
    }

    /// Parses a database availability value.
    ///
    /// # Arguments
    /// * `value` - Stored availability string to parse.
    ///
    /// # Returns
    /// The matching state, or `None` for an unsupported value.
    pub(crate) fn from_database_value(value: &str) -> Option<Self> {
        match value {
            "available" => Some(Self::Available),
            "missing" => Some(Self::Missing),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}
