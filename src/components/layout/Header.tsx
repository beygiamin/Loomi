import { Navbar } from "@/components/layout/Navbar";
import { useTranslation } from "react-i18next";
import layoutStyles from "@/styles/layout.module.css";
import styles from "./Header.module.css";

export function Header() {
     const { t } = useTranslation();

     return (
          <header className={styles.header}>
               <div className={`${layoutStyles.container} ${styles.row}`}>
                    <div className={styles.brand}>
                         {t("app.name")}
                    </div>
                    <Navbar />
                    <div
                         aria-hidden="true"
                         className={styles.spacer}
                    />
               </div>
          </header>
     );
}
