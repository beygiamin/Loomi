use std::path::{Component, Path, PathBuf};

use super::error::LibraryError;

/// Normalizes a path and derives the platform-specific comparison key.
///
/// # Arguments
/// * `path` - Path to convert to an absolute, lexically normalized form.
///
/// # Returns
/// The normalized path and a key used to compare paths in storage.
///
/// # Errors
/// Returns an error when the current directory cannot be read or the path is not UTF-8.
pub(crate) fn normalized_path(path: &Path) -> Result<(String, String), LibraryError> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };

    let mut normalized = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if normalized.file_name().is_some() {
                    normalized.pop();
                }
            }
            other => normalized.push(other.as_os_str()),
        }
    }

    let path = normalized
        .to_str()
        .ok_or(LibraryError::InvalidPathEncoding)?
        .to_owned();

    let key = if cfg!(any(target_os = "windows", target_os = "macos")) {
        path.to_lowercase()
    } else {
        path.clone()
    };

    Ok((path, key))
}
