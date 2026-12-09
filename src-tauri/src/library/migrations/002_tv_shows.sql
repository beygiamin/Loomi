ALTER TABLE library_roots
ADD COLUMN media_type TEXT NOT NULL DEFAULT 'movie'
CHECK (media_type IN ('movie', 'tv_show'));

CREATE TABLE tv_shows (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    title_key TEXT NOT NULL UNIQUE,
    overview TEXT,
    poster_path TEXT,
    backdrop_path TEXT,
    rating REAL
);

CREATE TABLE tv_seasons (
    id INTEGER PRIMARY KEY,
    show_id INTEGER NOT NULL REFERENCES tv_shows(id) ON DELETE CASCADE,
    season_number INTEGER NOT NULL CHECK (season_number >= 0),
    UNIQUE(show_id, season_number)
);

CREATE TABLE tv_episodes (
    id INTEGER PRIMARY KEY,
    season_id INTEGER NOT NULL REFERENCES tv_seasons(id) ON DELETE CASCADE,
    episode_number INTEGER NOT NULL CHECK (episode_number >= 0),
    title TEXT NOT NULL,
    overview TEXT,
    UNIQUE(season_id, episode_number)
);

CREATE TABLE tv_episode_files (
    id INTEGER PRIMARY KEY,
    episode_id INTEGER NOT NULL REFERENCES tv_episodes(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    path_key TEXT NOT NULL UNIQUE,
    filename TEXT NOT NULL,
    file_size_bytes INTEGER CHECK (
        file_size_bytes IS NULL OR file_size_bytes >= 0
    ),
    availability TEXT NOT NULL CHECK (
        availability IN ('available', 'missing', 'unknown')
    )
);
