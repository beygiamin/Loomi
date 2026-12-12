use serde::{Deserialize, Serialize};

mod media_file;
pub mod movie;
pub mod tv_show;

pub use media_file::{FileStatus, MediaFile};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    Movie,
    TvShow,
}

impl MediaType {
    /// Converts the media kind to its database representation.
    ///
    /// # Returns
    /// The stable lowercase value stored in the database.
    pub(crate) fn as_database_value(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::TvShow => "tv_show",
        }
    }

    /// Parses a database media-kind value.
    ///
    /// # Arguments
    /// * `value` - Stored media-kind string to parse.
    ///
    /// # Returns
    /// The matching media kind, or `None` for an unsupported value.
    pub(crate) fn from_database_value(value: &str) -> Option<Self> {
        match value {
            "movie" => Some(Self::Movie),
            "tv_show" => Some(Self::TvShow),
            _ => None,
        }
    }
}
