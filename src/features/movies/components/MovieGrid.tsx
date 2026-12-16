import { useTranslation } from "react-i18next";
import { MediaFileCard } from "@/features/media/components/MediaFileCard";
import type { MediaFile } from "@/features/media/types";
import styles from "./MovieGrid.module.css";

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
               className={styles.grid}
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
