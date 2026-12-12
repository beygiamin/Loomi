import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { buttonVariants } from "@/components/ui/button/Button";
import styles from "./NotFound.module.css";
import typographyStyles from "@/styles/typography.module.css";

export default function NotFound() {
     const { t } = useTranslation();

     return (
          <section className={styles.page}>
               <h1 className={typographyStyles.pageTitle}>{t("pages.notFound.title")}</h1>
               <Link
                    className={buttonVariants({
                         className: styles.homeLink,
                         variant: "link",
                    })}
                    to="/"
               >
                    {t("pages.notFound.goBackHome")}
               </Link>
          </section>
     );
}
