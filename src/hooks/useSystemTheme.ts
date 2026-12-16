import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState } from "react";

export type SystemTheme = "light" | "dark";

/** Reads the current system color-scheme preference from the browser.
 * @returns The system preference as light or dark.
 */
function getMediaTheme(): SystemTheme {
     return window.matchMedia("(prefers-color-scheme: dark)").matches
          ? "dark"
          : "light";
}

/** Tracks the operating system theme and updates when its preference changes.
 * @returns The current system theme.
 */
export function useSystemTheme(): SystemTheme {
     const [systemTheme, setSystemTheme] = useState<SystemTheme>(getMediaTheme);

     useEffect(() => {
          const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
          let unlisten: (() => void) | undefined;
          let disposed = false;

          /** Subscribes to browser color-scheme changes.
           * @returns A cleanup function that removes the media-query listener.
           */
          const listenToMediaQuery = () => {
               /** Updates hook state from a media-query change event.
                * @param event - Browser event containing the current match state.
                * @returns No value.
                */
               const handleChange = (event: MediaQueryListEvent) => {
                    setSystemTheme(event.matches ? "dark" : "light");
               };

               mediaQuery.addEventListener("change", handleChange);
               return () =>
                    mediaQuery.removeEventListener("change", handleChange);
          };

          let unlistenMediaQuery: (() => void) | undefined;

          if (isTauri()) {
               /** Subscribes to Tauri window theme changes and reads its initial theme.
                * @returns A promise that settles after the listener is installed.
                */
               const listenToTauriTheme = async () => {
                    const appWindow = getCurrentWindow();
                    const initialTheme = await appWindow.theme();

                    if (disposed) return;

                    setSystemTheme(initialTheme ?? getMediaTheme());
                    unlisten = await appWindow.onThemeChanged(({ payload }) => {
                         setSystemTheme(payload ?? getMediaTheme());
                    });

                    if (disposed) unlisten();
               };

               void listenToTauriTheme().catch(() => {
                    if (!disposed) {
                         setSystemTheme(getMediaTheme());
                         unlistenMediaQuery = listenToMediaQuery();
                    }
               });
          } else {
               unlistenMediaQuery = listenToMediaQuery();
          }

          return () => {
               disposed = true;
               unlisten?.();
               unlistenMediaQuery?.();
          };
     }, []);

     return systemTheme;
}
