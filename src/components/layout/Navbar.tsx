import { useRef, useState } from "react";
import { Dialog } from "@base-ui/react/dialog";
import { Menu, X } from "lucide-react";
import {
     MotionConfig,
     motion,
     type HTMLMotionProps,
} from "motion/react";
import { AppBrand } from "@/components/layout/AppBrand";
import { ThemeSwitcher } from "@/components/ui/theme-switcher/ThemeSwitcher";
import { buttonVariants } from "@/components/ui/button/Button";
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

function NavigationLinks({
     mobile = false,
     onNavigate,
}: {
     mobile?: boolean;
     onNavigate?: () => void;
}) {
     const { t } = useTranslation();

     return (
          <ul
               className={
                    mobile ? styles.mobileList : styles.desktopList
               }
          >
               {navigationItems.map(item => (
                    <li className={styles.listItem} key={item.to}>
                         <NavLink
                              className={({ isActive }) =>
                                   cn(
                                        styles.navLink,
                                        mobile
                                             ? styles.mobileLink
                                             : styles.desktopLink,
                                        isActive
                                             ? styles.activeLink
                                             : styles.inactiveLink,
                                   )
                              }
                              end={item.to === "/"}
                              onClick={onNavigate}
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
     const { t, i18n } = useTranslation();
     const [isNavigationOpen, setIsNavigationOpen] = useState(false);
     const dialogActionsRef = useRef<Dialog.Root.Actions | null>(null);
     const drawerSide = i18n.dir() === "rtl" ? "right" : "left";

     return (
          <div className={styles.navbar} data-side={drawerSide}>
               <nav
                    aria-label={t("navigation.ariaLabel")}
                    className={styles.desktopNavigation}
               >
                    <NavigationLinks />
               </nav>
               <MotionConfig reducedMotion="user">
                    <Dialog.Root
                         actionsRef={dialogActionsRef}
                         onOpenChange={(open, eventDetails) => {
                              if (!open) {
                                   eventDetails.preventUnmountOnClose();
                              }
                              setIsNavigationOpen(open);
                         }}
                         open={isNavigationOpen}
                    >
                         <Dialog.Trigger
                              aria-label={t("navigation.openMenu")}
                              className={cn(
                                   buttonVariants({
                                        variant: "outline",
                                        size: "icon",
                                   }),
                                   styles.menuButton,
                              )}
                         >
                              <Menu aria-hidden="true" />
                         </Dialog.Trigger>
                         <Dialog.Portal>
                              <Dialog.Backdrop className={styles.backdrop} />
                              <Dialog.Popup
                                   className={styles.drawer}
                                   data-side={drawerSide}
                                   data-slot="mobile-navigation-drawer"
                                   render={(props, { open }) => (
                                        <motion.div
                                             {...(props as unknown as HTMLMotionProps<"div">)}
                                             animate={open ? "open" : "closed"}
                                             initial="closed"
                                             onAnimationComplete={() => {
                                                  if (!isNavigationOpen) {
                                                       dialogActionsRef.current?.unmount();
                                                  }
                                             }}
                                             transition={{
                                                  duration: 0.25,
                                                  ease: "easeInOut",
                                             }}
                                             variants={{
                                                  open: { opacity: 1, x: 0 },
                                                  closed: {
                                                       opacity: 0,
                                                       x: drawerSide === "left" ? "-100%" : "100%",
                                                  },
                                             }}
                                        />
                                   )}
                              >
                                   <Dialog.Title className={styles.drawerTitle}>
                                        {t("navigation.ariaLabel")}
                                   </Dialog.Title>
                                   <div className={styles.drawerHeader}>
                                        <AppBrand compact />
                                        <Dialog.Close
                                             aria-label={t("navigation.closeMenu")}
                                             className={buttonVariants({
                                                  variant: "ghost",
                                                  size: "icon",
                                             })}
                                        >
                                             <X aria-hidden="true" />
                                        </Dialog.Close>
                                   </div>
                                   <nav aria-label={t("navigation.ariaLabel")}>
                                        <NavigationLinks
                                             mobile
                                             onNavigate={() =>
                                                  dialogActionsRef.current?.close()
                                             }
                                        />
                                   </nav>
                              </Dialog.Popup>
                         </Dialog.Portal>
                    </Dialog.Root>
               </MotionConfig>
               <ThemeSwitcher />
          </div>
     );
}
