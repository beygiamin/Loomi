import { Outlet, useNavigation } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { Header } from "@/components/layout/Header";
import { LibraryLoadingScreen } from "@/components/layout/LibraryLoadingScreen";
import { useMediaLibrary } from "@/features/media/MediaLibraryProvider";
import styles from "@/styles/layout.module.css";

export function AppShell() {
     const navigation = useNavigation();
     const { t } = useTranslation();
     const { isLoading } = useMediaLibrary();

     return (
          <div className={styles.appShell}>
               <Header />
               <main className={`${styles.container} ${styles.main}`}>
                    {isLoading.movie || isLoading.tv_show ? (
                         <LibraryLoadingScreen />
                    ) : navigation.state === "loading" ? (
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
          </div>
     );
}
