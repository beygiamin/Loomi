import { Play } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router-dom";
import { Button } from "@/components/ui/button/Button";
import type { MovieFile } from "@/features/movies/types";

type MovieGridProps = {
     files: MovieFile[];
     onOpen: (file: MovieFile) => void;
     openingFileId: number | null;
};

export function MovieGrid({
     files,
     onOpen,
     openingFileId,
}: MovieGridProps) {
     const { t } = useTranslation();

     return (
          <ul
               aria-label={t("pages.movies.fileList")}
               className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,18rem),1fr))] gap-4"
          >
               {files.map(file => (
                    <li
                         className="flex min-w-0 flex-col gap-4 rounded-lg border border-border p-4"
                         key={file.id}
                    >
                         <div className="flex min-w-0 flex-col gap-2">
                              <Link
                                   className="truncate font-medium hover:text-primary"
                                   to={`/movies/${file.id}`}
                              >
                                   {file.filename}
                              </Link>
                              <span
                                   className="break-all text-sm text-muted-foreground"
                                   dir="ltr"
                              >
                                   {file.path}
                              </span>
                              <span className="text-sm text-muted-foreground">
                                   {t(
                                        `pages.movies.availability.${file.availability}`,
                                   )}
                              </span>
                         </div>
                         <Button
                              className="self-start"
                              disabled={openingFileId !== null}
                              onClick={() => onOpen(file)}
                              type="button"
                         >
                              <Play data-icon="inline-start" />
                              {openingFileId === file.id
                                   ? t("pages.movies.opening")
                                   : t("pages.movies.open")}
                         </Button>
                    </li>
               ))}
          </ul>
     );
}
