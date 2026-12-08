import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { useMediaLibrary } from "@/features/media/MediaLibraryProvider";

export default function Home() {
     const { t } = useTranslation();
     const {
          movies: files,
          tvShows,
          isLoading,
          isScanning,
          loadError,
          scanError,
          scanSummary,
     } = useMediaLibrary();
     const availableCount = files.filter(
          file => file.availability === "available",
     ).length;

     return (
          <section className="flex flex-col gap-8">
               <h1 className="type-page-title">{t("pages.home.title")}</h1>
               {isLoading.movie ? (
                    <p aria-live="polite" role="status">
                         {isScanning.movie
                              ? t("pages.home.scanning")
                              : t("pages.home.loading")}
                    </p>
               ) : loadError.movie ? (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.home.loadError")} {loadError.movie}
                    </p>
               ) : (
                    <>
                         {scanError.movie && (
                              <p
                                   aria-live="assertive"
                                   className="type-error"
                                   role="alert"
                              >
                                   {t("pages.movies.scanError")} {scanError.movie}
                              </p>
                         )}
                         {scanSummary.movie && scanSummary.movie.errorCount > 0 && (
                              <p
                                   aria-live="polite"
                                   className="text-sm text-muted-foreground"
                                   role="status"
                              >
                                   {t("pages.movies.scanPartialError", {
                                        count: scanSummary.movie.errorCount,
                                   })}
                              </p>
                         )}
                         <div className="flex flex-col gap-4 rounded-lg border border-border p-6">
                              <p>
                                   {t("pages.home.librarySummary", {
                                        count: files.length,
                                   })}
                              </p>
                              <p className="text-sm text-muted-foreground">
                                   {t("pages.home.availableSummary", {
                                        count: availableCount,
                                   })}
                              </p>
                              <p className="text-sm text-muted-foreground">
                                   {t("pages.home.tvShowSummary", {
                                        count: tvShows.length,
                                   })}
                              </p>
                              {isScanning.movie && (
                                   <p aria-live="polite" role="status">
                                        {t("pages.home.scanning")}
                                   </p>
                              )}
                              <div className="flex flex-wrap gap-3">
                                   <Link
                                        className="w-fit rounded-lg bg-primary px-3 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/80"
                                        to="/movies"
                                   >
                                        {t("pages.home.browseMovies")}
                                   </Link>
                                   <Link
                                        className="w-fit rounded-lg border border-border px-3 py-2 text-sm font-medium hover:bg-muted"
                                        to="/tv-shows"
                                   >
                                        {t("pages.home.browseTvShows")}
                                   </Link>
                              </div>
                         </div>
                    </>
               )}
          </section>
     );
}
