import { useTranslation } from "react-i18next";
import styles from "./AppBrand.module.css";

type AppBrandProps = {
     compact?: boolean;
};

export function AppBrand({ compact = false }: AppBrandProps) {
     const { t } = useTranslation();
     const name = t("app.name");

     return (
          <span
               aria-label={name}
               className={`${styles.brand} ${compact ? styles.compact : ""}`}
               role="img"
          >
               <span aria-hidden="true" className={styles.icon}>
                    <img alt="" src="/loomi.svg" />
               </span>
               {!compact && (
                    <span aria-hidden="true" className={styles.wordmark}>
                         {name}
                    </span>
               )}
          </span>
     );
}