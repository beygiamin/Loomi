import { Outlet, useNavigation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { Footer } from "@/components/layout/Footer";
import { Header } from "@/components/layout/Header";
import styles from "@/styles/layout.module.css";

export function AppShell() {
     const navigation = useNavigation();
     const { t } = useTranslation();

     return (
          <div className={styles.appShell}>
               <Header />
               <main className={`${styles.container} ${styles.main}`}>
                    {navigation.state === "loading" ? (
                         <div
                              aria-live="polite"
                              className={styles.loading}
                              role="status"
                         >
                              {t("common.loadingPage")}
                         </div>
                    ) : (
                         <Outlet />
                    )}
               </main>
               <Footer />
          </div>
     );
}
