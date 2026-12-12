import { motion, MotionConfig } from "motion/react";
import { useTranslation } from "react-i18next";
import { LoaderCircle } from "lucide-react";
import { AppBrand } from "@/components/layout/AppBrand";
import styles from "./LibraryLoadingScreen.module.css";

export function LibraryLoadingScreen() {
     const { t } = useTranslation();

     return (
          <section className={styles.screen}>
               <AppBrand />
               <div aria-live="polite" className={styles.status} role="status">
                    <MotionConfig reducedMotion="user">
                         <motion.span
                              aria-hidden="true"
                              animate={{ rotate: 360 }}
                              className={styles.spinner}
                              transition={{
                                   duration: 1.2,
                                   ease: "linear",
                                   repeat: Infinity,
                              }}
                         >
                              <LoaderCircle />
                         </motion.span>
                    </MotionConfig>
                    <span>{t("pages.home.loading")}</span>
               </div>
          </section>
     );
}