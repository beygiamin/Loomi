import { Monitor, Moon, Sun } from "lucide-react";
import { Button } from "@/components/ui/button/Button";
import { useTheme } from "@/hooks/useTheme";
import { useTranslation } from "react-i18next";
import {
     DropdownMenu,
     DropdownMenuContent,
     DropdownMenuItem,
     DropdownMenuTrigger,
} from "../DropDown";
import styles from "./ThemeSwitcher.module.css";

export function ThemeSwitcher() {
     const { setTheme } = useTheme();
     const { t } = useTranslation();

     return (
          <DropdownMenu>
               <DropdownMenuTrigger
                    render={props => (
                         <Button variant="outline" size="icon" {...props}>
                              <Sun className={styles.sun} data-theme-icon="sun" />
                              <Moon className={styles.moon} data-theme-icon="moon" />
                              <span className={styles.screenReaderOnly}>
                                   {t("common.toggleTheme")}
                              </span>
                         </Button>
                    )}
               />
               <DropdownMenuContent align="end">
                    <DropdownMenuItem onClick={() => setTheme("light")}>
                         <Sun aria-hidden="true" />
                         {t("common.light")}
                    </DropdownMenuItem>
                    <DropdownMenuItem onClick={() => setTheme("dark")}>
                         <Moon aria-hidden="true" />
                         {t("common.dark")}
                    </DropdownMenuItem>
                    <DropdownMenuItem onClick={() => setTheme("system")}>
                         <Monitor aria-hidden="true" />
                         {t("common.system")}
                    </DropdownMenuItem>
               </DropdownMenuContent>
          </DropdownMenu>
     );
}
