import { useParams } from "react-router-dom";
import { useTranslation } from "react-i18next";

export default function MovieDetails() {
     const { id } = useParams<{ id: string }>();
     const { t } = useTranslation();

     return (
          <section className="layout-container layout-page">
               <h1 className="type-page-title">
                    {t("pages.movieDetails.title")}
               </h1>
               <p className="mt-4 text-sm text-muted-foreground">
                    {t("pages.movieDetails.id")} <bdi dir="ltr">{id}</bdi>
               </p>
          </section>
     );
}
