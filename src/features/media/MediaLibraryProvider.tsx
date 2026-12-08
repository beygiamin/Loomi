import {
     createContext,
     useCallback,
     useContext,
     useEffect,
     useRef,
     useState,
     type ReactNode,
} from "react";
import { invoke } from "@tauri-apps/api/core";
import type {
     LibraryScanSummary,
     MediaFile,
     MediaType,
     TvShow,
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
};

const emptyPerType = <T,>(value: T): PerType<T> => ({
     movie: value,
     tv_show: value,
});

const MediaLibraryContext = createContext<MediaLibraryContextValue | null>(null);

type MediaLibraryProviderProps = {
     children: ReactNode;
};

export function MediaLibraryProvider({ children }: MediaLibraryProviderProps) {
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

     const refreshMedia = useCallback(async (mediaType: MediaType) => {
          try {
               if (mediaType === "movie") {
                    setMovies(await invoke<MediaFile[]>("list_movie_files"));
               } else {
                    setTvShows(await invoke<TvShow[]>("list_tv_shows"));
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
     }, []);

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
                         const summary = await invoke<LibraryScanSummary>(
                              "scan_library",
                              { mediaType },
                         );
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
          [refreshMedia],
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
