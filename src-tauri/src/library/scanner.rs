use std::{collections::HashSet, fs, path::Path};

use serde::Serialize;

use crate::media::tv_show::{parse_episode_path, ScannedEpisode};

use super::{path::normalized_path, LibraryRoot};

const SUPPORTED_VIDEO_EXTENSIONS: &[&str] = &["mkv", "mp4", "m4v", "avi", "mpeg"];
const MAX_REPORTED_SCAN_ERRORS: usize = 20;

#[derive(Debug)]
pub(crate) struct ScannedMediaFile {
    pub path: String,
    pub file_size_bytes: u64,
}

#[derive(Debug, Default)]
pub(crate) struct ScanOutcome {
    pub roots_total: usize,
    pub completed_root_keys: Vec<String>,
    pub files: Vec<ScannedMediaFile>,
    pub seen_path_keys: HashSet<String>,
    pub error_count: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Default)]
pub(crate) struct TvScanOutcome {
    pub roots_total: usize,
    pub completed_root_keys: Vec<String>,
    pub episodes: Vec<ScannedEpisode>,
    pub seen_path_keys: HashSet<String>,
    pub error_count: usize,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub roots_total: usize,
    pub roots_scanned: usize,
    pub files_discovered: usize,
    pub files_marked_missing: usize,
    pub error_count: usize,
    pub errors: Vec<String>,
}

/// Recursively scans roots and records supported video files and traversal errors.
///
/// # Arguments
/// * `roots` - Registered library roots to traverse.
///
/// # Returns
/// A scan outcome containing discovered files, completed roots, and errors.
pub(crate) fn scan_roots(roots: &[LibraryRoot]) -> ScanOutcome {
    let mut outcome = ScanOutcome {
        roots_total: roots.len(),
        ..ScanOutcome::default()
    };

    for root in roots {
        let (normalized_root, root_key) = match normalized_path(Path::new(&root.path)) {
            Ok(normalized_root) => normalized_root,
            Err(error) => {
                outcome.record_error(format!(
                    "Unable to normalize selected media folder '{}': {error}",
                    root.path
                ));
                continue;
            }
        };
        let mut completed = true;
        scan_root(Path::new(&normalized_root), &mut completed, &mut outcome);

        if completed {
            outcome.completed_root_keys.push(root_key);
        }
    }

    outcome
        .files
        .sort_unstable_by(|left, right| left.path.cmp(&right.path));
    outcome
}

/// Converts a general file scan into TV episodes parsed from supported paths.
///
/// # Arguments
/// * `scan` - Outcome produced by scanning TV-show roots.
///
/// # Returns
/// A TV-specific outcome containing only paths recognized as episodes.
pub(crate) fn tv_scan_outcome(scan: ScanOutcome) -> TvScanOutcome {
    let episodes = scan
        .files
        .into_iter()
        .filter_map(|file| {
            let (show_title, season_number, episode_number) =
                parse_episode_path(Path::new(&file.path))?;
            Some(ScannedEpisode {
                show_title,
                season_number,
                episode_number,
                path: file.path,
                file_size_bytes: file.file_size_bytes,
            })
        })
        .collect();

    TvScanOutcome {
        roots_total: scan.roots_total,
        completed_root_keys: scan.completed_root_keys,
        episodes,
        seen_path_keys: scan.seen_path_keys,
        error_count: scan.error_count,
        errors: scan.errors,
    }
}

impl ScanOutcome {
    /// Counts an error and stores its message while under the report limit.
    ///
    /// # Arguments
    /// * `error` - Human-readable description of the failed scan operation.
    ///
    /// # Returns
    /// No value; updates this outcome in place.
    fn record_error(&mut self, error: String) {
        self.error_count = self.error_count.saturating_add(1);
        if self.errors.len() < MAX_REPORTED_SCAN_ERRORS {
            self.errors.push(error);
        }
    }
}

