use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub const TEST_MEDIA_ROOT_DIRECTORY_NAME: &str = "media-root";
pub const SAMPLE_MOVIE_FILE_NAME: &str = "sample-movie.mkv";
pub const TEST_TV_SHOW_DIRECTORY_NAME: &str = "The.Sample.Show";
pub const TEST_TV_SHOW_TITLE: &str = "The Sample Show";
pub const TEST_TV_SEASON_DIRECTORY_NAME: &str = "Season 1";
pub const SAMPLE_TV_EPISODE_FILE_NAME: &str = "The.Sample.Show.S01E02.mkv";

const TEMP_DIRECTORY_PREFIX: &str = "loomi-test";
static NEXT_TEMP_DIRECTORY_ID: AtomicU64 = AtomicU64::new(0);

pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new() -> io::Result<Self> {
        loop {
            let directory_id = NEXT_TEMP_DIRECTORY_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "{TEMP_DIRECTORY_PREFIX}-{}-{directory_id}",
                std::process::id()
            ));

            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn create_file(
        &self,
        relative_path: impl AsRef<Path>,
        contents: &[u8],
    ) -> io::Result<PathBuf> {
        let path = self.path.join(relative_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, contents)?;
        Ok(path)
    }

    pub fn create_dir(&self, relative_path: impl AsRef<Path>) -> io::Result<PathBuf> {
        let path = self.path.join(relative_path);
        fs::create_dir_all(&path)?;
        Ok(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
