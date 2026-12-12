import type { Theme } from "@/types/theme";

/** Resolves the system preference to a concrete light or dark theme.
 * @param theme - Explicit theme selection or the system preference option.
 * @param systemTheme - Current operating-system theme preference.
 * @returns The concrete theme to apply.
 */
export function resolveTheme(
     theme: Theme,
     systemTheme: Exclude<Theme, "system">,
): Exclude<Theme, "system"> {
     return theme === "system" ? systemTheme : theme;
}
