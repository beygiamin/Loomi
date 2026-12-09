import { useTranslation } from "react-i18next";
import { MediaFileCard } from "@/features/media/components/MediaFileCard";
import type { MediaFile } from "@/features/media/types";

type MovieGridProps = {
     files: MediaFile[];
     onOpen: (file: MediaFile) => void;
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
                    <MediaFileCard
                         availabilityLabel={t(
                              `pages.movies.availability.${file.availability}`,
                         )}
                         file={file}
                         isDisabled={openingFileId !== null}
                         isOpening={openingFileId === file.id}
                         key={file.id}
                         onOpen={() => onOpen(file)}
                         openLabel={t("pages.movies.open")}
                         openingLabel={t("pages.movies.opening")}
                         to={`/movies/${file.id}`}
                    />
               ))}
          </ul>
     );
}
