import { useMemo, useState } from "react";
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
import styles from "./Movies.module.css";
import typographyStyles from "@/styles/typography.module.css";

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
          openMovieFile,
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

     /** Opens a movie file and refreshes availability after a failed launch.
      * @param path - Path of the movie file to open.
      * @param fileId - Library identifier used to show the pending state.
      * @returns A promise that settles after the open attempt and refresh.
      */
     async function openFile(path: string, fileId: number) {
          setLaunchError(null);
          setOpeningFileId(fileId);

          try {
               await openMovieFile(path);
          } catch (error) {
               console.error(`Unable to launch movie file '${path}':`, error);
               setLaunchError(String(error));
               await refreshMedia("movie");
          } finally {
               setOpeningFileId(null);
          }
     }

     return (
          <section className={styles.page}>
               <h1 className={typographyStyles.pageTitle}>{t("pages.movies.title")}</h1>
               <div className={styles.controls}>
                    <Input
                         aria-label={t("pages.movies.search")}
                         className={styles.searchInput}
                         onChange={event => setSearch(event.currentTarget.value)}
                         placeholder={t("pages.movies.searchPlaceholder")}
                         type="search"
                         value={search}
                    />
                    <Button
                         className={styles.scanButton}
                         disabled={isMovieScanning}
                         onClick={() => void scanLibrary("movie")}
                         type="button"
                         variant="outline"
                    >
                         <RefreshCw
                              data-icon="inline-start"
                              className={isMovieScanning ? styles.spinningIcon : undefined}
                         />
                         {isMovieScanning
                              ? t("pages.movies.scanning")
                              : t("pages.movies.rescan")}
                    </Button>
               </div>
               {launchError && (
                    <p aria-live="assertive" className={typographyStyles.error} role="alert">
                         {t("pages.movies.launchError")} {launchError}
                    </p>
               )}
               {movieScanError && (
                    <p aria-live="assertive" className={typographyStyles.error} role="alert">
                         {t("pages.movies.scanError")} {movieScanError}
                    </p>
               )}
               {isLoading.movie ? (
                    <p aria-live="polite" role="status">
                         {t("pages.movies.loading")}
                    </p>
               ) : movieLoadError ? (
                    <p aria-live="assertive" className={typographyStyles.error} role="alert">
                         {t("pages.movies.loadError")} {movieLoadError}
                    </p>
               ) : files.length === 0 ? (
                    <Empty className={styles.emptyState}>
                         <EmptyHeader className={styles.emptyHeader}>
                              <EmptyDescription className={styles.emptyDescription}>
                                   {t("pages.movies.empty")}
                              </EmptyDescription>
                         </EmptyHeader>
                    </Empty>
               ) : matchingFiles.length === 0 ? (
                    <Empty className={styles.emptyState}>
                         <EmptyHeader className={styles.emptyHeader}>
                              <EmptyDescription className={styles.emptyDescription}>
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
                    <div className={styles.scanSummary}>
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
                                   <ul className={styles.scanErrors}>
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
