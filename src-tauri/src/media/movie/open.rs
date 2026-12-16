use std::{fs, io::ErrorKind, path::Path};

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum MovieOpenError {
    #[error(
        "Movie file '{path}' is unavailable because it no longer exists. Check whether it was moved or deleted."
    )]
    Missing { path: String },
    #[error(
        "Movie file '{path}' is unavailable because the path is not a file. Select a movie file instead of a folder."
    )]
    NotAFile { path: String },
    #[error(
        "Unable to access movie file '{path}': {source}. Check the file permissions and storage availability."
    )]
    Access {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error(
        "Unable to launch movie file '{path}' with the system's default application: {message}. Check that a default player is configured for this file type."
    )]
    Launch { path: String, message: String },
}

impl MovieOpenError {
    /// Reports whether the error proves the path is not an available file.
    ///
    /// # Returns
    /// `true` for missing paths and paths that are not files.
    pub(crate) fn confirms_unavailable(&self) -> bool {
        matches!(self, Self::Missing { .. } | Self::NotAFile { .. })
    }
}

/// Validates a movie path and passes an existing file to the supplied opener.
///
/// # Arguments
/// * `path` - Filesystem path of the movie file.
/// * `open` - Callback that launches the path with the system application.
///
/// # Returns
/// `Ok(())` when the callback opens the file successfully.
///
/// # Errors
/// Returns a specific error when the path is missing, is not a file, cannot be accessed, or fails to launch.
pub(crate) fn open_movie_file(
    path: &str,
    open: impl FnOnce(&str) -> Result<(), String>,
) -> Result<(), MovieOpenError> {
    match fs::metadata(Path::new(path)) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => {
            return Err(MovieOpenError::NotAFile {
                path: path.to_owned(),
            });
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Err(MovieOpenError::Missing {
                path: path.to_owned(),
            });
        }
        Err(error) => {
            return Err(MovieOpenError::Access {
                path: path.to_owned(),
                source: error,
            });
        }
    }

    open(path).map_err(|message| MovieOpenError::Launch {
        path: path.to_owned(),
        message,
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{open_movie_file, MovieOpenError};
    use crate::test_support::{TempDir, SAMPLE_MOVIE_FILE_NAME, TEST_MEDIA_ROOT_DIRECTORY_NAME};

    const MOVIE_CONTENTS: &[u8] = b"movie contents";
    const LAUNCH_FAILURE_MESSAGE: &str = "default player is unavailable";

    #[test]
    fn existing_movie_file_is_passed_to_the_opener() {
        let temp_dir = TempDir::new().unwrap();
        let movie_path = temp_dir
            .create_file(
                Path::new(TEST_MEDIA_ROOT_DIRECTORY_NAME).join(SAMPLE_MOVIE_FILE_NAME),
                MOVIE_CONTENTS,
            )
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let mut opened_paths = Vec::new();

        let result = open_movie_file(&movie_path, |path| {
            opened_paths.push(path.to_owned());
            Ok(())
        });

        assert!(result.is_ok());
        assert_eq!(opened_paths, vec![movie_path]);
    }

    #[test]
    fn missing_movie_files_return_an_unavailable_error_without_opening() {
        let temp_dir = TempDir::new().unwrap();
        let missing_path = temp_dir
            .path()
            .join(TEST_MEDIA_ROOT_DIRECTORY_NAME)
            .join(SAMPLE_MOVIE_FILE_NAME)
            .to_string_lossy()
            .into_owned();

        let error =
            open_movie_file(&missing_path, |_| Err(LAUNCH_FAILURE_MESSAGE.to_owned())).unwrap_err();

        assert!(matches!(
            error,
            MovieOpenError::Missing { ref path } if path == &missing_path
        ));
        assert!(error.confirms_unavailable());
    }

    #[test]
    fn directories_return_a_non_file_error_without_opening() {
        let temp_dir = TempDir::new().unwrap();
        let directory_path = temp_dir
            .create_dir(TEST_MEDIA_ROOT_DIRECTORY_NAME)
            .unwrap()
            .to_string_lossy()
            .into_owned();

        let error = open_movie_file(&directory_path, |_| Err(LAUNCH_FAILURE_MESSAGE.to_owned()))
            .unwrap_err();

        assert!(matches!(
            error,
            MovieOpenError::NotAFile { ref path } if path == &directory_path
        ));
        assert!(error.confirms_unavailable());
    }

    #[test]
    fn opener_failures_are_reported_with_the_original_path_and_message() {
        let temp_dir = TempDir::new().unwrap();
        let movie_path = temp_dir
            .create_file(
                Path::new(TEST_MEDIA_ROOT_DIRECTORY_NAME).join(SAMPLE_MOVIE_FILE_NAME),
                MOVIE_CONTENTS,
            )
            .unwrap()
            .to_string_lossy()
            .into_owned();

        let error =
            open_movie_file(&movie_path, |_| Err(LAUNCH_FAILURE_MESSAGE.to_owned())).unwrap_err();

        assert!(matches!(
            error,
            MovieOpenError::Launch { ref path, ref message }
                if path == &movie_path && message == LAUNCH_FAILURE_MESSAGE
        ));
        assert!(!error.confirms_unavailable());
    }
}
