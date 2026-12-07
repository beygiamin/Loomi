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
import type { LibraryScanSummary, MovieFile } from "./types";

type LibraryContextValue = {
     files: MovieFile[];
     isLoading: boolean;
     isScanning: boolean;
     loadError: string | null;
     scanError: string | null;
     scanSummary: LibraryScanSummary | null;
     scanLibrary: () => Promise<void>;
     refreshFiles: () => Promise<void>;
};

const LibraryContext = createContext<LibraryContextValue | null>(null);

type LibraryProviderProps = {
     children: ReactNode;
};

export function LibraryProvider({ children }: LibraryProviderProps) {
     const [files, setFiles] = useState<MovieFile[]>([]);
     const [isLoading, setIsLoading] = useState(true);
     const [isScanning, setIsScanning] = useState(false);
     const [loadError, setLoadError] = useState<string | null>(null);
     const [scanError, setScanError] = useState<string | null>(null);
     const [scanSummary, setScanSummary] =
          useState<LibraryScanSummary | null>(null);
     const scanPromise = useRef<Promise<void> | null>(null);

     const refreshFiles = useCallback(async () => {
          try {
               setFiles(await invoke<MovieFile[]>("list_movie_files"));
               setLoadError(null);
          } catch (error) {
               console.error("Unable to load movie files:", error);
               setLoadError(String(error));
          } finally {
               setIsLoading(false);
          }
     }, []);

     const scanLibrary = useCallback(async () => {
          if (scanPromise.current) {
               return scanPromise.current;
          }

          setIsScanning(true);
          setScanError(null);
          setScanSummary(null);
          const currentScan = (async () => {
               try {
                    setScanSummary(
                         await invoke<LibraryScanSummary>("scan_library"),
                    );
               } catch (error) {
                    console.error("Unable to scan the movie library:", error);
                    setScanError(String(error));
               }

               try {
                    await refreshFiles();
               } finally {
                    setIsScanning(false);
               }
          })();
          scanPromise.current = currentScan;

          try {
               await currentScan;
          } finally {
               scanPromise.current = null;
          }
     }, [refreshFiles]);

     useEffect(() => {
          void scanLibrary();
     }, [scanLibrary]);

     return (
          <LibraryContext.Provider
               value={{
                    files,
                    isLoading,
                    isScanning,
                    loadError,
                    scanError,
                    scanSummary,
                    scanLibrary,
                    refreshFiles,
               }}
          >
               {children}
          </LibraryContext.Provider>
     );
}

export function useLibrary() {
     const context = useContext(LibraryContext);
     if (!context) {
          throw new Error("useLibrary must be used within a LibraryProvider");
     }

     return context;
}
