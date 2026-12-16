import { Navbar } from "@/components/layout/Navbar";
import { AppBrand } from "@/components/layout/AppBrand";
import layoutStyles from "@/styles/layout.module.css";
import styles from "./Header.module.css";

export function Header() {
     return (
          <header className={styles.header}>
               <div className={`${layoutStyles.container} ${styles.row}`}>
                    <div className={styles.brand}>
                         <AppBrand />
                    </div>
                    <Navbar />
                    <div
                         aria-hidden="true"
                         className={styles.spacer}
                    />
               </div>
          </header>
     );
}
