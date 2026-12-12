import {
     createHashRouter,
     RouterProvider,
     useRouteError,
} from "react-router-dom";
import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button/Button";
import { AppShell } from "@/components/layout/AppShell";
import styles from "@/styles/layout.module.css";

function RouteLoadingFallback() {
     const { t } = useTranslation();

     return (
          <div
               aria-live="polite"
               className={styles.loading}
               role="status"
          >
               {t("common.loadingPage")}
          </div>
     );
}

function RouteErrorFallback() {
     const error = useRouteError();
     const { t } = useTranslation();

     useEffect(() => {
          console.error("Application route error:", error);
     }, [error]);

     return (
          <div
               aria-live="assertive"
               className={styles.errorScreen}
               role="alert"
          >
               <h1 className={styles.errorTitle}>
                    {t("common.somethingWentWrong")}
               </h1>
               <Button
                    className={styles.errorAction}
                    onClick={() => window.location.reload()}
                    type="button"
                    variant="outline"
               >
                    {t("common.tryAgain")}
               </Button>
          </div>
     );
}

const router = createHashRouter([
     {
          path: "/",
          element: <AppShell />,
          HydrateFallback: RouteLoadingFallback,
          children: [
               {
                    index: true,
                    errorElement: <RouteErrorFallback />,
                    lazy: async () => {
                         const { default: Component } =
                              await import("@/features/home/pages/Home");
                         return { Component };
                    },
               },
               {
                    path: "movies",
                    errorElement: <RouteErrorFallback />,
                    lazy: async () => {
                         const { default: Component } =
                              await import("@/features/movies/pages/Movies");
                         return { Component };
                    },
               },
               {
                    path: "movies/:id",
                    errorElement: <RouteErrorFallback />,
                    lazy: async () => {
                         const { default: Component } =
                              await import("@/features/movies/pages/MovieDetails");
                         return { Component };
                    },
               },
               {
                    path: "tv-shows",
                    errorElement: <RouteErrorFallback />,
                    lazy: async () => {
                         const { default: Component } =
                              await import("@/features/tv-shows/pages/TvShows");
                         return { Component };
                    },
               },
               {
                    path: "tv-shows/:id",
                    errorElement: <RouteErrorFallback />,
                    lazy: async () => {
                         const { default: Component } =
                              await import(
                                   "@/features/tv-shows/pages/TvShowDetails"
                              );
                         return { Component };
                    },
               },
               {
                    path: "search",
                    errorElement: <RouteErrorFallback />,
                    lazy: async () => {
                         const { default: Component } =
                              await import("@/features/search/pages/Search");
                         return { Component };
                    },
               },
               {
                    path: "settings",
                    errorElement: <RouteErrorFallback />,
                    lazy: async () => {
                         const { default: Component } =
                              await import("@/features/settings/pages/Settings");
                         return { Component };
                    },
               },
               {
                    path: "*",
                    errorElement: <RouteErrorFallback />,
                    lazy: async () => {
                         const { default: Component } =
                              await import("@/features/not-found/pages/NotFound");
                         return { Component };
                    },
               },
          ],
     },
]);

export function AppRouter() {
     return <RouterProvider router={router} />;
}
