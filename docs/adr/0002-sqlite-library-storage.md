# SQLite Storage for the Local Library

**Status:** Accepted

Issue #2 requires durable selected-folder configuration and local movie-file
records, with versioned schema evolution and path-key uniqueness. Use SQLite
in Tauri's application data directory. Keep database access in a Rust
repository; Tauri commands adapt UI requests to that boundary, and filesystem
scanning remains a separate concern.

The initial schema stores selected roots and movie-file records in separate
tables. Each row has a normalized absolute path and a unique path key. The
movie-file record stores its filename, optional byte size, and availability.
Schema migrations are embedded, transactional SQL migrations tracked with
SQLite's `user_version`.

The Rust repository maps and queries these tables with SeaORM Sync. Its
synchronous SQLite connection remains on a dedicated library database worker
thread because the connection cannot be shared through Tauri's `Send`/`Sync`
state boundary. The repository handle dispatches synchronous requests to that
worker, keeping transactions and the Unit of Work on the connection's thread
without changing the Tauri command API.

Normalize paths lexically without resolving symlinks. Path keys compare
case-insensitively on Windows and macOS and case-sensitively on Linux. This
matches common platform defaults; case-sensitive macOS volumes are a known
limitation of the MVP policy.

Opening the application returns the last persisted availability state without
checking every file. Scanning and playback features own filesystem checks and
update the stored state. Removing a selected root only stops future scans; it
does not delete movie-file records.

If opening the database or applying a migration fails, preserve the database
file and return a visible error to the UI. Never convert storage failure into
an empty successful library.
