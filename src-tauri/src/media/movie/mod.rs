//! Film identities and path-specific local movie file records.

mod film;
mod open;

pub use super::MediaFile as MovieFile;
pub use film::Movie;
pub(crate) use open::open_movie_file;
