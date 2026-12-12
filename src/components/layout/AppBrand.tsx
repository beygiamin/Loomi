import { MotionConfig, motion } from "motion/react";
import { useTranslation } from "react-i18next";
import styles from "./AppBrand.module.css";

type AppBrandProps = {
     compact?: boolean;
};

export function AppBrand({ compact = false }: AppBrandProps) {
     const { t } = useTranslation();
     const name = t("app.name");

     return (
          <span
               aria-label={name}
               className={`${styles.brand} ${compact ? styles.compact : ""}`}
               role="img"
          >
               <span aria-hidden="true" className={styles.icon}>
                    <img alt="" src="/loomi.svg" />
               </span>
               <MotionConfig reducedMotion="user">
                    <span aria-hidden="true" className={styles.wordmark}>
                         {Array.from(name).map((letter, index) => (
                              <motion.span
                                   animate={{
                                        opacity: 1,
                                        filter: "blur(0px)",
                                        y: 0,
                                   }}
                                   className={styles.letter}
                                   initial={{
                                        opacity: 0,
                                        filter: "blur(6px)",
                                        y: "0.12em",
                                   }}
                                   key={`${letter}-${index}`}
                                   transition={{
                                        type: "spring",
                                        stiffness: 300,
                                        damping: 30,
                                        delay: index * 0.04,
                                        opacity: { duration: 0.3 },
                                        filter: { duration: 0.3 },
                                   }}
                              >
                                   {letter}
                              </motion.span>
                         ))}
                    </span>
               </MotionConfig>
          </span>
     );
}