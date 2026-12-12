import { useEffect, useState } from "react";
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
import { getEpisodeTitle } from "@/features/tv-shows/utils/getEpisodeTitle";
import styles from "./TvShowDetails.module.css";
import typographyStyles from "@/styles/typography.module.css";

export default function TvShowDetails() {
     const { id } = useParams<{ id: string }>();
     const { t, i18n } = useTranslation();
     const { refreshMedia, getTvShow, openTvEpisodeFile } = useMediaLibrary();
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

          void getTvShow(showId)
               .then(result => {
                    if (isMounted) {
                         setShow(result);
                         setSelectedSeason(
                              result?.getSeasons()[0]?.seasonNumber ?? null,
                         );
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
     }, [getTvShow, showId]);

     /** Opens an episode file and refreshes availability after a failed launch.
      * @param path - Path of the episode file to open.
      * @param fileId - Library identifier used to show the pending state.
      * @returns A promise that settles after the open attempt and refresh.
      */
     async function openFile(path: string, fileId: number) {
          setLaunchError(null);
          setOpeningFileId(fileId);

          try {
               await openTvEpisodeFile(path);
          } catch (error) {
               console.error(`Unable to launch TV episode file '${path}':`, error);
               setLaunchError(String(error));
               await refreshMedia("tv_show");
          } finally {
               setOpeningFileId(null);
          }
     }

     const season =
          selectedSeason === null
               ? undefined
               : show?.findSeason(selectedSeason);
     const seasons =
          show?.getSeasons().map(item => ({
               value: item.seasonNumber,
               label: t("pages.tvShowDetails.seasonOption", {
                    number: item.seasonNumber,
               }),
          })) ?? [];

     return (
          <section className={styles.page}>
               <div className={styles.header}>
                    <Link
                         className={styles.backLink}
                         to="/tv-shows"
                    >
                         <ArrowLeft aria-hidden="true" />
                         {t("pages.tvShowDetails.backToShows")}
                    </Link>
                    <h1 className={typographyStyles.pageTitle}>
                         {show?.title ?? t("pages.tvShowDetails.title")}
                    </h1>
               </div>
               {launchError && (
                    <p aria-live="assertive" className={typographyStyles.error} role="alert">
                         {t("pages.tvShowDetails.launchError")} {launchError}
                    </p>
               )}
               {isLoading ? (
                    <p aria-live="polite" role="status">
                         {t("pages.tvShowDetails.loading")}
                    </p>
               ) : loadError ? (
                    <p aria-live="assertive" className={typographyStyles.error} role="alert">
                         {t("pages.tvShowDetails.loadError")} {loadError}
                    </p>
               ) : show ? (
                    <div className={styles.showDetails}>
                         {show.overview && (
                              <p className={styles.overview}>
                                   {show.overview}
                              </p>
                         )}
                         {show.getSeasons().length === 0 ? (
                              <p>{t("pages.tvShowDetails.noEpisodes")}</p>
                         ) : (
                              <>
                                   <div className={styles.seasonSelect}>
                                        <label
                                             className={typographyStyles.fieldLabel}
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
                                                  className={styles.selectTrigger}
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
                                        className={styles.episodeList}
                                   >
                                        {season?.getEpisodes().map(episode => (
                                             <li key={episode.id}>
                                                  <Card className={styles.episodeCard}>
                                                       <CardHeader className={styles.episodeHeader}>
                                                            <h2 className={styles.episodeTitle}>
                                                                 {getEpisodeTitle(
                                                                      episode,
                                                                      i18n.resolvedLanguage ??
                                                                           i18n.language,
                                                                 )}
                                                            </h2>
                                                            {episode.overview && (
                                                                 <p className={styles.episodeOverview}>
                                                                      {episode.overview}
                                                                 </p>
                                                            )}
                                                       </CardHeader>
                                                       <CardContent className={styles.episodeContent}>
                                                            {episode.getFiles().length ===
                                                            0 ? (
                                                                 <p className={styles.noFiles}>
                                                                      {t(
                                                                           "pages.tvShowDetails.noFiles",
                                                                      )}
                                                                 </p>
                                                            ) : (
                                                                 <ul className={styles.fileList}>
                                                                      {episode.getFiles().map(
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
