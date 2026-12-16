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
    use std::path::Path;

    use super::normalized_path;
    use crate::test_support::TempDir;

    const MIXED_CASE_MEDIA_DIRECTORY: &str = "MixedCaseMedia";
    const LOWER_CASE_MEDIA_DIRECTORY: &str = "mixedcasemedia";
    const PARENT_DIRECTORY_NAME: &str = "parent";
    const PARENT_COMPONENT: &str = "..";
    const CHILD_DIRECTORY_NAME: &str = "child";
    #[cfg(unix)]
    const INVALID_UTF8_COMPONENT: &[u8] = b"\xFF";

    #[test]
    fn relative_paths_are_resolved_against_the_current_directory() {
        let current_directory = std::env::current_dir().unwrap();
        let expected_path = current_directory
            .join(MIXED_CASE_MEDIA_DIRECTORY)
            .to_string_lossy()
            .into_owned();

        let path = normalized_path(Path::new(MIXED_CASE_MEDIA_DIRECTORY))
            .unwrap()
            .0;

        assert_eq!(path, expected_path);
    }

    #[test]
    fn absolute_paths_collapse_parent_components() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir
            .path()
            .join(PARENT_DIRECTORY_NAME)
            .join(PARENT_COMPONENT)
            .join(CHILD_DIRECTORY_NAME);
        let expected_path = temp_dir
            .path()
            .join(CHILD_DIRECTORY_NAME)
            .to_string_lossy()
            .into_owned();

        let (path, _) = normalized_path(&input_path).unwrap();

        assert_eq!(path, expected_path);
    }

    #[test]
    fn comparison_keys_follow_platform_case_sensitivity() {
        let temp_dir = TempDir::new().unwrap();
        let mixed_case_path = temp_dir.path().join(MIXED_CASE_MEDIA_DIRECTORY);
        let lower_case_path = temp_dir.path().join(LOWER_CASE_MEDIA_DIRECTORY);
        let mixed_case_key = normalized_path(&mixed_case_path).unwrap().1;
        let lower_case_key = normalized_path(&lower_case_path).unwrap().1;

        assert_eq!(
            mixed_case_key == lower_case_key,
            cfg!(any(target_os = "windows", target_os = "macos"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn invalid_utf8_paths_return_the_encoding_error() {
        use std::os::unix::ffi::OsStrExt;

        use crate::library::error::LibraryError;

        let invalid_component = std::ffi::OsStr::from_bytes(INVALID_UTF8_COMPONENT);
        let path = std::path::PathBuf::from(invalid_component);

        assert!(matches!(
            normalized_path(&path),
            Err(LibraryError::InvalidPathEncoding)
        ));
    }
}
