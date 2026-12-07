import type { ReactNode } from "react";

import { LibraryProvider } from "@/features/movies/LibraryProvider";
import { ThemeProvider } from "./ThemeProvider";

type AppProvidersProps = {
     children: ReactNode;
};

export function AppProviders({ children }: AppProvidersProps) {
     return (
          <ThemeProvider>
               <LibraryProvider>{children}</LibraryProvider>
          </ThemeProvider>
     );
}
