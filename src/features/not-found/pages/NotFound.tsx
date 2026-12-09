import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { buttonVariants } from "@/components/ui/button/Button";

export default function NotFound() {
     const { t } = useTranslation();

     return (
          <section className="flex flex-col items-start gap-4">
               <h1 className="type-page-title">{t("pages.notFound.title")}</h1>
               <Link
                    className={buttonVariants({
                         className: "h-auto px-0",
                         variant: "link",
                    })}
                    to="/"
               >
                    {t("pages.notFound.goBackHome")}
               </Link>
          </section>
     );
}
