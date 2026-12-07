//! Film identities and path-specific local movie file records.

mod film;
mod movie_file;
mod open;

pub use film::Movie;
pub use movie_file::{FileStatus, MovieFile};
pub(crate) use open::open_movie_file;
