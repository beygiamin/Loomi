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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_absolute_paths_lexically() {
        let current_dir = std::env::current_dir().unwrap();
        let path = current_dir.join("folder").join("..").join("movie.mkv");

        let (normalized, key) = normalized_path(&path).unwrap();
        let expected = current_dir.join("movie.mkv").to_string_lossy().to_string();

        assert_eq!(normalized, expected);
        assert_eq!(key, expected);
    }

    #[test]
    fn path_key_uses_the_selected_platform_case_policy() {
        let path = std::env::current_dir().unwrap().join("Movie.mkv");
        let alternate = std::env::current_dir().unwrap().join("movie.mkv");

        let (_, path_key) = normalized_path(&path).unwrap();
        let (_, alternate_key) = normalized_path(&alternate).unwrap();

        if cfg!(any(target_os = "windows", target_os = "macos")) {
            assert_eq!(path_key, alternate_key);
        } else {
            assert_ne!(path_key, alternate_key);
        }
    }
}
