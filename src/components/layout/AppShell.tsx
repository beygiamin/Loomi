import { Outlet } from "react-router-dom";
import { Header } from "@/components/layout/Header";
import styles from "@/styles/layout.module.css";

export function AppShell() {
     return (
          <div className={styles.appShell}>
               <Header />
               <main className={`${styles.container} ${styles.main}`}>
                    <Outlet />
               </main>
          </div>
     );
}
