import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";

export default function NotFound() {
     const { t } = useTranslation();

     return (
          <section className="layout-container layout-page flex flex-col items-start gap-4">
               <h1 className="type-page-title">{t("pages.notFound.title")}</h1>
               <Link
                    className="text-sm text-primary underline-offset-4 hover:underline"
                    to="/"
               >
                    {t("pages.notFound.goBackHome")}
               </Link>
          </section>
     );
}
