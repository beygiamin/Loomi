import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { useLibrary } from "@/features/movies/LibraryProvider";

export default function Home() {
     const { t } = useTranslation();
     const {
          files,
          isLoading,
          isScanning,
          loadError,
          scanError,
          scanSummary,
     } = useLibrary();
     const availableCount = files.filter(
          file => file.availability === "available",
     ).length;

     return (
          <section className="flex flex-col gap-8">
               <h1 className="type-page-title">{t("pages.home.title")}</h1>
               {isLoading ? (
                    <p aria-live="polite" role="status">
                         {isScanning
                              ? t("pages.home.scanning")
                              : t("pages.home.loading")}
                    </p>
               ) : loadError ? (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.home.loadError")} {loadError}
                    </p>
               ) : (
                    <>
                         {scanError && (
                              <p
                                   aria-live="assertive"
                                   className="type-error"
                                   role="alert"
                              >
                                   {t("pages.movies.scanError")} {scanError}
                              </p>
                         )}
                         {scanSummary && scanSummary.errorCount > 0 && (
                              <p
                                   aria-live="polite"
                                   className="text-sm text-muted-foreground"
                                   role="status"
                              >
                                   {t("pages.movies.scanPartialError", {
                                        count: scanSummary.errorCount,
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
                              {isScanning && (
                                   <p aria-live="polite" role="status">
                                        {t("pages.home.scanning")}
                                   </p>
                              )}
                              <Link
                                   className="w-fit rounded-lg bg-primary px-3 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/80"
                                   to="/movies"
                              >
                                   {t("pages.home.browseMovies")}
                              </Link>
                         </div>
                    </>
               )}
          </section>
     );
}
