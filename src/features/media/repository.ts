import { invoke } from "@tauri-apps/api/core";
import {
     MediaFile as MediaFileModel,
     TvShow as TvShowModel,
     TvShowDetails as TvShowDetailsModel,
} from "./types";
import type {
     LibraryRoot,
     LibraryScanSummary,
     MediaFile,
     MediaFileJSON,
     MediaType,
     TvShow,
     TvShowDetails,
     TvShowDetailsJSON,
     TvShowJSON,
} from "./types";

export interface MediaLibraryRepository {
    /** Lists persisted movie files in display order.
     * @returns The stored movie files.
     */
    listMovieFiles(): Promise<MediaFile[]>;
    /** Lists TV-show summaries in display order.
     * @returns The stored TV shows.
     */
    listTvShows(): Promise<TvShow[]>;
    /** Loads details for one TV show.
     * @param id - Stable identifier of the show.
     * @returns The show details, or null when no show matches the identifier.
     */
    getTvShow(id: number): Promise<TvShowDetails | null>;
    /** Lists saved roots for one media kind.
     * @param mediaType - Kind of media roots to list.
     * @returns The matching saved roots.
     */
    listLibraryRoots(mediaType: MediaType): Promise<LibraryRoot[]>;
    /** Registers a root for the requested media kind.
     * @param path - Filesystem path of the root to register.
     * @param mediaType - Kind of media stored under the root.
     * @returns The saved root record.
     */
    addLibraryRoot(path: string, mediaType: MediaType): Promise<LibraryRoot>;
    /** Removes a root registration without deleting its media files.
     * @param path - Filesystem path of the root to remove.
     * @param mediaType - Kind of media associated with the root.
     * @returns A promise that settles after removal completes.
     */
    removeLibraryRoot(path: string, mediaType: MediaType): Promise<void>;
    /** Retries opening the local library database.
     * @returns A promise that settles after the initialization retry.
     */
    retryLibraryStorage(): Promise<void>;
    /** Scans configured roots for the requested media kind.
     * @param mediaType - Kind of media to scan.
     * @returns The scan counts and any collected errors.
     */
    scanLibrary(mediaType: MediaType): Promise<LibraryScanSummary>;
    /** Opens a movie file with the operating system's default application.
     * @param path - Filesystem path of the movie file.
     * @returns A promise that settles after the open attempt.
     */
    openMovieFile(path: string): Promise<void>;
    /** Opens an episode file with the operating system's default application.
     * @param path - Filesystem path of the episode file.
     * @returns A promise that settles after the open attempt.
     */
    openTvEpisodeFile(path: string): Promise<void>;
}

export class TauriMediaLibraryRepository implements MediaLibraryRepository {
    /** Lists and converts persisted movie-file records.
     * @returns The stored movie files.
     */
    listMovieFiles(): Promise<MediaFile[]> {
          return invoke<MediaFileJSON[]>("list_movie_files").then(files =>
               files.map(file => MediaFileModel.fromJSON(file)),
          );
     }

     /** Lists and converts persisted TV-show summaries.
      * @returns The stored TV shows.
      */
     listTvShows(): Promise<TvShow[]> {
          return invoke<TvShowJSON[]>("list_tv_shows").then(shows =>
               shows.map(show => TvShowModel.fromJSON(show)),
          );
     }

     /** Loads and converts the details for one TV show.
      * @param id - Stable identifier of the show.
      * @returns The show details, or null when no show matches the identifier.
      */
     getTvShow(id: number): Promise<TvShowDetails | null> {
          return invoke<TvShowDetailsJSON | null>("get_tv_show", { id }).then(
               show => show ? TvShowDetailsModel.fromJSON(show) : null,
          );
     }

     /** Lists saved roots for one media kind.
      * @param mediaType - Kind of media roots to list.
      * @returns The matching saved roots.
      */
     listLibraryRoots(mediaType: MediaType): Promise<LibraryRoot[]> {
          return invoke<LibraryRoot[]>("list_library_roots", { mediaType });
     }

     /** Registers a root for the requested media kind.
      * @param path - Filesystem path of the root to register.
      * @param mediaType - Kind of media stored under the root.
      * @returns The saved root record.
      */
     addLibraryRoot(path: string, mediaType: MediaType): Promise<LibraryRoot> {
          return invoke<LibraryRoot>("add_library_root", { path, mediaType });
     }

     /** Removes a root registration without deleting its media files.
      * @param path - Filesystem path of the root to remove.
      * @param mediaType - Kind of media associated with the root.
      * @returns A promise that settles after removal completes.
      */
     removeLibraryRoot(path: string, mediaType: MediaType): Promise<void> {
          return invoke("remove_library_root", { path, mediaType });
     }

     /** Retries opening the local library database.
      * @returns A promise that settles after the initialization retry.
      */
     retryLibraryStorage(): Promise<void> {
          return invoke("retry_library_storage");
     }

     /** Requests a scan for the requested media kind.
      * @param mediaType - Kind of media to scan.
      * @returns The scan counts and any collected errors.
      */
     scanLibrary(mediaType: MediaType): Promise<LibraryScanSummary> {
          return invoke<LibraryScanSummary>("scan_library", { mediaType });
     }

     /** Opens a movie file with the operating system's default application.
      * @param path - Filesystem path of the movie file.
      * @returns A promise that settles after the open attempt.
      */
     openMovieFile(path: string): Promise<void> {
          return invoke("open_movie_file", { path });
     }

     /** Opens an episode file with the operating system's default application.
      * @param path - Filesystem path of the episode file.
      * @returns A promise that settles after the open attempt.
      */
     openTvEpisodeFile(path: string): Promise<void> {
          return invoke("open_tv_episode_file", { path });
     }
}
