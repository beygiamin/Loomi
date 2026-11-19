import { MovieGrid } from "@/features/movies/components/MovieGrid";
import { useTranslation } from "react-i18next";

export default function Home() {
     const { t } = useTranslation();

     return (
          <>
               <section className="layout-container layout-page">
                    <h1 className="type-page-title">{t("pages.home.title")}</h1>
               </section>
               <MovieGrid />
          </>
     );
}
