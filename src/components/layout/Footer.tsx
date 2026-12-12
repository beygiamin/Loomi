import { useTranslation } from "react-i18next";
import styles from "./Footer.module.css";

export function Footer() {
     const { t } = useTranslation();

     return (
          <footer
               aria-label={t("common.footer")}
               className={styles.footer}
          />
     );
}
