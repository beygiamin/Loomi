import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { Card, CardContent, CardFooter } from "@/components/ui/card";
import { buttonVariants } from "@/components/ui/button/Button";
import { useMediaLibrary } from "@/features/media/MediaLibraryProvider";
import styles from "./Home.module.css";
import typographyStyles from "@/styles/typography.module.css";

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
          <section className={styles.page}>
               <h1 className={typographyStyles.pageTitle}>{t("pages.home.title")}</h1>
               <Card className={styles.card}>
                    <CardContent className={styles.cardContent}>
                         {isLoading.movie ? (
                              <p aria-live="polite" role="status">
                                   {isScanning.movie
                                      ? t("pages.home.scanning")
                                      : t("pages.home.loading")}
                              </p>
                         ) : loadError.movie ? (
                              <p
                                   aria-live="assertive"
                                   className={typographyStyles.error}
                                   role="alert"
                              >
                                   {t("pages.home.loadError")} {loadError.movie}
                              </p>
                         ) : (
                              <>
                                   {scanError.movie && (
                                        <p
                                             aria-live="assertive"
                                             className={typographyStyles.error}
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
                                                  className={`${typographyStyles.bodySmall} ${typographyStyles.muted}`}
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
                                   <p className={`${typographyStyles.bodySmall} ${typographyStyles.muted}`}>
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
                                   className={typographyStyles.error}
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
                                           className={typographyStyles.error}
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
                                                className={`${typographyStyles.bodySmall} ${typographyStyles.muted}`}
                                                role="status"
                                           >
                                                {t("pages.movies.scanPartialError", {
                                                     count: scanSummary.tv_show
                                                          .errorCount,
                                                })}
                                           </p>
                                      )}
                                   <p className={`${typographyStyles.bodySmall} ${typographyStyles.muted}`}>
                                      {t("pages.home.tvShowSummary", {
                                           count: tvShows.length,
                                      })}
                                   </p>
                              </>
                         )}
                    </CardContent>
                    <CardFooter className={styles.cardFooter}>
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
