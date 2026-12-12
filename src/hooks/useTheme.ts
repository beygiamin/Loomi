import { useContext } from "react";
import { ThemeContext } from "@/app/providers/theme-context";

/** Returns the active theme context or throws when no provider is present.
 * @returns The selected theme and its update function.
 * @throws Error if called outside a ThemeProvider.
 */
export function useTheme() {
     const context = useContext(ThemeContext);

     if (!context) {
          throw new Error("useTheme must be used within a ThemeProvider");
     }

     return context;
}
