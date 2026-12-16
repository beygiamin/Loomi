import { useMemo, useState } from "react";
import { RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router-dom";
import { Button } from "@/components/ui/button/Button";
import {
     Card,
     CardContent,
     CardHeader,
     CardTitle,
} from "@/components/ui/card";
import {
     Empty,
     EmptyDescription,
     EmptyHeader,
} from "@/components/ui/empty";
import { Input } from "@/components/ui/Input";
import { useMediaLibrary } from "@/features/media/MediaLibraryProvider";
import styles from "./TvShows.module.css";
import typographyStyles from "@/styles/typography.module.css";

export default function TvShows() {
     const { t } = useTranslation();
     const {
          tvShows,
          isLoading,
          isScanning,
          loadError,
          scanError,
          scanLibrary,
     } = useMediaLibrary();
     const [search, setSearch] = useState("");
     const matchingShows = useMemo(() => {
          const query = search.trim().toLowerCase();
          return tvShows.filter(show => show.title.toLowerCase().includes(query));
     }, [tvShows, search]);

     return (
          <section className={styles.page}>
               <h1 className={typographyStyles.pageTitle}>{t("pages.tvShows.title")}</h1>
               <div className={styles.controls}>
                    <Input
                         aria-label={t("pages.tvShows.search")}
                         className={styles.searchInput}
                         onChange={event => setSearch(event.currentTarget.value)}
                         placeholder={t("pages.tvShows.searchPlaceholder")}
                         type="search"
                         value={search}
                    />
                    <Button
                         className={styles.scanButton}
                         disabled={isScanning.tv_show}
                         onClick={() => void scanLibrary("tv_show")}
                         type="button"
                         variant="outline"
                    >
                         <RefreshCw
                              className={
                                   isScanning.tv_show ? styles.spinningIcon : undefined
                              }
                              data-icon="inline-start"
                         />
                         {isScanning.tv_show
                              ? t("pages.tvShows.scanning")
                              : t("pages.tvShows.rescan")}
                    </Button>
               </div>
               {scanError.tv_show && (
                    <p aria-live="assertive" className={typographyStyles.error} role="alert">
                         {t("pages.tvShows.scanError")} {scanError.tv_show}
                    </p>
               )}
               {isLoading.tv_show ? (
                    <p aria-live="polite" role="status">
                         {t("pages.tvShows.loading")}
                    </p>
               ) : loadError.tv_show ? (
                    <p aria-live="assertive" className={typographyStyles.error} role="alert">
                         {t("pages.tvShows.loadError")} {loadError.tv_show}
                    </p>
               ) : tvShows.length === 0 ? (
                    <Empty className={styles.emptyState}>
                         <EmptyHeader className={styles.emptyHeader}>
                              <EmptyDescription className={styles.emptyDescription}>
                                   {t("pages.tvShows.empty")}
                              </EmptyDescription>
                         </EmptyHeader>
                    </Empty>
               ) : matchingShows.length === 0 ? (
                    <Empty className={styles.emptyState}>
                         <EmptyHeader className={styles.emptyHeader}>
                              <EmptyDescription className={styles.emptyDescription}>
                                   {t("pages.tvShows.noSearchResults")}
                              </EmptyDescription>
                         </EmptyHeader>
                    </Empty>
               ) : (
                    <ul
                         aria-label={t("pages.tvShows.list")}
                         className={styles.grid}
                    >
                         {matchingShows.map(show => (
                              <li key={show.id}>
                                   <Card className={styles.showCard}>
                                        <CardHeader className={styles.cardHeader}>
                                             <CardTitle className={styles.cardTitle}>
                                                  <Link
                                                       className={styles.showLink}
                                                       to={`/tv-shows/${show.id}`}
                                                  >
                                                       {show.title}
                                                  </Link>
                                             </CardTitle>
                                        </CardHeader>
                                        {show.overview && (
                                             <CardContent className={styles.cardContent}>
                                                  <p className={styles.overview}>
                                                       {show.overview}
                                                  </p>
                                             </CardContent>
                                        )}
                                   </Card>
                              </li>
                         ))}
                    </ul>
               )}
          </section>
     );
}
