use super::MovieFile;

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

impl Movie {
    pub fn files(&self) -> &[MovieFile] {
        &self.movie_files
    }

    pub fn find_file(&self, id: i64) -> Option<&MovieFile> {
        self.movie_files.iter().find(|file| file.id == id)
    }

    pub fn find_file_by_path(&self, path: &str) -> Option<&MovieFile> {
        self.movie_files.iter().find(|file| file.path == path)
    }
}
