use super::movie_file::MovieFile;

/// Provider-neutral film identity with its known local copies.
#[derive(Debug)]
pub struct Movie {
    /// Stable internal identifier.
    pub id: i64,
    /// Canonical title for the film.
    pub title: String,
    /// Release year, when known.
    pub release_year: Option<i32>,
    /// Files associated with this film.
    pub movie_files: Vec<MovieFile>,
}
