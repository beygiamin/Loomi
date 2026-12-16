export enum TauriCommand {
     ScanLibrary = "scan_library",
     ListMovieFiles = "list_movie_files",
     ListTvShows = "list_tv_shows",
     GetTvShow = "get_tv_show",
     OpenMovieFile = "open_movie_file",
     OpenTvEpisodeFile = "open_tv_episode_file",
     ListLibraryRoots = "list_library_roots",
     AddLibraryRoot = "add_library_root",
     RemoveLibraryRoot = "remove_library_root",
     RetryLibraryStorage = "retry_library_storage",
}

export enum MockError {
     DefaultPlayerUnavailable = "default player could not be started",
     MovieUnavailable = "Movie file is unavailable",
     DatabaseUnavailable = "database unavailable",
}

export enum TestUiText {
     NoFolderSelected = "No folder selected",
     RetryStorage = "Retry storage",
}

/** Throws when a test invokes a Tauri command that its mock did not expect.
 * @param command - Name of the unexpected command.
 * @returns Never returns; always throws an Error.
 */
export function unexpectedCommand(command: string): never {
     throw new Error(`Unexpected command: ${command}`);
}