/// Traverses one root and records supported regular files.
///
/// # Arguments
/// * `root` - Directory to traverse.
/// * `completed` - Mutable flag cleared when traversal encounters an error.
/// * `outcome` - Scan results and errors to update.
///
/// # Returns
/// No value; discovered entries are appended to `outcome`.
fn scan_root(root: &Path, completed: &mut bool, outcome: &mut ScanOutcome) {
    let mut directories = vec![root.to_path_buf()];

    while let Some(directory) = directories.pop() {
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) => {
                *completed = false;
                outcome.record_error(format!(
                    "Unable to scan media folder '{}': {error}",
                    directory.display()
                ));
                continue;
            }
        };

        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => {
                    *completed = false;
                    outcome.record_error(format!(
                        "Unable to read an entry in '{}': {error}",
                        directory.display()
                    ));
                    continue;
                }
            };
            let path = entry.path();
            let file_type = match entry.file_type() {
                Ok(file_type) => file_type,
                Err(error) => {
                    *completed = false;
                    outcome
                        .record_error(format!("Unable to inspect '{}': {error}", path.display()));
                    continue;
                }
            };

            if file_type.is_dir() {
                directories.push(path);
                continue;
            }

            if !(file_type.is_file() || file_type.is_symlink()) || !is_supported_video_file(&path) {
                continue;
            }

            let metadata = match fs::metadata(&path) {
                Ok(metadata) if metadata.is_file() => metadata,
                Ok(_) => continue,
                Err(error) => {
                    *completed = false;
                    outcome.record_error(format!(
                        "Unable to inspect media file '{}': {error}",
                        path.display()
                    ));
                    continue;
                }
            };
            let (normalized_path, path_key) = match normalized_path(&path) {
                Ok(normalized_path) => normalized_path,
                Err(error) => {
                    *completed = false;
                    outcome.record_error(format!(
                        "Unable to index media file '{}': {error}",
                        path.display()
                    ));
                    continue;
                }
            };

            if outcome.seen_path_keys.insert(path_key.clone()) {
                outcome.files.push(ScannedMediaFile {
                    path: normalized_path,
                    file_size_bytes: metadata.len(),
                });
            }
        }
    }
}

/// Checks whether a path has a supported video-file extension.
///
/// # Arguments
/// * `path` - File path whose extension is checked case-insensitively.
///
/// # Returns
/// `true` when the extension is one of the supported video formats.
fn is_supported_video_file(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        SUPPORTED_VIDEO_EXTENSIONS
            .iter()
            .any(|supported| extension.eq_ignore_ascii_case(supported))
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;

    use crate::media::MediaType;

    use super::*;

    fn root(path: &Path) -> LibraryRoot {
        LibraryRoot {
            id: 1,
            path: path.to_string_lossy().into_owned(),
            media_type: MediaType::Movie,
        }
    }

    #[test]
    fn recursively_finds_supported_files_and_ignores_other_extensions() {
        let directory = tempdir().unwrap();
        let nested = directory.path().join("nested");
        fs::create_dir(&nested).unwrap();
        fs::write(nested.join("movie.MKV"), b"video").unwrap();
        fs::write(directory.path().join("clip.mp4"), b"video").unwrap();
        fs::write(directory.path().join("clip.m4v"), b"video").unwrap();
        fs::write(directory.path().join("clip.avi"), b"video").unwrap();
        fs::write(directory.path().join("clip.mpeg"), b"video").unwrap();
        fs::write(directory.path().join("not-supported.mov"), b"video").unwrap();
        fs::write(directory.path().join("notes.txt"), b"text").unwrap();

        let outcome = scan_roots(&[root(directory.path())]);

        assert_eq!(outcome.files.len(), 5);
        assert_eq!(outcome.error_count, 0);
        assert_eq!(outcome.completed_root_keys.len(), 1);
    }

    #[test]
    fn directory_traversal_failure_does_not_mark_a_root_complete() {
        let directory = tempdir().unwrap();
        let missing_root = directory.path().join("disconnected");

        let outcome = scan_roots(&[root(&missing_root)]);

        assert_eq!(outcome.roots_total, 1);
        assert!(outcome.completed_root_keys.is_empty());
        assert_eq!(outcome.error_count, 1);
    }
}
