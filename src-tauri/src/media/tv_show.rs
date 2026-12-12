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

    use super::{open_episode_file, parse_episode_path, Episode, Season, TvShowDetails};
    use crate::media::{FileStatus, MediaFile};
    use crate::test_support::TestFixture;

    fn episode(id: i64, season_number: u32, episode_number: u32) -> Episode {
        Episode {
            id,
            season_number,
            episode_number,
            title: format!("Episode {episode_number}"),
            overview: None,
            files: vec![MediaFile {
                id: 22,
                path: "/tv/Example.Show.S01E02.mkv".to_owned(),
                filename: "Example.Show.S01E02.mkv".to_owned(),
                file_size_bytes: Some(120),
                availability: FileStatus::Available,
            }],
        }
    }

    #[test]
    fn tv_show_seasons_and_episodes_find_their_children() {
        let show = TvShowDetails {
            id: 7,
            title: "Example Show".to_owned(),
            overview: None,
            poster_path: None,
            backdrop_path: None,
            rating: None,
            seasons: vec![Season {
                season_number: 1,
                episodes: vec![episode(13, 1, 2)],
            }],
        };

        let season = show.find_season(1).unwrap();
        let episode = season.find_episode(2).unwrap();

        assert_eq!(show.find_season(1).unwrap().season_number, 1);
        assert_eq!(season.find_episode(2).unwrap().episode_number, 2);
        assert_eq!(
            episode.find_file(22).unwrap().filename,
            "Example.Show.S01E02.mkv"
        );
        assert_eq!(season.episodes().len(), 1);
        assert_eq!(episode.files().len(), 1);
        assert_eq!(
            episode.find_file(22).unwrap().filename,
            "Example.Show.S01E02.mkv"
        );
    }

    #[test]
    fn parses_sxxexx_and_x_separated_filenames() {
        let show_title = TestFixture::ExampleShowTitle.as_str();
        assert_eq!(
            parse_episode_path(Path::new("/tv/Example.Show.S01E02.mkv")),
            Some((show_title.to_owned(), 1, 2))
        );
        assert_eq!(
            parse_episode_path(Path::new(&format!("/tv/{show_title}/2x03.mp4"))),
            Some((show_title.to_owned(), 2, 3))
        );
    }

    #[test]
    fn falls_back_to_show_folder_when_filename_has_no_title_prefix() {
        let show_title = TestFixture::ExampleShowTitle.as_str();
        assert_eq!(
            parse_episode_path(Path::new(&format!("/tv/{show_title}/Season 1/S01E01.mkv"))),
            Some((show_title.to_owned(), 1, 1))
        );
        assert_eq!(parse_episode_path(Path::new("/tv/movie.mkv")), None);
    }

    #[test]
    fn normalizes_filename_separators_in_show_titles() {
        let show_title = TestFixture::ExampleShowTitle.as_str();
        assert_eq!(
            parse_episode_path(Path::new("/tv/Example__Show.S01E01.mkv")),
            Some((show_title.to_owned(), 1, 1))
        );
    }

    #[test]
    fn opens_only_existing_episode_files() {
        use std::{cell::Cell, fs};

        use tempfile::tempdir;

        let directory = tempdir().unwrap();
        let path = directory.path().join("episode.mkv");
        fs::write(&path, b"episode").unwrap();
        let expected_path = path.to_str().unwrap();
        let opened_path = Cell::new(None);

        open_episode_file(expected_path, |path| {
            opened_path.set(Some(path.to_owned()));
            Ok(())
        })
        .unwrap();

        assert_eq!(opened_path.take().as_deref(), Some(expected_path));

        let missing_path = directory.path().join("missing.mkv");
        let opener_called = Cell::new(false);
        let error = open_episode_file(missing_path.to_str().unwrap(), |_| {
            opener_called.set(true);
            Ok(())
        })
        .unwrap_err();

        assert!(error.confirms_unavailable());
        assert!(!opener_called.get());
    }
}
