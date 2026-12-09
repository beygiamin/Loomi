import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ArrowLeft } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Link, useParams } from "react-router-dom";
import {
     Card,
     CardContent,
     CardHeader,
} from "@/components/ui/card";
import {
     Select,
     SelectContent,
     SelectGroup,
     SelectItem,
     SelectTrigger,
     SelectValue,
} from "@/components/ui/Select";
import { MediaFileCard } from "@/features/media/components/MediaFileCard";
import { useMediaLibrary } from "@/features/media/MediaLibraryProvider";
import type { TvShowDetails as TvShowDetailsModel } from "@/features/media/types";

export default function TvShowDetails() {
     const { id } = useParams<{ id: string }>();
     const { t } = useTranslation();
     const { refreshMedia } = useMediaLibrary();
     const [show, setShow] = useState<TvShowDetailsModel | null>(null);
     const [isLoading, setIsLoading] = useState(true);
     const [loadError, setLoadError] = useState<string | null>(null);
     const [launchError, setLaunchError] = useState<string | null>(null);
     const [openingFileId, setOpeningFileId] = useState<number | null>(null);
     const [selectedSeason, setSelectedSeason] = useState<number | null>(null);
     const showId = Number(id);

     useEffect(() => {
          let isMounted = true;
          setIsLoading(true);
          setLoadError(null);

          if (!Number.isSafeInteger(showId) || showId <= 0) {
               setShow(null);
               setIsLoading(false);
               return () => {
                    isMounted = false;
               };
          }

          void invoke<TvShowDetailsModel | null>("get_tv_show", { id: showId })
               .then(result => {
                    if (isMounted) {
                         setShow(result);
                         setSelectedSeason(result?.seasons[0]?.seasonNumber ?? null);
                    }
               })
               .catch(error => {
                    console.error("Unable to load TV show details:", error);
                    if (isMounted) {
                         setLoadError(String(error));
                    }
               })
               .finally(() => {
                    if (isMounted) {
                         setIsLoading(false);
                    }
               });

          return () => {
               isMounted = false;
          };
     }, [showId]);

     async function openFile(path: string, fileId: number) {
          setLaunchError(null);
          setOpeningFileId(fileId);

          try {
               await invoke("open_tv_episode_file", { path });
          } catch (error) {
               console.error(`Unable to launch TV episode file '${path}':`, error);
               setLaunchError(String(error));
               await refreshMedia("tv_show");
          } finally {
               setOpeningFileId(null);
          }
     }

     const season = show?.seasons.find(
          item => item.seasonNumber === selectedSeason,
     );
     const seasons =
          show?.seasons.map(item => ({
               value: item.seasonNumber,
               label: t("pages.tvShowDetails.seasonOption", {
                    number: item.seasonNumber,
               }),
          })) ?? [];

     return (
          <section className="flex flex-col gap-6">
               <div className="flex flex-col gap-4">
                    <Link
                         className="flex w-fit items-center gap-2 text-sm text-muted-foreground hover:text-foreground"
                         to="/tv-shows"
                    >
                         <ArrowLeft aria-hidden="true" />
                         {t("pages.tvShowDetails.backToShows")}
                    </Link>
                    <h1 className="type-page-title">
                         {show?.title ?? t("pages.tvShowDetails.title")}
                    </h1>
               </div>
               {launchError && (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.tvShowDetails.launchError")} {launchError}
                    </p>
               )}
               {isLoading ? (
                    <p aria-live="polite" role="status">
                         {t("pages.tvShowDetails.loading")}
                    </p>
               ) : loadError ? (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.tvShowDetails.loadError")} {loadError}
                    </p>
               ) : show ? (
                    <div className="flex flex-col gap-6">
                         {show.overview && (
                              <p className="text-muted-foreground">
                                   {show.overview}
                              </p>
                         )}
                         {show.seasons.length === 0 ? (
                              <p>{t("pages.tvShowDetails.noEpisodes")}</p>
                         ) : (
                              <>
                                   <div className="flex flex-col gap-2">
                                        <label
                                             className="type-field-label"
                                             htmlFor="season"
                                        >
                                             {t("pages.tvShowDetails.season")}
                                        </label>
                                        <Select
                                             items={seasons}
                                             onValueChange={value =>
                                                  setSelectedSeason(
                                                       value === null
                                                            ? null
                                                            : Number(value),
                                                  )
                                             }
                                             value={selectedSeason}
                                        >
                                             <SelectTrigger
                                                  className="w-fit"
                                                  id="season"
                                             >
                                                  <SelectValue />
                                             </SelectTrigger>
                                             <SelectContent align="start">
                                                  <SelectGroup>
                                                       {seasons.map(item => (
                                                            <SelectItem
                                                                 key={item.value}
                                                                 value={item.value}
                                                            >
                                                                 {item.label}
                                                            </SelectItem>
                                                       ))}
                                                  </SelectGroup>
                                             </SelectContent>
                                        </Select>
                                   </div>
                                   <ul
                                        aria-label={t(
                                             "pages.tvShowDetails.episodes",
                                        )}
                                        className="flex flex-col gap-4"
                                   >
                                        {season?.episodes.map(episode => (
                                             <li key={episode.id}>
                                                  <Card className="gap-4 rounded-lg border border-border bg-transparent py-4 shadow-none ring-0">
                                                       <CardHeader className="px-4">
                                                            <h2 className="font-semibold">
                                                                 {t(
                                                                      "pages.tvShowDetails.episodeHeading",
                                                                      {
                                                                           number:
                                                                                episode.episodeNumber,
                                                                           title: episode.title,
                                                                      },
                                                                 )}
                                                            </h2>
                                                            {episode.overview && (
                                                                 <p className="text-sm text-muted-foreground">
                                                                      {episode.overview}
                                                                 </p>
                                                            )}
                                                       </CardHeader>
                                                       <CardContent className="px-4">
                                                            {episode.files.length ===
                                                            0 ? (
                                                                 <p className="text-sm text-muted-foreground">
                                                                      {t(
                                                                           "pages.tvShowDetails.noFiles",
                                                                      )}
                                                                 </p>
                                                            ) : (
                                                                 <ul className="flex flex-col gap-3">
                                                                      {episode.files.map(
                                                                           file => (
                                                                                <MediaFileCard
                                                                                     availabilityLabel={t(
                                                                                          `pages.tvShows.availability.${file.availability}`,
                                                                                     )}
                                                                                     file={file}
                                                                                     isDisabled={
                                                                                          openingFileId !==
                                                                                          null
                                                                                     }
                                                                                     isOpening={
                                                                                          openingFileId ===
                                                                                          file.id
                                                                                     }
                                                                                     key={file.id}
                                                                                     onOpen={() =>
                                                                                          void openFile(
                                                                                               file.path,
                                                                                               file.id,
                                                                                          )
                                                                                     }
                                                                                     openLabel={t(
                                                                                          "pages.tvShows.open",
                                                                                     )}
                                                                                     openingLabel={t(
                                                                                          "pages.tvShows.opening",
                                                                                     )}
                                                                                />
                                                                           ),
                                                                      )}
                                                                 </ul>
                                                            )}
                                                       </CardContent>
                                                  </Card>
                                             </li>
                                        ))}
                                   </ul>
                              </>
                         )}
                    </div>
               ) : (
                    <p>{t("pages.tvShowDetails.notFound")}</p>
               )}
          </section>
     );
}
