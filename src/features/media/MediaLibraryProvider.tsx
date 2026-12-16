import {
     createContext,
     useCallback,
     useContext,
     useEffect,
     useRef,
     useState,
     type ReactNode,
} from "react";
import {
     TauriMediaLibraryRepository,
     type MediaLibraryRepository,
} from "./repository";
import type {
     LibraryRoot,
     LibraryScanSummary,
     MediaFile,
     MediaType,
     TvShow,
     TvShowDetails,
} from "./types";

type PerType<T> = Record<MediaType, T>;

type MediaLibraryContextValue = {
     movies: MediaFile[];
     tvShows: TvShow[];
     isLoading: PerType<boolean>;
     isScanning: PerType<boolean>;
     loadError: PerType<string | null>;
     scanError: PerType<string | null>;
     scanSummary: PerType<LibraryScanSummary | null>;
     /** Scans configured roots for the selected media kind.
      * @param mediaType - Kind of media to scan.
      * @returns A promise that settles when the scan and refresh finish.
      */
     scanLibrary: (mediaType: MediaType) => Promise<void>;
     /** Reloads the persisted media entries for one media kind.
      * @param mediaType - Kind of media entries to load.
      * @returns A promise that settles after the library state is refreshed.
      */
     refreshMedia: (mediaType: MediaType) => Promise<void>;
     /** Loads details for a TV show by its database identifier.
      * @param id - Stable identifier of the show.
      * @returns The show details, or null when no show has that identifier.
      */
     getTvShow: (id: number) => Promise<TvShowDetails | null>;
     /** Lists saved media roots of the requested kind.
      * @param mediaType - Kind of media roots to list.
      * @returns The matching saved roots.
      */
     listLibraryRoots: (mediaType: MediaType) => Promise<LibraryRoot[]>;
     /** Registers a media root, or returns its existing registration.
      * @param path - Filesystem path of the root to register.
      * @param mediaType - Kind of media stored under the root.
      * @returns The saved root record.
      */
     addLibraryRoot: (
          path: string,
          mediaType: MediaType,
     ) => Promise<LibraryRoot>;
     /** Removes the matching root registration without deleting media files.
      * @param path - Filesystem path of the root to remove.
      * @param mediaType - Kind of media associated with the root.
      * @returns A promise that settles after removal completes.
      */
     removeLibraryRoot: (path: string, mediaType: MediaType) => Promise<void>;
     /** Retries opening local library storage after initialization failed.
      * @returns A promise that settles after the retry completes.
      */
     retryLibraryStorage: () => Promise<void>;
     /** Opens a movie file with the operating system's default application.
      * @param path - Filesystem path of the movie file.
      * @returns A promise that settles after the open attempt.
      */
     openMovieFile: (path: string) => Promise<void>;
     /** Opens a TV episode file with the operating system's default application.
      * @param path - Filesystem path of the episode file.
      * @returns A promise that settles after the open attempt.
      */
     openTvEpisodeFile: (path: string) => Promise<void>;
};

/** Creates an object whose media-kind keys share the supplied initial value.
 * @typeParam T - Type of each media-kind value.
 * @param value - Initial value assigned to both supported media kinds.
 * @returns A record containing movie and TV-show values.
 */
const emptyPerType = <T,>(value: T): PerType<T> => ({
     movie: value,
     tv_show: value,
});

const MediaLibraryContext = createContext<MediaLibraryContextValue | null>(null);

type MediaLibraryProviderProps = {
     children: ReactNode;
     repository?: MediaLibraryRepository;
};

