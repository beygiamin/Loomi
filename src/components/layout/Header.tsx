import { Navbar } from "@/components/layout/Navbar";
import { useTranslation } from "react-i18next";

export function Header() {
     const { t } = useTranslation();

     return (
          <header className="border-b border-border">
               <div className="layout-container flex flex-col items-stretch gap-3 py-3 sm:grid sm:grid-cols-[1fr_auto_1fr] sm:items-center sm:gap-4 sm:py-4">
                    <div className="text-sm font-medium">{t("app.name")}</div>
                    <Navbar />
                    <div
                         aria-hidden="true"
                         className="hidden min-w-6 sm:block"
                    />
               </div>
          </header>
     );
}
