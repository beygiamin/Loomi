import { useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button/Button";
import { Input } from "@/components/ui/Input";
import { useLibrary } from "../LibraryProvider";
import { MovieGrid } from "../components/MovieGrid";

export default function Movies() {
     const { t } = useTranslation();
     const {
          files,
          isLoading,
          isScanning,
          loadError,
          scanError,
          scanLibrary,
          scanSummary,
          refreshFiles,
     } = useLibrary();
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
               await refreshFiles();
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
                         disabled={isScanning}
                         onClick={() => void scanLibrary()}
                         type="button"
                         variant="outline"
                    >
                         <RefreshCw
                              data-icon="inline-start"
                              className={isScanning ? "animate-spin" : undefined}
                         />
                         {isScanning
                              ? t("pages.movies.scanning")
                              : t("pages.movies.rescan")}
                    </Button>
               </div>
               {launchError && (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.movies.launchError")} {launchError}
                    </p>
               )}
               {scanError && (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.movies.scanError")} {scanError}
                    </p>
               )}
               {isLoading ? (
                    <p aria-live="polite" role="status">
                         {t("pages.movies.loading")}
                    </p>
               ) : loadError ? (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.movies.loadError")} {loadError}
                    </p>
               ) : files.length === 0 ? (
                    <p>{t("pages.movies.empty")}</p>
               ) : matchingFiles.length === 0 ? (
                    <p>{t("pages.movies.noSearchResults")}</p>
               ) : (
                    <MovieGrid
                         files={matchingFiles}
                         onOpen={file => void openFile(file.path, file.id)}
                         openingFileId={openingFileId}
                    />
               )}
               {scanSummary && (
                    <div className="flex flex-col gap-1 text-sm text-muted-foreground">
                         <p aria-live="polite" role="status">
                              {t("pages.movies.scanSummary", {
                                   rootsScanned: scanSummary.rootsScanned,
                                   rootsTotal: scanSummary.rootsTotal,
                                   filesDiscovered: scanSummary.filesDiscovered,
                                   filesMarkedMissing:
                                        scanSummary.filesMarkedMissing,
                              })}
                         </p>
                         {scanSummary.errorCount > 0 && (
                              <div aria-live="polite" role="status">
                                   <p>
                                        {t("pages.movies.scanPartialError", {
                                             count: scanSummary.errorCount,
                                        })}
                                   </p>
                                   <ul className="flex flex-col gap-1">
                                        {scanSummary.errors.map(error => (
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
