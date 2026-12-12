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
     scanLibrary: (mediaType: MediaType) => Promise<void>;
     refreshMedia: (mediaType: MediaType) => Promise<void>;
     getTvShow: (id: number) => Promise<TvShowDetails | null>;
     listLibraryRoots: (mediaType: MediaType) => Promise<LibraryRoot[]>;
     addLibraryRoot: (
          path: string,
          mediaType: MediaType,
     ) => Promise<LibraryRoot>;
     removeLibraryRoot: (path: string, mediaType: MediaType) => Promise<void>;
     retryLibraryStorage: () => Promise<void>;
     openMovieFile: (path: string) => Promise<void>;
     openTvEpisodeFile: (path: string) => Promise<void>;
};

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
     const getTvShow = useCallback(
          (id: number) => mediaRepository.getTvShow(id),
          [mediaRepository],
     );
     const listLibraryRoots = useCallback(
          (mediaType: MediaType) => mediaRepository.listLibraryRoots(mediaType),
          [mediaRepository],
     );
     const addLibraryRoot = useCallback(
          (path: string, mediaType: MediaType) =>
               mediaRepository.addLibraryRoot(path, mediaType),
          [mediaRepository],
     );
     const removeLibraryRoot = useCallback(
          (path: string, mediaType: MediaType) =>
               mediaRepository.removeLibraryRoot(path, mediaType),
          [mediaRepository],
     );
     const retryLibraryStorage = useCallback(
          () => mediaRepository.retryLibraryStorage(),
          [mediaRepository],
     );
     const openMovieFile = useCallback(
          (path: string) => mediaRepository.openMovieFile(path),
          [mediaRepository],
     );
     const openTvEpisodeFile = useCallback(
          (path: string) => mediaRepository.openTvEpisodeFile(path),
          [mediaRepository],
     );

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

export function useMediaLibrary() {
     const context = useContext(MediaLibraryContext);
     if (!context) {
          throw new Error(
               "useMediaLibrary must be used within a MediaLibraryProvider",
          );
     }

     return context;
}
