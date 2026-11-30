import { Navbar } from "@/components/layout/Navbar";
import { useTranslation } from "react-i18next";

export function Header() {
     const { t } = useTranslation();

     return (
          <header className="border-b border-border">
               <div className="layout-container grid grid-cols-[1fr_auto_1fr] items-center gap-4 py-4">
                    <div className="text-sm font-medium">{t("app.name")}</div>
                    <Navbar />
                    <div aria-hidden="true" className="min-w-6" />
               </div>
          </header>
     );
}
