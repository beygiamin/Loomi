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

#[cfg(test)]
mod tests {
    use super::Movie;
    use crate::media::{FileStatus, MediaFile};

    const MOVIE_ID: i64 = 7;
    const MOVIE_TITLE: &str = "Example Movie";
    const FIRST_FILE_ID: i64 = 12;
    const SECOND_FILE_ID: i64 = 34;
    const MISSING_FILE_ID: i64 = 99;
    const FIRST_FILE_NAME: &str = "first.mkv";
    const SECOND_FILE_NAME: &str = "second.mkv";
    const FIRST_FILE_PATH: &str = "movies/first.mkv";
    const SECOND_FILE_PATH: &str = "movies/second.mkv";
    const MISSING_FILE_PATH: &str = "movies/missing.mkv";

    #[test]
    fn find_file_selects_the_matching_id_and_returns_none_for_an_absent_id() {
        let movie = movie_with_files();
        let selected_file_id = movie.find_file(SECOND_FILE_ID).map(|file| file.id);
        let absent_file_id = movie.find_file(MISSING_FILE_ID).map(|file| file.id);

        assert_eq!(
            (selected_file_id, absent_file_id),
            (Some(SECOND_FILE_ID), None)
        );
    }

    #[test]
    fn find_file_by_path_selects_an_exact_match_and_rejects_an_absent_path() {
        let movie = movie_with_files();
        let selected_file_id = movie
            .find_file_by_path(SECOND_FILE_PATH)
            .map(|file| file.id);
        let absent_file_id = movie
            .find_file_by_path(MISSING_FILE_PATH)
            .map(|file| file.id);

        assert_eq!(
            (selected_file_id, absent_file_id),
            (Some(SECOND_FILE_ID), None)
        );
    }

    fn movie_with_files() -> Movie {
        Movie {
            id: MOVIE_ID,
            title: MOVIE_TITLE.to_owned(),
            release_year: None,
            movie_files: vec![
                media_file(FIRST_FILE_ID, FIRST_FILE_NAME, FIRST_FILE_PATH),
                media_file(SECOND_FILE_ID, SECOND_FILE_NAME, SECOND_FILE_PATH),
            ],
        }
    }

    fn media_file(id: i64, filename: &str, path: &str) -> MediaFile {
        MediaFile {
            id,
            path: path.to_owned(),
            filename: filename.to_owned(),
            file_size_bytes: None,
            availability: FileStatus::Available,
        }
    }
}
