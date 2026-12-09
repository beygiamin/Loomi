import { ThemeSwitcher } from "@/components/ui/theme-switcher/ThemeSwitcher";
import type { NavigationItem } from "@/types/navigation";
import { useTranslation } from "react-i18next";
import { NavLink } from "react-router-dom";

const navigationItems: readonly NavigationItem[] = [
     { to: "/", label: "navigation.home" },
     { to: "/movies", label: "navigation.movies" },
     { to: "/tv-shows", label: "navigation.tvShows" },
     { to: "/search", label: "navigation.search" },
     { to: "/settings", label: "navigation.settings" },
];

export function Navbar() {
     const { t } = useTranslation();

     return (
          <nav
               aria-label={t("navigation.ariaLabel")}
               className="flex min-w-0 items-center gap-1 text-xs sm:justify-center sm:gap-4 sm:text-sm"
          >
               <ul className="grid min-w-0 flex-1 grid-cols-5 gap-1 sm:flex sm:flex-wrap sm:justify-center sm:gap-2">
                    {navigationItems.map(item => (
                         <li className="min-w-0" key={item.to}>
                              <NavLink
                                   className={({ isActive }) =>
                                        `block min-w-0 break-words rounded-md px-1 py-1.5 text-center leading-tight transition-colors hover:bg-muted hover:text-foreground sm:px-3 ${
                                             isActive
                                                  ? "bg-accent text-accent-foreground"
                                                  : "text-muted-foreground"
                                        }`
                                   }
                                   end={item.to === "/"}
                                   to={item.to}
                              >
                                   {t(item.label)}
                              </NavLink>
                         </li>
                    ))}
               </ul>
               <ThemeSwitcher />
          </nav>
     );
}
