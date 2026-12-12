import { useState } from "react";
import { Link, useParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { ArrowLeft, Play } from "lucide-react";
import { Button } from "@/components/ui/button/Button";
import {
     Card,
     CardContent,
     CardFooter,
     CardHeader,
} from "@/components/ui/card";
import { useMediaLibrary } from "@/features/media/MediaLibraryProvider";
import styles from "./MovieDetails.module.css";
import typographyStyles from "@/styles/typography.module.css";

export default function MovieDetails() {
     const { id } = useParams<{ id: string }>();
     const { t } = useTranslation();
     const { movies: files, isLoading, loadError, refreshMedia, openMovieFile } =
          useMediaLibrary();
     const [launchError, setLaunchError] = useState<string | null>(null);
     const movieFileId = Number(id);
     const file = Number.isSafeInteger(movieFileId)
          ? files.find(movieFile => movieFile.id === movieFileId)
          : undefined;

     /** Opens the current movie and refreshes library state if it is unavailable.
      * @returns A promise that settles after the open attempt and any refresh.
      */
     async function openFile() {
          if (!file) {
               return;
          }

          setLaunchError(null);
          try {
               await openMovieFile(file.path);
          } catch (error) {
               console.error(
                    `Unable to launch movie file '${file.path}':`,
                    error,
               );
               setLaunchError(String(error));
               await refreshMedia("movie");
          }
     }

     return (
          <section className={styles.page}>
               <div className={styles.header}>
                    <Link
                         className={styles.backLink}
                         to="/movies"
                    >
                         <ArrowLeft aria-hidden="true" />
                         {t("pages.movieDetails.backToMovies")}
                    </Link>
                    <h1 className={typographyStyles.pageTitle}>
                         {t("pages.movieDetails.title")}
                    </h1>
               </div>
               {launchError && (
                    <p aria-live="assertive" className={typographyStyles.error} role="alert">
                         {t("pages.movies.launchError")} {launchError}
                    </p>
               )}
               {isLoading.movie ? (
                    <p aria-live="polite" role="status">
                         {t("pages.movies.loading")}
                    </p>
               ) : loadError.movie ? (
                    <p aria-live="assertive" className={typographyStyles.error} role="alert">
                         {t("pages.movies.loadError")} {loadError.movie}
                    </p>
               ) : file ? (
                    <Card className={styles.card}>
                         <CardHeader className={styles.cardHeader}>
                              <h2 className={styles.title}>
                                   {file.filename}
                              </h2>
                         </CardHeader>
                         <CardContent className={styles.cardContent}>
                              <dl className={styles.detailsList}>
                                   <div className={styles.detailItem}>
                                        <dt className={typographyStyles.fieldLabel}>
                                             {t("pages.movieDetails.path")}
                                        </dt>
                                        <dd className={styles.filePath} dir="ltr">
                                             {file.path}
                                        </dd>
                                   </div>
                                   <div className={styles.detailItem}>
                                        <dt className={typographyStyles.fieldLabel}>
                                             {t("pages.movieDetails.fileSize")}
                                        </dt>
                                        <dd>
                                             {file.fileSizeBytes === null
                                                  ? t(
                                                         "pages.movieDetails.unknownFileSize",
                                                    )
                                                  : t(
                                                         file.fileSizeBytes === 1
                                                              ? "pages.movieDetails.bytes.one"
                                                              : "pages.movieDetails.bytes.other",
                                                         {
                                                              count: file.fileSizeBytes,
                                                         },
                                                    )}
                                        </dd>
                                   </div>
                                   <div className={styles.detailItem}>
                                        <dt className={typographyStyles.fieldLabel}>
                                             {t("pages.movieDetails.availability")}
                                        </dt>
                                        <dd>
                                             {t(
                                                  `pages.movies.availability.${file.availability}`,
                                             )}
                                        </dd>
                                   </div>
                              </dl>
                         </CardContent>
                         <CardFooter className={styles.cardFooter}>
                              <Button
                                   onClick={() => void openFile()}
                                   type="button"
                              >
                                   <Play data-icon="inline-start" />
                                   {t("pages.movies.open")}
                              </Button>
                         </CardFooter>
                    </Card>
               ) : (
                    <p>{t("pages.movieDetails.notFound")}</p>
               )}
          </section>
     );
}
