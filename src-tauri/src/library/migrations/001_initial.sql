CREATE TABLE library_roots (
    id INTEGER PRIMARY KEY,
    path TEXT NOT NULL,
    path_key TEXT NOT NULL UNIQUE
);

CREATE TABLE movie_files (
    id INTEGER PRIMARY KEY,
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
