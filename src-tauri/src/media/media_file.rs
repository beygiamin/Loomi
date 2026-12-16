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

#[cfg(test)]
mod tests {
    use super::FileStatus;

    const AVAILABLE_DATABASE_VALUE: &str = "available";
    const MISSING_DATABASE_VALUE: &str = "missing";
    const UNKNOWN_DATABASE_VALUE: &str = "unknown";
    const UNSUPPORTED_DATABASE_VALUE: &str = "processing";

    #[test]
    fn availability_database_values_remain_stable() {
        let database_values = [
            FileStatus::Available.as_database_value(),
            FileStatus::Missing.as_database_value(),
            FileStatus::Unknown.as_database_value(),
        ];

        assert_eq!(
            database_values,
            [
                AVAILABLE_DATABASE_VALUE,
                MISSING_DATABASE_VALUE,
                UNKNOWN_DATABASE_VALUE,
            ]
        );
    }

    #[test]
    fn database_availability_values_parse_to_their_statuses() {
        let parsed_values = [
            FileStatus::from_database_value(AVAILABLE_DATABASE_VALUE),
            FileStatus::from_database_value(MISSING_DATABASE_VALUE),
            FileStatus::from_database_value(UNKNOWN_DATABASE_VALUE),
            FileStatus::from_database_value(UNSUPPORTED_DATABASE_VALUE),
        ];

        assert_eq!(
            parsed_values,
            [
                Some(FileStatus::Available),
                Some(FileStatus::Missing),
                Some(FileStatus::Unknown),
                None,
            ]
        );
    }
}
