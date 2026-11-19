import { useTranslation } from "react-i18next";

export default function Search() {
     const { t } = useTranslation();

     return (
          <section className="layout-container layout-page">
               <h1 className="type-page-title">{t("pages.search.title")}</h1>
          </section>
     );
}
