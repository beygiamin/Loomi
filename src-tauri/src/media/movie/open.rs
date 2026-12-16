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
