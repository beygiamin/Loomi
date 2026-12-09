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
          <section className="flex flex-col gap-6">
               <h1 className="type-page-title">{t("pages.tvShows.title")}</h1>
               <div className="flex flex-wrap items-center gap-3">
                    <Input
                         aria-label={t("pages.tvShows.search")}
                         className="max-w-sm"
                         onChange={event => setSearch(event.currentTarget.value)}
                         placeholder={t("pages.tvShows.searchPlaceholder")}
                         type="search"
                         value={search}
                    />
                    <Button
                         disabled={isScanning.tv_show}
                         onClick={() => void scanLibrary("tv_show")}
                         type="button"
                         variant="outline"
                    >
                         <RefreshCw
                              className={
                                   isScanning.tv_show ? "animate-spin" : undefined
                              }
                              data-icon="inline-start"
                         />
                         {isScanning.tv_show
                              ? t("pages.tvShows.scanning")
                              : t("pages.tvShows.rescan")}
                    </Button>
               </div>
               {scanError.tv_show && (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.tvShows.scanError")} {scanError.tv_show}
                    </p>
               )}
               {isLoading.tv_show ? (
                    <p aria-live="polite" role="status">
                         {t("pages.tvShows.loading")}
                    </p>
               ) : loadError.tv_show ? (
                    <p aria-live="assertive" className="type-error" role="alert">
                         {t("pages.tvShows.loadError")} {loadError.tv_show}
                    </p>
               ) : tvShows.length === 0 ? (
                    <Empty className="items-start justify-start gap-0 border-0 p-0 text-start">
                         <EmptyHeader className="items-start gap-0">
                              <EmptyDescription className="text-start text-foreground">
                                   {t("pages.tvShows.empty")}
                              </EmptyDescription>
                         </EmptyHeader>
                    </Empty>
               ) : matchingShows.length === 0 ? (
                    <Empty className="items-start justify-start gap-0 border-0 p-0 text-start">
                         <EmptyHeader className="items-start gap-0">
                              <EmptyDescription className="text-start text-foreground">
                                   {t("pages.tvShows.noSearchResults")}
                              </EmptyDescription>
                         </EmptyHeader>
                    </Empty>
               ) : (
                    <ul
                         aria-label={t("pages.tvShows.list")}
                         className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,18rem),1fr))] gap-4"
                    >
                         {matchingShows.map(show => (
                              <li key={show.id}>
                                   <Card className="gap-0 rounded-lg border border-border bg-transparent py-4 shadow-none ring-0">
                                        <CardHeader className="px-4">
                                             <CardTitle className="text-sm font-medium">
                                                  <Link
                                                       className="hover:text-primary"
                                                       to={`/tv-shows/${show.id}`}
                                                  >
                                                       {show.title}
                                                  </Link>
                                             </CardTitle>
                                        </CardHeader>
                                        {show.overview && (
                                             <CardContent className="mt-2 px-4">
                                                  <p className="text-sm text-muted-foreground">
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
