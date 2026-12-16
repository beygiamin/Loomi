import { createContext } from "react";
import type { Theme } from "@/types/theme";

type ThemeContextValue = {
     theme: Theme;
     /**
      * Changes and persists the theme preference through the provider.
      * @param theme - Theme preference to apply.
      * @returns No value.
      */
     setTheme: (theme: Theme) => void;
};

export const ThemeContext = createContext<ThemeContextValue | undefined>(
     undefined,
);
