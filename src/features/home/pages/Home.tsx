import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { Card, CardContent, CardFooter } from "@/components/ui/card";
import { buttonVariants } from "@/components/ui/button/Button";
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
               <Card className="gap-4 rounded-lg border border-border bg-transparent py-6 shadow-none ring-0">
                    <CardContent className="flex flex-col gap-4 px-6">
                         {isLoading.movie ? (
                              <p aria-live="polite" role="status">
                                   {isScanning.movie
                                      ? t("pages.home.scanning")
                                      : t("pages.home.loading")}
                              </p>
                         ) : loadError.movie ? (
                              <p
                                   aria-live="assertive"
                                   className="type-error"
                                   role="alert"
                              >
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
                                             {t("pages.movies.scanError")}{" "}
                                             {scanError.movie}
                                        </p>
                                   )}
                                   {scanSummary.movie &&
                                        scanSummary.movie.errorCount > 0 && (
                                             <p
                                                  aria-live="polite"
                                                  className="text-sm text-muted-foreground"
                                                  role="status"
                                             >
                                                {t("pages.movies.scanPartialError", {
                                                     count: scanSummary.movie
                                                          .errorCount,
                                                })}
                                             </p>
                                        )}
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
                                   {isScanning.movie && (
                                        <p aria-live="polite" role="status">
                                             {t("pages.home.scanning")}
                                        </p>
                                   )}
                              </>
                         )}
                         {isLoading.tv_show ? (
                              <p aria-live="polite" role="status">
                                   {isScanning.tv_show
                                      ? t("pages.tvShows.scanning")
                                      : t("pages.tvShows.loading")}
                              </p>
                         ) : loadError.tv_show ? (
                              <p
                                   aria-live="assertive"
                                   className="type-error"
                                   role="alert"
                              >
                                   {t("pages.tvShows.loadError")}{" "}
                                   {loadError.tv_show}
                              </p>
                         ) : (
                              <>
                                   {scanError.tv_show && (
                                      <p
                                           aria-live="assertive"
                                           className="type-error"
                                           role="alert"
                                      >
                                           {t("pages.tvShows.scanError")}{" "}
                                           {scanError.tv_show}
                                      </p>
                                   )}
                                   {scanSummary.tv_show &&
                                      scanSummary.tv_show.errorCount > 0 && (
                                           <p
                                                aria-live="polite"
                                                className="text-sm text-muted-foreground"
                                                role="status"
                                           >
                                                {t("pages.movies.scanPartialError", {
                                                     count: scanSummary.tv_show
                                                          .errorCount,
                                                })}
                                           </p>
                                      )}
                                   <p className="text-sm text-muted-foreground">
                                      {t("pages.home.tvShowSummary", {
                                           count: tvShows.length,
                                      })}
                                   </p>
                              </>
                         )}
                    </CardContent>
                    <CardFooter className="flex flex-wrap gap-3 border-0 bg-transparent px-6 pt-0 pb-0">
                         <Link
                              className={buttonVariants({
                                   size: "lg",
                                   variant: "default",
                              })}
                              to="/movies"
                         >
                              {t("pages.home.browseMovies")}
                         </Link>
                         <Link
                              className={buttonVariants({
                                   size: "lg",
                                   variant: "outline",
                              })}
                              to="/tv-shows"
                         >
                              {t("pages.home.browseTvShows")}
                         </Link>
                    </CardFooter>
               </Card>
          </section>
     );
}
