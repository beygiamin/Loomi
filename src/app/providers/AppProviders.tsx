import type { ReactNode } from "react";

import { MediaLibraryProvider } from "@/features/media/MediaLibraryProvider";
import { ThemeProvider } from "./ThemeProvider";

type AppProvidersProps = {
     children: ReactNode;
};

export function AppProviders({ children }: AppProvidersProps) {
     return (
          <ThemeProvider>
               <MediaLibraryProvider>{children}</MediaLibraryProvider>
          </ThemeProvider>
     );
}
