import { ThemeSwitcher } from "@/components/ui/theme-switcher/ThemeSwitcher";
import { cn } from "@/lib/utils";
import type { NavigationItem } from "@/types/navigation";
import { useTranslation } from "react-i18next";
import { NavLink } from "react-router-dom";
import styles from "./Navbar.module.css";

const navigationItems: readonly NavigationItem[] = [
     { to: "/", label: "navigation.home" },
     { to: "/movies", label: "navigation.movies" },
     { to: "/tv-shows", label: "navigation.tvShows" },
     { to: "/search", label: "navigation.search" },
     { to: "/settings", label: "navigation.settings" },
];

function NavigationLinks() {
     const { t } = useTranslation();

     return (
          <ul className={styles.desktopList}>
               {navigationItems.map(item => (
                    <li className={styles.listItem} key={item.to}>
                         <NavLink
                              className={({ isActive }) =>
                                   cn(
                                        styles.navLink,
                                         styles.desktopLink,
                                        isActive
                                             ? styles.activeLink
                                             : styles.inactiveLink,
                                   )
                              }
                              end={item.to === "/"}
                              to={item.to}
                         >
                              {t(item.label)}
                         </NavLink>
                    </li>
               ))}
          </ul>
     );
}

export function Navbar() {
     const { t } = useTranslation();

     return (
          <div className={styles.navbar}>
               <nav
                    aria-label={t("navigation.ariaLabel")}
                    className={styles.desktopNavigation}
               >
                    <NavigationLinks />
               </nav>
               <ThemeSwitcher />
          </div>
     );
}
