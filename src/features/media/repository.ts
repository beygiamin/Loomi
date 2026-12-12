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
     listMovieFiles(): Promise<MediaFile[]>;
     listTvShows(): Promise<TvShow[]>;
     getTvShow(id: number): Promise<TvShowDetails | null>;
     listLibraryRoots(mediaType: MediaType): Promise<LibraryRoot[]>;
     addLibraryRoot(path: string, mediaType: MediaType): Promise<LibraryRoot>;
     removeLibraryRoot(path: string, mediaType: MediaType): Promise<void>;
     retryLibraryStorage(): Promise<void>;
     scanLibrary(mediaType: MediaType): Promise<LibraryScanSummary>;
     openMovieFile(path: string): Promise<void>;
     openTvEpisodeFile(path: string): Promise<void>;
}

export class TauriMediaLibraryRepository implements MediaLibraryRepository {
     listMovieFiles(): Promise<MediaFile[]> {
          return invoke<MediaFileJSON[]>("list_movie_files").then(files =>
               files.map(file => MediaFileModel.fromJSON(file)),
          );
     }

     listTvShows(): Promise<TvShow[]> {
          return invoke<TvShowJSON[]>("list_tv_shows").then(shows =>
               shows.map(show => TvShowModel.fromJSON(show)),
          );
     }

     getTvShow(id: number): Promise<TvShowDetails | null> {
          return invoke<TvShowDetailsJSON | null>("get_tv_show", { id }).then(
               show => show ? TvShowDetailsModel.fromJSON(show) : null,
          );
     }

     listLibraryRoots(mediaType: MediaType): Promise<LibraryRoot[]> {
          return invoke<LibraryRoot[]>("list_library_roots", { mediaType });
     }

     addLibraryRoot(path: string, mediaType: MediaType): Promise<LibraryRoot> {
          return invoke<LibraryRoot>("add_library_root", { path, mediaType });
     }

     removeLibraryRoot(path: string, mediaType: MediaType): Promise<void> {
          return invoke("remove_library_root", { path, mediaType });
     }

     retryLibraryStorage(): Promise<void> {
          return invoke("retry_library_storage");
     }

     scanLibrary(mediaType: MediaType): Promise<LibraryScanSummary> {
          return invoke<LibraryScanSummary>("scan_library", { mediaType });
     }

     openMovieFile(path: string): Promise<void> {
          return invoke("open_movie_file", { path });
     }

     openTvEpisodeFile(path: string): Promise<void> {
          return invoke("open_tv_episode_file", { path });
     }
}
