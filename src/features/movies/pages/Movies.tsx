import { useTranslation } from "react-i18next";

export default function Movies() {
     const { t } = useTranslation();

     return (
          <section>
               <h1 className="type-page-title">{t("pages.movies.title")}</h1>
          </section>
     );
}
