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
    pub(crate) fn as_database_value(self) -> &'static str {
        match self {
            Self::Movie => "movie",
            Self::TvShow => "tv_show",
        }
    }

    pub(crate) fn from_database_value(value: &str) -> Option<Self> {
        match value {
            "movie" => Some(Self::Movie),
            "tv_show" => Some(Self::TvShow),
            _ => None,
        }
    }
}
