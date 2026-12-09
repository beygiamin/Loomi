#![cfg(test)]

#[derive(Clone, Copy, Debug)]
pub(crate) enum TestFixture {
    AppDataDirectoryUnavailable,
    ExampleShowTitle,
    InvalidSqliteDatabase,
    LibraryDatabaseFilename,
    MovieFilename,
    SimulatedOperatingSystemError,
}

impl TestFixture {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::AppDataDirectoryUnavailable => "app data directory unavailable",
            Self::ExampleShowTitle => "Example Show",
            Self::InvalidSqliteDatabase => "not a sqlite database",
            Self::LibraryDatabaseFilename => "library.sqlite3",
            Self::MovieFilename => "A Movie.mkv",
            Self::SimulatedOperatingSystemError => "simulated operating system error",
        }
    }

    pub(crate) fn as_bytes(self) -> &'static [u8] {
        self.as_str().as_bytes()
    }
}
