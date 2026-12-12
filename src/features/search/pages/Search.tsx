import { useTranslation } from "react-i18next";
import styles from "./Search.module.css";
import typographyStyles from "@/styles/typography.module.css";

export default function Search() {
     const { t } = useTranslation();

     return (
          <section className={styles.page}>
               <h1 className={typographyStyles.pageTitle}>{t("pages.search.title")}</h1>
          </section>
     );
}
