import { Play } from "lucide-react";
import { Link } from "react-router-dom";
import { Button } from "@/components/ui/button/Button";
import {
     Card,
     CardDescription,
     CardFooter,
     CardHeader,
     CardTitle,
} from "@/components/ui/card";
import type { MediaFile } from "../types";
import styles from "./MediaFileCard.module.css";

type MediaFileCardProps = {
     file: MediaFile;
     title?: string;
     to?: string;
     availabilityLabel: string;
     openLabel: string;
     openingLabel: string;
     isOpening: boolean;
     isDisabled: boolean;
     onOpen: () => void;
};

export function MediaFileCard({
     file,
     title = file.filename,
     to,
     availabilityLabel,
     openLabel,
     openingLabel,
     isOpening,
     isDisabled,
     onOpen,
}: MediaFileCardProps) {
     const titleContent = to ? (
          <Link className={styles.titleLink} to={to}>
               {title}
          </Link>
     ) : (
          <span className={styles.titleText}>{title}</span>
     );

     return (
          <li className={styles.listItem}>
               <Card className={styles.card}>
                    <CardHeader className={styles.cardHeader}>
                         <CardTitle className={styles.cardTitle}>
                              {titleContent}
                         </CardTitle>
                         <CardDescription className={styles.path} dir="ltr">
                              {file.path}
                         </CardDescription>
                         <span className={styles.availability}>
                              {availabilityLabel}
                         </span>
                    </CardHeader>
                    <CardFooter className={styles.cardFooter}>
                         <Button
                              className={styles.openButton}
                              disabled={isDisabled}
                              onClick={onOpen}
                              type="button"
                         >
                              <Play data-icon="inline-start" />
                              {isOpening ? openingLabel : openLabel}
                         </Button>
                    </CardFooter>
               </Card>
          </li>
     );
}
