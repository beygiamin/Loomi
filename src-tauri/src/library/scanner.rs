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
    use std::path::Path;

    use crate::{
        library::LibraryRoot,
        media::MediaType,
        test_support::{
            TempDir, SAMPLE_MOVIE_FILE_NAME, SAMPLE_TV_EPISODE_FILE_NAME,
            TEST_MEDIA_ROOT_DIRECTORY_NAME, TEST_TV_SEASON_DIRECTORY_NAME,
            TEST_TV_SHOW_DIRECTORY_NAME, TEST_TV_SHOW_TITLE,
        },
    };

    use super::{scan_roots, tv_scan_outcome};

    const NESTED_DIRECTORY_NAME: &str = "a-nested";
    const NESTED_MKV_FILE_NAME: &str = "a-video.mkv";
    const NESTED_M4V_FILE_NAME: &str = "b-video.m4v";
    const NESTED_AVI_FILE_NAME: &str = "c-video.avi";
    const NESTED_MPEG_FILE_NAME: &str = "d-video.mpeg";
    const ROOT_MP4_FILE_NAME: &str = "z-video.MP4";
    const UNSUPPORTED_FILE_NAME: &str = "notes.txt";
    const MISSING_ROOT_DIRECTORY_NAME: &str = "missing-root";
    const ROOT_VIDEO_CONTENTS: &[u8] = b"root video";
    const NESTED_VIDEO_CONTENTS: &[u8] = b"nested video";
    const EPISODE_CONTENTS: &[u8] = b"episode data";
    const SEASON_NUMBER: u32 = 1;
    const EPISODE_NUMBER: u32 = 2;
    const TEST_LIBRARY_ROOT_ID: i64 = 1;
    const MISSING_LIBRARY_ROOT_ID: i64 = 2;

    #[test]
    fn scans_supported_video_files_recursively_in_sorted_order() {
        let temp_dir = TempDir::new().unwrap();
        let root_path = temp_dir.path().join(TEST_MEDIA_ROOT_DIRECTORY_NAME);
        temp_dir
            .create_file(
                Path::new(TEST_MEDIA_ROOT_DIRECTORY_NAME).join(ROOT_MP4_FILE_NAME),
                ROOT_VIDEO_CONTENTS,
            )
            .unwrap();
        temp_dir
            .create_file(
                Path::new(TEST_MEDIA_ROOT_DIRECTORY_NAME).join(UNSUPPORTED_FILE_NAME),
                ROOT_VIDEO_CONTENTS,
            )
            .unwrap();
        let nested_directory =
            Path::new(TEST_MEDIA_ROOT_DIRECTORY_NAME).join(NESTED_DIRECTORY_NAME);
        let nested_directory_path = temp_dir.path().join(&nested_directory);
        for (file_name, contents) in [
            (NESTED_MKV_FILE_NAME, NESTED_VIDEO_CONTENTS),
            (NESTED_M4V_FILE_NAME, NESTED_VIDEO_CONTENTS),
            (NESTED_AVI_FILE_NAME, NESTED_VIDEO_CONTENTS),
            (NESTED_MPEG_FILE_NAME, NESTED_VIDEO_CONTENTS),
        ] {
            temp_dir
                .create_file(nested_directory.join(file_name), contents)
                .unwrap();
        }
        let scan = scan_roots(&[library_root(
            &root_path,
            TEST_LIBRARY_ROOT_ID,
            MediaType::Movie,
        )]);

        let expected_files = vec![
            (
                nested_directory_path
                    .join(NESTED_MKV_FILE_NAME)
                    .to_string_lossy()
                    .into_owned(),
                NESTED_VIDEO_CONTENTS.len() as u64,
            ),
            (
                nested_directory_path
                    .join(NESTED_M4V_FILE_NAME)
                    .to_string_lossy()
                    .into_owned(),
                NESTED_VIDEO_CONTENTS.len() as u64,
            ),
            (
                nested_directory_path
                    .join(NESTED_AVI_FILE_NAME)
                    .to_string_lossy()
                    .into_owned(),
                NESTED_VIDEO_CONTENTS.len() as u64,
            ),
            (
                nested_directory_path
                    .join(NESTED_MPEG_FILE_NAME)
                    .to_string_lossy()
                    .into_owned(),
                NESTED_VIDEO_CONTENTS.len() as u64,
            ),
            (
                root_path
                    .join(ROOT_MP4_FILE_NAME)
                    .to_string_lossy()
                    .into_owned(),
                ROOT_VIDEO_CONTENTS.len() as u64,
            ),
        ];

        assert_eq!(
            scan.files
                .iter()
                .map(|file| (file.path.clone(), file.file_size_bytes))
                .collect::<Vec<_>>(),
            expected_files
        );
    }

    #[test]
    fn missing_roots_are_reported_without_marking_other_roots_incomplete() {
        let temp_dir = TempDir::new().unwrap();
        let valid_root_path = temp_dir.path().join(TEST_MEDIA_ROOT_DIRECTORY_NAME);
        let missing_root_path = temp_dir.path().join(MISSING_ROOT_DIRECTORY_NAME);
        temp_dir
            .create_file(
                Path::new(TEST_MEDIA_ROOT_DIRECTORY_NAME).join(SAMPLE_MOVIE_FILE_NAME),
                ROOT_VIDEO_CONTENTS,
            )
            .unwrap();

        let scan = scan_roots(&[
            library_root(&valid_root_path, TEST_LIBRARY_ROOT_ID, MediaType::Movie),
            library_root(
                &missing_root_path,
                MISSING_LIBRARY_ROOT_ID,
                MediaType::Movie,
            ),
        ]);

        assert_eq!(
            scan.completed_root_keys,
            vec![
                crate::library::path::normalized_path(&valid_root_path)
                    .unwrap()
                    .1
            ]
        );
        assert_eq!(scan.error_count, 1);
        assert!(scan
            .errors
            .iter()
            .any(|error| error.contains(&missing_root_path.to_string_lossy().to_string())));
    }

    #[test]
    fn tv_scan_conversion_keeps_only_parsed_episode_metadata() {
        let temp_dir = TempDir::new().unwrap();
        let root_path = temp_dir.path().join(TEST_MEDIA_ROOT_DIRECTORY_NAME);
        temp_dir
            .create_file(
                Path::new(TEST_MEDIA_ROOT_DIRECTORY_NAME)
                    .join(TEST_TV_SHOW_DIRECTORY_NAME)
                    .join(TEST_TV_SEASON_DIRECTORY_NAME)
                    .join(SAMPLE_TV_EPISODE_FILE_NAME),
                EPISODE_CONTENTS,
            )
            .unwrap();
        temp_dir
            .create_file(
                Path::new(TEST_MEDIA_ROOT_DIRECTORY_NAME).join(SAMPLE_MOVIE_FILE_NAME),
                ROOT_VIDEO_CONTENTS,
            )
            .unwrap();

        let scan = scan_roots(&[library_root(
            &root_path,
            TEST_LIBRARY_ROOT_ID,
            MediaType::TvShow,
        )]);
        let tv_scan = tv_scan_outcome(scan);

        assert_eq!(
            tv_scan
                .episodes
                .iter()
                .map(|episode| (
                    episode.show_title.as_str(),
                    episode.season_number,
                    episode.episode_number,
                ))
                .collect::<Vec<_>>(),
            vec![(TEST_TV_SHOW_TITLE, SEASON_NUMBER, EPISODE_NUMBER)]
        );
    }

    fn library_root(path: &Path, id: i64, media_type: MediaType) -> LibraryRoot {
        LibraryRoot {
            id,
            path: path.to_string_lossy().into_owned(),
            media_type,
        }
    }
}
