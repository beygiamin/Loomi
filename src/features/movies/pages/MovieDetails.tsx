import { useState } from "react";
import { Link, useParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { ArrowLeft, Play } from "lucide-react";
import { Button } from "@/components/ui/button/Button";
import {
     Card,
     CardContent,
     CardFooter,
     CardHeader,
} from "@/components/ui/card";
import { useMediaLibrary } from "@/features/media/MediaLibraryProvider";

export default function MovieDetails() {
     const { id } = useParams<{ id: string }>();
     const { t } = useTranslation();
     const { movies: files, isLoading, loadError, refreshMedia } =
          useMediaLibrary();
     const [launchError, setLaunchError] = useState<string | null>(null);
     const movieFileId = Number(id);
     const file = Number.isSafeInteger(movieFileId)
          ? files.find(movieFile => movieFile.id === movieFileId)
          : undefined;

     async function openFile() {
          if (!file) {
               return;
          }

          setLaunchError(null);
          try {
               await invoke("open_movie_file", { path: file.path });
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
          <section className="flex flex-col gap-6">
               <div className="flex flex-col gap-4">
                    <Link
                         className="flex w-fit items-center gap-2 text-sm text-muted-foreground hover:text-foreground"
                         to="/movies"
                    >
                         <ArrowLeft aria-hidden="true" />
                         {t("pages.movieDetails.backToMovies")}
                    </Link>
                    <h1 className="type-page-title">
                         {t("pages.movieDetails.title")}
                    </h1>
               </div>
               {launchError && (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.movies.launchError")} {launchError}
                    </p>
               )}
               {isLoading.movie ? (
                    <p aria-live="polite" role="status">
                         {t("pages.movies.loading")}
                    </p>
               ) : loadError.movie ? (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.movies.loadError")} {loadError.movie}
                    </p>
               ) : file ? (
                    <Card className="gap-4 rounded-lg border border-border bg-transparent py-6 shadow-none ring-0">
                         <CardHeader className="px-6">
                              <h2 className="text-lg font-semibold">
                                   {file.filename}
                              </h2>
                         </CardHeader>
                         <CardContent className="px-6">
                              <dl className="flex flex-col gap-4">
                                   <div className="flex flex-col gap-1">
                                        <dt className="type-field-label">
                                             {t("pages.movieDetails.path")}
                                        </dt>
                                        <dd className="break-all text-sm" dir="ltr">
                                             {file.path}
                                        </dd>
                                   </div>
                                   <div className="flex flex-col gap-1">
                                        <dt className="type-field-label">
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
                                   <div className="flex flex-col gap-1">
                                        <dt className="type-field-label">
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
                         <CardFooter className="border-0 bg-transparent px-6 pt-0 pb-0">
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