export function MediaLibraryProvider({
     children,
     repository,
}: MediaLibraryProviderProps) {
     const [tauriRepository] = useState(
          () => new TauriMediaLibraryRepository(),
     );
     const mediaRepository = repository ?? tauriRepository;
     const [movies, setMovies] = useState<MediaFile[]>([]);
     const [tvShows, setTvShows] = useState<TvShow[]>([]);
     const [isLoading, setIsLoading] = useState(() => emptyPerType(true));
     const [isScanning, setIsScanning] = useState(() => emptyPerType(false));
     const [loadError, setLoadError] = useState<PerType<string | null>>(() =>
          emptyPerType(null),
     );
     const [scanError, setScanError] = useState<PerType<string | null>>(() =>
          emptyPerType(null),
     );
     const [scanSummary, setScanSummary] = useState<
          PerType<LibraryScanSummary | null>
     >(() => emptyPerType(null));
     const scanPromises = useRef<Partial<Record<MediaType, Promise<void>>>>({});

     /** Loads detailed data for the requested TV show.
      * @param id - Stable identifier of the show.
      * @returns The show details, or null if the show does not exist.
      */
     const getTvShow = useCallback(
          (id: number) => mediaRepository.getTvShow(id),
          [mediaRepository],
     );

     /** Lists saved roots for one media kind.
      * @param mediaType - Kind of media roots to list.
      * @returns The matching saved roots.
      */
     const listLibraryRoots = useCallback(
          (mediaType: MediaType) => mediaRepository.listLibraryRoots(mediaType),
          [mediaRepository],
     );

     /** Registers a media root of the requested kind.
      * @param path - Filesystem path of the root to register.
      * @param mediaType - Kind of media stored under the root.
      * @returns The saved root record.
      */
     const addLibraryRoot = useCallback(
          (path: string, mediaType: MediaType) =>
               mediaRepository.addLibraryRoot(path, mediaType),
          [mediaRepository],
     );

     /** Removes a saved media root registration.
      * @param path - Filesystem path of the root to remove.
      * @param mediaType - Kind of media associated with the root.
      * @returns A promise that settles after removal completes.
      */
     const removeLibraryRoot = useCallback(
          (path: string, mediaType: MediaType) =>
               mediaRepository.removeLibraryRoot(path, mediaType),
          [mediaRepository],
     );

     /** Retries initialization of the local library database.
      * @returns A promise that settles after the retry completes.
      */
     const retryLibraryStorage = useCallback(
          () => mediaRepository.retryLibraryStorage(),
          [mediaRepository],
     );

     /** Opens a movie file using the operating system's default application.
      * @param path - Filesystem path of the movie file.
      * @returns A promise that settles after the open attempt.
      */
     const openMovieFile = useCallback(
          (path: string) => mediaRepository.openMovieFile(path),
          [mediaRepository],
     );

     /** Opens an episode file using the operating system's default application.
      * @param path - Filesystem path of the episode file.
      * @returns A promise that settles after the open attempt.
      */
     const openTvEpisodeFile = useCallback(
          (path: string) => mediaRepository.openTvEpisodeFile(path),
          [mediaRepository],
     );

     /** Loads media entries and stores any load error in provider state.
      * @param mediaType - Kind of media entries to refresh.
      * @returns A promise that settles after the repository request.
      */
     const refreshMedia = useCallback(async (mediaType: MediaType) => {
          try {
               if (mediaType === "movie") {
                    setMovies(await mediaRepository.listMovieFiles());
               } else {
                    setTvShows(await mediaRepository.listTvShows());
               }
               setLoadError(current => ({ ...current, [mediaType]: null }));
          } catch (error) {
               console.error(`Unable to load ${mediaType} library:`, error);
               setLoadError(current => ({
                    ...current,
                    [mediaType]: String(error),
               }));
          } finally {
               setIsLoading(current => ({ ...current, [mediaType]: false }));
          }
     }, [mediaRepository]);

     /** Scans configured roots, prevents duplicate concurrent scans, and refreshes entries.
      * @param mediaType - Kind of media to scan.
      * @returns A promise that settles after scanning and refreshing complete.
      */
     const scanLibrary = useCallback(
          async (mediaType: MediaType) => {
               const existingScan = scanPromises.current[mediaType];
               if (existingScan) {
                    return existingScan;
               }

               setIsScanning(current => ({ ...current, [mediaType]: true }));
               setScanError(current => ({ ...current, [mediaType]: null }));
               setScanSummary(current => ({ ...current, [mediaType]: null }));
               const currentScan = (async () => {
                    try {
                         const summary =
                              await mediaRepository.scanLibrary(mediaType);
                         setScanSummary(current => ({
                              ...current,
                              [mediaType]: summary,
                         }));
                    } catch (error) {
                         console.error(
                              `Unable to scan the ${mediaType} library:`,
                              error,
                         );
                         setScanError(current => ({
                              ...current,
                              [mediaType]: String(error),
                         }));
                    }

                    try {
                         await refreshMedia(mediaType);
                    } finally {
                         setIsScanning(current => ({
                              ...current,
                              [mediaType]: false,
                         }));
                    }
               })();
               scanPromises.current[mediaType] = currentScan;

               try {
                    await currentScan;
               } finally {
                    delete scanPromises.current[mediaType];
               }
          },
          [refreshMedia, mediaRepository],
     );

     useEffect(() => {
          void scanLibrary("movie");
          void scanLibrary("tv_show");
     }, [scanLibrary]);

     return (
          <MediaLibraryContext.Provider
               value={{
                    movies,
                    tvShows,
                    isLoading,
                    isScanning,
                    loadError,
                    scanError,
                    scanSummary,
                    scanLibrary,
                    refreshMedia,
                    getTvShow,
                    listLibraryRoots,
                    addLibraryRoot,
                    removeLibraryRoot,
                    retryLibraryStorage,
                    openMovieFile,
                    openTvEpisodeFile,
               }}
          >
               {children}
          </MediaLibraryContext.Provider>
     );
}

/** Returns the media-library context or throws when no provider is present.
 * @returns The current media-library state and operations.
 * @throws Error if called outside a MediaLibraryProvider.
 */
export function useMediaLibrary() {
     const context = useContext(MediaLibraryContext);
     if (!context) {
          throw new Error(
               "useMediaLibrary must be used within a MediaLibraryProvider",
          );
     }

     return context;
}
