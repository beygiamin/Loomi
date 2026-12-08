import { useState } from "react";
import { useParams } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { invoke } from "@tauri-apps/api/core";
import { ArrowLeft, Play } from "lucide-react";
import { Link } from "react-router-dom";
import { Button } from "@/components/ui/button/Button";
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
                    <div className="flex flex-col gap-4 rounded-lg border border-border p-6">
                         <h2 className="text-lg font-semibold">
                              {file.filename}
                         </h2>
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
                         <Button
                              className="self-start"
                              onClick={() => void openFile()}
                              type="button"
                         >
                              <Play data-icon="inline-start" />
                              {t("pages.movies.open")}
                         </Button>
                    </div>
               ) : (
                    <p>{t("pages.movieDetails.notFound")}</p>
               )}
          </section>
     );
}
