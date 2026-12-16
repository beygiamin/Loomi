use std::{fs, io::ErrorKind, path::Path};

use serde::Serialize;
use thiserror::Error;

use super::MediaFile;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TvShow {
    pub id: i64,
    pub title: String,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub rating: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TvShowDetails {
    pub id: i64,
    pub title: String,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub rating: Option<f64>,
    pub seasons: Vec<Season>,
}

impl TvShowDetails {
    /// Returns all seasons in this show.
    ///
    /// # Returns
    /// A slice of the show's seasons.
    pub fn seasons(&self) -> &[Season] {
        &self.seasons
    }

    /// Finds a season by its number.
    ///
    /// # Arguments
    /// * `season_number` - Number of the season to find.
    ///
    /// # Returns
    /// The matching season, or `None` when it is absent.
    pub fn find_season(&self, season_number: u32) -> Option<&Season> {
        self.seasons
            .iter()
            .find(|season| season.season_number == season_number)
    }

    /// Iterates over every episode across all seasons.
    ///
    /// # Returns
    /// An iterator yielding references to the show's episodes.
    pub fn episodes(&self) -> impl Iterator<Item = &Episode> {
        self.seasons
            .iter()
            .flat_map(|season| season.episodes.iter())
    }

    /// Finds an episode by its season and episode numbers.
    ///
    /// # Arguments
    /// * `season_number` - Number of the season containing the episode.
    /// * `episode_number` - Number of the episode to find.
    ///
    /// # Returns
    /// The matching episode, or `None` when either number is absent.
    pub fn find_episode(&self, season_number: u32, episode_number: u32) -> Option<&Episode> {
        self.find_season(season_number)?
            .find_episode(episode_number)
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Season {
    pub season_number: u32,
    pub episodes: Vec<Episode>,
}

impl Season {
    /// Returns the episodes in this season.
    ///
    /// # Returns
    /// A slice of the season's episodes.
    pub fn episodes(&self) -> &[Episode] {
        &self.episodes
    }

    /// Finds an episode by its number within this season.
    ///
    /// # Arguments
    /// * `episode_number` - Number of the episode to find.
    ///
    /// # Returns
    /// The matching episode, or `None` when it is absent.
    pub fn find_episode(&self, episode_number: u32) -> Option<&Episode> {
        self.episodes
            .iter()
            .find(|episode| episode.episode_number == episode_number)
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Episode {
    pub id: i64,
    pub season_number: u32,
    pub episode_number: u32,
    pub title: String,
    pub overview: Option<String>,
    pub files: Vec<MediaFile>,
}

impl Episode {
    /// Returns the local files associated with this episode.
    ///
    /// # Returns
    /// A slice of the episode's media files.
    pub fn files(&self) -> &[MediaFile] {
        &self.files
    }

    /// Finds an episode file by its stable identifier.
    ///
    /// # Arguments
    /// * `id` - Identifier of the file to find.
    ///
    /// # Returns
    /// The matching file, or `None` when it is absent.
    pub fn find_file(&self, id: i64) -> Option<&MediaFile> {
        self.files.iter().find(|file| file.id == id)
    }

    /// Finds an episode file by its exact path.
    ///
    /// # Arguments
    /// * `path` - Path to match.
    ///
    /// # Returns
    /// The matching file, or `None` when it is absent.
    pub fn find_file_by_path(&self, path: &str) -> Option<&MediaFile> {
        self.files.iter().find(|file| file.path == path)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ScannedEpisode {
    pub show_title: String,
    pub season_number: u32,
    pub episode_number: u32,
    pub path: String,
    pub file_size_bytes: u64,
}

/// Extracts a show title, season number, and episode number from a file path.
///
/// # Arguments
/// * `path` - Path whose filename or parent folders identify an episode.
///
/// # Returns
/// Parsed show metadata, or `None` when the path cannot identify an episode.
pub(crate) fn parse_episode_path(path: &std::path::Path) -> Option<(String, u32, u32)> {
    let stem = path.file_stem()?.to_str()?;
    let lower = stem.to_ascii_lowercase();

    let mut matched = None;
    for (index, _) in lower.match_indices('s') {
        let season_start = index + 1;
        let Some((season, episode, end)) = parse_season_episode(&lower, season_start) else {
            continue;
        };
        matched = Some((index, end, season, episode));
        break;
    }

    if matched.is_none() {
        for (index, _) in lower.match_indices(|character: char| character.is_ascii_digit()) {
            let Some((season, episode, end)) = parse_x_episode(&lower, index) else {
                continue;
            };
            matched = Some((index, end, season, episode));
            break;
        }
    }

    let (start, _, season, episode) = matched?;
    let title_prefix = normalize_show_title(
        stem[..start].trim_matches(|character: char| !character.is_alphanumeric()),
    );

    let title = if title_prefix.is_empty() {
        show_title_from_parent(path)?
    } else {
        title_prefix
    };

    (!title.is_empty()).then_some((title, season, episode))
}

#[derive(Debug, Error)]
pub(crate) enum EpisodeOpenError {
    #[error("TV episode file '{path}' is unavailable because it no longer exists.")]
    Missing { path: String },
    #[error("TV episode file '{path}' is unavailable because the path is not a file.")]
    NotAFile { path: String },
    #[error("Unable to access TV episode file '{path}': {source}.")]
    Access {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("Unable to launch TV episode file '{path}' with the system's default application: {message}.")]
    Launch { path: String, message: String },
}

impl EpisodeOpenError {
    /// Reports whether the error proves the path is not an available file.
    ///
    /// # Returns
    /// `true` for missing paths and paths that are not files.
    pub(crate) fn confirms_unavailable(&self) -> bool {
        matches!(self, Self::Missing { .. } | Self::NotAFile { .. })
    }
}

/// Validates an episode path and passes an existing file to the supplied opener.
///
/// # Arguments
/// * `path` - Filesystem path of the episode file.
/// * `open` - Callback that launches the path with the system application.
///
/// # Returns
/// `Ok(())` when the callback opens the file successfully.
///
/// # Errors
/// Returns a specific error when the path is missing, is not a file, cannot be accessed, or fails to launch.
pub(crate) fn open_episode_file(
    path: &str,
    open: impl FnOnce(&str) -> Result<(), String>,
) -> Result<(), EpisodeOpenError> {
    match fs::metadata(Path::new(path)) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => {
            return Err(EpisodeOpenError::NotAFile {
                path: path.to_owned(),
            });
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Err(EpisodeOpenError::Missing {
                path: path.to_owned(),
            });
        }
        Err(source) => {
            return Err(EpisodeOpenError::Access {
                path: path.to_owned(),
                source,
            });
        }
    }

    open(path).map_err(|message| EpisodeOpenError::Launch {
        path: path.to_owned(),
        message,
    })
}

/// Parses an `SxxExx` sequence beginning at the supplied season digits.
///
/// # Arguments
/// * `value` - Lowercase filename stem to inspect.
/// * `start` - Byte index of the season number.
///
/// # Returns
/// Season number, episode number, and the byte index after the sequence, if valid.
fn parse_season_episode(value: &str, start: usize) -> Option<(u32, u32, usize)> {
    let season_end = start
        + value[start..]
            .chars()
            .take_while(char::is_ascii_digit)
            .count();
    if season_end == start || !value[season_end..].starts_with('e') {
        return None;
    }

    let episode_start = season_end + 1;
    let episode_end = episode_start
        + value[episode_start..]
            .chars()
            .take_while(char::is_ascii_digit)
            .count();
    if episode_end == episode_start {
        return None;
    }

    Some((
        value[start..season_end].parse().ok()?,
        value[episode_start..episode_end].parse().ok()?,
        episode_end,
    ))
}

/// Parses an `NxM` sequence beginning at the supplied season digits.
///
/// # Arguments
/// * `value` - Lowercase filename stem to inspect.
/// * `start` - Byte index of the season number.
///
/// # Returns
/// Season number, episode number, and the byte index after the sequence, if valid.
fn parse_x_episode(value: &str, start: usize) -> Option<(u32, u32, usize)> {
    let season_end = start
        + value[start..]
            .chars()
            .take_while(char::is_ascii_digit)
            .count();
    if season_end == start || !value[season_end..].starts_with('x') {
        return None;
    }

    let episode_start = season_end + 1;
    let episode_end = episode_start
        + value[episode_start..]
            .chars()
            .take_while(char::is_ascii_digit)
            .count();
    if episode_end == episode_start {
        return None;
    }

    Some((
        value[start..season_end].parse().ok()?,
        value[episode_start..episode_end].parse().ok()?,
        episode_end,
    ))
}

/// Infers a show title from the file's parent folder structure.
///
/// # Arguments
/// * `path` - Episode path whose parent folder may name the show.
///
/// # Returns
/// The normalized show title, or `None` when no usable parent exists.
fn show_title_from_parent(path: &std::path::Path) -> Option<String> {
    let mut directory = path.parent()?;
    let directory_name = directory.file_name()?.to_str()?;
    if directory_name.to_ascii_lowercase().starts_with("season ") {
        directory = directory.parent()?;
    }

    directory.file_name()?.to_str().map(normalize_show_title)
}

/// Replaces filename separators and collapses whitespace in a show title.
///
/// # Arguments
/// * `title` - Candidate title to normalize.
///
/// # Returns
/// The title with normalized spaces.
fn normalize_show_title(title: &str) -> String {
    title
        .replace(['.', '_'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{
        open_episode_file, parse_episode_path, Episode, EpisodeOpenError, Season, TvShowDetails,
    };
    use crate::{
        media::{FileStatus, MediaFile},
        test_support::{
            TempDir, SAMPLE_TV_EPISODE_FILE_NAME, TEST_MEDIA_ROOT_DIRECTORY_NAME,
            TEST_TV_SEASON_DIRECTORY_NAME, TEST_TV_SHOW_DIRECTORY_NAME, TEST_TV_SHOW_TITLE,
        },
    };

    const TEST_SHOW_ID: i64 = 10;
    const FIRST_SEASON_NUMBER: u32 = 1;
    const SECOND_SEASON_NUMBER: u32 = 2;
    const UNKNOWN_SEASON_NUMBER: u32 = 9;
    const FIRST_EPISODE_ID: i64 = 101;
    const SECOND_SEASON_EPISODE_ID: i64 = 201;
    const FIRST_EPISODE_NUMBER: u32 = 1;
    const SECOND_EPISODE_NUMBER: u32 = 2;
    const UNKNOWN_EPISODE_NUMBER: u32 = 9;
    const FIRST_FILE_ID: i64 = 1001;
    const SECOND_FILE_ID: i64 = 1002;
    const UNKNOWN_FILE_ID: i64 = 1099;
    const TEST_FILE_SIZE_BYTES: u64 = 512;
    const SHOW_TITLE: &str = "Example Show";
    const EPISODE_TITLE: &str = "Example episode";
    const FIRST_FILE_PATH: &str = "first-episode-file";
    const SECOND_FILE_PATH: &str = "second-episode-file";
    const UNKNOWN_FILE_PATH: &str = "missing-episode-file";
    const X_FORMAT_EPISODE_FILE_NAME: &str = "Example_Show_2x03.mkv";
    const X_FORMAT_EPISODE_NUMBER: u32 = 3;
    const MALFORMED_EPISODE_FILE_NAME: &str = "The.Sample.Show.S01E.mkv";
    const NON_EPISODE_FILE_NAME: &str = "The.Sample.Show.mkv";
    const TITLELESS_EPISODE_FILE_NAME: &str = "S01E02.mkv";
    const EPISODE_CONTENTS: &[u8] = b"episode contents";
    const LAUNCH_FAILURE_MESSAGE: &str = "default player is unavailable";

    #[test]
    fn find_episode_selects_the_requested_season_and_rejects_absent_numbers() {
        let show = test_show_details();
        let selected_episode_id = show
            .find_episode(SECOND_SEASON_NUMBER, FIRST_EPISODE_NUMBER)
            .map(|episode| episode.id);
        let absent_episode_id = show
            .find_episode(FIRST_SEASON_NUMBER, UNKNOWN_EPISODE_NUMBER)
            .map(|episode| episode.id);
        let absent_season_episode_id = show
            .find_episode(UNKNOWN_SEASON_NUMBER, FIRST_EPISODE_NUMBER)
            .map(|episode| episode.id);

        assert_eq!(
            (
                selected_episode_id,
                absent_episode_id,
                absent_season_episode_id,
            ),
            (Some(SECOND_SEASON_EPISODE_ID), None, None)
        );
    }

    #[test]
    fn episode_file_lookups_match_id_and_exact_path_and_reject_absent_values() {
        let show = test_show_details();
        let episode = show
            .find_episode(FIRST_SEASON_NUMBER, FIRST_EPISODE_NUMBER)
            .unwrap();
        let selected_file_by_id = episode.find_file(SECOND_FILE_ID).map(|file| file.id);
        let absent_file_by_id = episode.find_file(UNKNOWN_FILE_ID).map(|file| file.id);
        let selected_file_by_path = episode
            .find_file_by_path(SECOND_FILE_PATH)
            .map(|file| file.id);
        let absent_file_by_path = episode
            .find_file_by_path(UNKNOWN_FILE_PATH)
            .map(|file| file.id);

        assert_eq!(
            (
                selected_file_by_id,
                absent_file_by_id,
                selected_file_by_path,
                absent_file_by_path,
            ),
            (Some(SECOND_FILE_ID), None, Some(SECOND_FILE_ID), None,)
        );
    }

    #[test]
    fn episode_parser_handles_sxxexx_and_normalizes_the_title() {
        let parsed = parse_episode_path(Path::new(SAMPLE_TV_EPISODE_FILE_NAME)).unwrap();

        assert_eq!(
            parsed,
            (
                TEST_TV_SHOW_TITLE.to_owned(),
                FIRST_SEASON_NUMBER,
                SECOND_EPISODE_NUMBER,
            )
        );
    }

    #[test]
    fn episode_parser_handles_nxm_patterns_and_underscore_titles() {
        let parsed = parse_episode_path(Path::new(X_FORMAT_EPISODE_FILE_NAME)).unwrap();

        assert_eq!(
            parsed,
            (
                SHOW_TITLE.to_owned(),
                SECOND_SEASON_NUMBER,
                X_FORMAT_EPISODE_NUMBER,
            )
        );
    }

    #[test]
    fn episode_parser_rejects_malformed_and_non_episode_names() {
        let parsed = [
            parse_episode_path(Path::new(MALFORMED_EPISODE_FILE_NAME)),
            parse_episode_path(Path::new(NON_EPISODE_FILE_NAME)),
        ];

        assert_eq!(parsed, [None, None]);
    }

    #[test]
    fn episode_parser_falls_back_to_the_show_parent_folder() {
        let path = Path::new(TEST_TV_SHOW_DIRECTORY_NAME)
            .join(TEST_TV_SEASON_DIRECTORY_NAME)
            .join(TITLELESS_EPISODE_FILE_NAME);

        let parsed = parse_episode_path(&path).unwrap();

        assert_eq!(
            parsed,
            (
                TEST_TV_SHOW_TITLE.to_owned(),
                FIRST_SEASON_NUMBER,
                SECOND_EPISODE_NUMBER,
            )
        );
    }

    #[test]
    fn existing_episode_files_are_passed_to_the_opener() {
        let temp_dir = TempDir::new().unwrap();
        let episode_path = create_episode_file(&temp_dir)
            .to_string_lossy()
            .into_owned();
        let mut opened_paths = Vec::new();

        let result = open_episode_file(&episode_path, |path| {
            opened_paths.push(path.to_owned());
            Ok(())
        });

        assert!(result.is_ok());
        assert_eq!(opened_paths, vec![episode_path]);
    }

    #[test]
    fn missing_episode_files_return_an_unavailable_error_without_opening() {
        let temp_dir = TempDir::new().unwrap();
        let missing_path = temp_dir
            .path()
            .join(episode_relative_path())
            .to_string_lossy()
            .into_owned();

        let error = open_episode_file(&missing_path, |_| Err(LAUNCH_FAILURE_MESSAGE.to_owned()))
            .unwrap_err();

        assert!(matches!(
            &error,
            EpisodeOpenError::Missing { path } if path == &missing_path
        ));
        assert!(error.confirms_unavailable());
    }

    #[test]
    fn episode_directories_return_a_non_file_error_without_opening() {
        let temp_dir = TempDir::new().unwrap();
        let directory_path = temp_dir
            .create_dir(episode_relative_path())
            .unwrap()
            .to_string_lossy()
            .into_owned();

        let error = open_episode_file(&directory_path, |_| Err(LAUNCH_FAILURE_MESSAGE.to_owned()))
            .unwrap_err();

        assert!(matches!(
            &error,
            EpisodeOpenError::NotAFile { path } if path == &directory_path
        ));
        assert!(error.confirms_unavailable());
    }

    #[test]
    fn opener_failures_are_reported_with_the_original_path_and_message() {
        let temp_dir = TempDir::new().unwrap();
        let episode_path = create_episode_file(&temp_dir)
            .to_string_lossy()
            .into_owned();

        let error = open_episode_file(&episode_path, |_| Err(LAUNCH_FAILURE_MESSAGE.to_owned()))
            .unwrap_err();

        assert!(matches!(
            &error,
            EpisodeOpenError::Launch { path, message }
                if path == &episode_path && message == LAUNCH_FAILURE_MESSAGE
        ));
        assert!(!error.confirms_unavailable());
    }

    fn test_show_details() -> TvShowDetails {
        TvShowDetails {
            id: TEST_SHOW_ID,
            title: SHOW_TITLE.to_owned(),
            overview: None,
            poster_path: None,
            backdrop_path: None,
            rating: None,
            seasons: vec![
                Season {
                    season_number: FIRST_SEASON_NUMBER,
                    episodes: vec![test_episode(
                        FIRST_EPISODE_ID,
                        FIRST_SEASON_NUMBER,
                        FIRST_EPISODE_NUMBER,
                        vec![
                            test_media_file(FIRST_FILE_ID, FIRST_FILE_PATH),
                            test_media_file(SECOND_FILE_ID, SECOND_FILE_PATH),
                        ],
                    )],
                },
                Season {
                    season_number: SECOND_SEASON_NUMBER,
                    episodes: vec![test_episode(
                        SECOND_SEASON_EPISODE_ID,
                        SECOND_SEASON_NUMBER,
                        FIRST_EPISODE_NUMBER,
                        Vec::new(),
                    )],
                },
            ],
        }
    }

    fn test_episode(
        id: i64,
        season_number: u32,
        episode_number: u32,
        files: Vec<MediaFile>,
    ) -> Episode {
        Episode {
            id,
            season_number,
            episode_number,
            title: EPISODE_TITLE.to_owned(),
            overview: None,
            files,
        }
    }

    fn test_media_file(id: i64, path: &str) -> MediaFile {
        MediaFile {
            id,
            path: path.to_owned(),
            filename: SAMPLE_TV_EPISODE_FILE_NAME.to_owned(),
            file_size_bytes: Some(TEST_FILE_SIZE_BYTES),
            availability: FileStatus::Available,
        }
    }

    fn episode_relative_path() -> std::path::PathBuf {
        Path::new(TEST_MEDIA_ROOT_DIRECTORY_NAME)
            .join(TEST_TV_SHOW_DIRECTORY_NAME)
            .join(TEST_TV_SEASON_DIRECTORY_NAME)
            .join(SAMPLE_TV_EPISODE_FILE_NAME)
    }

    fn create_episode_file(temp_dir: &TempDir) -> std::path::PathBuf {
        temp_dir
            .create_file(episode_relative_path(), EPISODE_CONTENTS)
            .unwrap()
    }
}
