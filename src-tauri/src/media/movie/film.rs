use super::MovieFile;

#[derive(Debug)]
pub struct Movie {
    pub id: i64,
    pub title: String,
    pub release_year: Option<i32>,
    pub movie_files: Vec<MovieFile>,
}

impl Movie {
    /// Returns the movie's local files as a slice.
    ///
    /// # Returns
    /// The local file records associated with this movie.
    pub fn files(&self) -> &[MovieFile] {
        &self.movie_files
    }

    /// Finds a local movie file by its stable identifier.
    ///
    /// # Arguments
    /// * `id` - Identifier of the file to find.
    ///
    /// # Returns
    /// The matching file, or `None` when the movie has no such file.
    pub fn find_file(&self, id: i64) -> Option<&MovieFile> {
        self.movie_files.iter().find(|file| file.id == id)
    }

    /// Finds a local movie file by its exact path.
    ///
    /// # Arguments
    /// * `path` - Path to match.
    ///
    /// # Returns
    /// The matching file, or `None` when the movie has no such file.
    pub fn find_file_by_path(&self, path: &str) -> Option<&MovieFile> {
        self.movie_files.iter().find(|file| file.path == path)
    }
}
