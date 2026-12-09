import { useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button/Button";
import {
     Empty,
     EmptyDescription,
     EmptyHeader,
} from "@/components/ui/empty";
import { Input } from "@/components/ui/Input";
import { useMediaLibrary } from "@/features/media/MediaLibraryProvider";
import { MovieGrid } from "../components/MovieGrid";

export default function Movies() {
     const { t } = useTranslation();
     const {
          movies: files,
          isLoading,
          isScanning,
          loadError,
          scanError,
          scanLibrary,
          scanSummary,
          refreshMedia,
     } = useMediaLibrary();
     const isMovieScanning = isScanning.movie;
     const movieLoadError = loadError.movie;
     const movieScanError = scanError.movie;
     const movieScanSummary = scanSummary.movie;
     const [search, setSearch] = useState("");
     const [launchError, setLaunchError] = useState<string | null>(null);
     const [openingFileId, setOpeningFileId] = useState<number | null>(null);
     const matchingFiles = useMemo(() => {
          const query = search.trim().toLowerCase();
          return files.filter(file =>
               file.filename.toLowerCase().includes(query),
          );
     }, [files, search]);

     async function openFile(path: string, fileId: number) {
          setLaunchError(null);
          setOpeningFileId(fileId);

          try {
               await invoke("open_movie_file", { path });
          } catch (error) {
               console.error(`Unable to launch movie file '${path}':`, error);
               setLaunchError(String(error));
               await refreshMedia("movie");
          } finally {
               setOpeningFileId(null);
          }
     }

     return (
          <section className="flex flex-col gap-6">
               <h1 className="type-page-title">{t("pages.movies.title")}</h1>
               <div className="flex flex-wrap items-center gap-3">
                    <Input
                         aria-label={t("pages.movies.search")}
                         className="max-w-sm"
                         onChange={event => setSearch(event.currentTarget.value)}
                         placeholder={t("pages.movies.searchPlaceholder")}
                         type="search"
                         value={search}
                    />
                    <Button
                         disabled={isMovieScanning}
                         onClick={() => void scanLibrary("movie")}
                         type="button"
                         variant="outline"
                    >
                         <RefreshCw
                              data-icon="inline-start"
                              className={isMovieScanning ? "animate-spin" : undefined}
                         />
                         {isMovieScanning
                              ? t("pages.movies.scanning")
                              : t("pages.movies.rescan")}
                    </Button>
               </div>
               {launchError && (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.movies.launchError")} {launchError}
                    </p>
               )}
               {movieScanError && (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.movies.scanError")} {movieScanError}
                    </p>
               )}
               {isLoading.movie ? (
                    <p aria-live="polite" role="status">
                         {t("pages.movies.loading")}
                    </p>
               ) : movieLoadError ? (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.movies.loadError")} {movieLoadError}
                    </p>
               ) : files.length === 0 ? (
                    <Empty className="items-start justify-start gap-0 border-0 p-0 text-start">
                         <EmptyHeader className="items-start gap-0">
                              <EmptyDescription className="text-start text-foreground">
                                   {t("pages.movies.empty")}
                              </EmptyDescription>
                         </EmptyHeader>
                    </Empty>
               ) : matchingFiles.length === 0 ? (
                    <Empty className="items-start justify-start gap-0 border-0 p-0 text-start">
                         <EmptyHeader className="items-start gap-0">
                              <EmptyDescription className="text-start text-foreground">
                                   {t("pages.movies.noSearchResults")}
                              </EmptyDescription>
                         </EmptyHeader>
                    </Empty>
               ) : (
                    <MovieGrid
                         files={matchingFiles}
                         onOpen={file => void openFile(file.path, file.id)}
                         openingFileId={openingFileId}
                    />
               )}
               {movieScanSummary && (
                    <div className="flex flex-col gap-1 text-sm text-muted-foreground">
                         <p aria-live="polite" role="status">
                              {t("pages.movies.scanSummary", {
                                   rootsScanned: movieScanSummary.rootsScanned,
                                   rootsTotal: movieScanSummary.rootsTotal,
                                   filesDiscovered: movieScanSummary.filesDiscovered,
                                   filesMarkedMissing:
                                        movieScanSummary.filesMarkedMissing,
                              })}
                         </p>
                         {movieScanSummary.errorCount > 0 && (
                              <div aria-live="polite" role="status">
                                   <p>
                                        {t("pages.movies.scanPartialError", {
                                             count: movieScanSummary.errorCount,
                                        })}
                                   </p>
                                   <ul className="flex flex-col gap-1">
                                        {movieScanSummary.errors.map(error => (
                                             <li dir="ltr" key={error}>
                                                  {error}
                                             </li>
                                        ))}
                                   </ul>
                              </div>
                         )}
                    </div>
               )}
          </section>
     );
}
