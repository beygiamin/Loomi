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
               {!compact && (
                    <MotionConfig reducedMotion="user">
                         <motion.span
                              animate={{
                                   opacity: [1, 1, 0],
                                   maxWidth: ["10em", "10em", 0],
                                   x: [0, 0, "-100%"],
                              }}
                              aria-hidden="true"
                              className={styles.wordmark}
                              initial={{ opacity: 1, maxWidth: "10em", x: 0 }}
                              transition={{
                                   duration: 4.8,
                                   ease: "easeInOut",
                                   times: [0, 0.82, 1],
                              }}
                         >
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
                                             stiffness: 260,
                                             damping: 28,
                                             delay: index * 0.1,
                                             opacity: { duration: 0.45 },
                                             filter: { duration: 0.45 },
                                        }}
                                   >
                                        {letter}
                                   </motion.span>
                              ))}
                         </motion.span>
                    </MotionConfig>
               )}
          </span>
     );
}