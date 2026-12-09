import { cleanup, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ThemeContext } from "@/app/providers/theme-context";
import { Navbar } from "@/components/layout/Navbar";
import { MediaLibraryProvider } from "@/features/media/MediaLibraryProvider";
import Home from "@/features/home/pages/Home";
import MovieDetails from "@/features/movies/pages/MovieDetails";
import Movies from "@/features/movies/pages/Movies";
import NotFound from "@/features/not-found/pages/NotFound";
import Search from "@/features/search/pages/Search";
import { changeAppLanguage, DEFAULT_LOCALE } from "./index";
import { TauriCommand } from "@/test/testConstants";

const { invokeMock } = vi.hoisted(() => ({
     invokeMock: vi.fn(async (command: string) => {
          if (command === TauriCommand.ScanLibrary) {
               return {
                    rootsTotal: 1,
                    rootsScanned: 1,
                    filesDiscovered: 1,
                    filesMarkedMissing: 0,
                    errorCount: 0,
                    errors: [],
               };
          }

          if (command === TauriCommand.ListMovieFiles) {
               return [
                    {
                         id: 42,
                         path: "/media/Example.mkv",
                         filename: "Example.mkv",
                         fileSizeBytes: 100,
                         availability: "available",
                    },
               ];
          }

          if (command === TauriCommand.ListTvShows) {
               return [];
          }

          return [];
     }),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

const localizedPages = [
     { path: "/", title: "خانه", englishTitle: "Home", element: <Home /> },
     {
          path: "/movies",
          title: "فیلم‌ها",
          englishTitle: "Movies",
          element: <Movies />,
     },
     {
          path: "/movies/:id",
          title: "جزئیات فایل فیلم",
          englishTitle: "Movie file details",
          element: <MovieDetails />,
          initialEntry: "/movies/42",
     },
     {
          path: "/search",
          title: "جستجو",
          englishTitle: "Search",
          element: <Search />,
     },
     {
          path: "*",
          title: "صفحه پیدا نشد",
          englishTitle: "Page not found",
          element: <NotFound />,
          initialEntry: "/missing",
     },
];

describe("localized MVP interface", () => {
     function renderPage(
          path: string,
          initialEntry: string | undefined,
          element: ReactNode,
     ) {
          render(
               <MediaLibraryProvider>
                    <MemoryRouter initialEntries={[initialEntry ?? path]}>
                         <Routes>
                              <Route path={path} element={element} />
                         </Routes>
                    </MemoryRouter>
               </MediaLibraryProvider>,
          );
     }

     beforeEach(async () => {
          await changeAppLanguage(DEFAULT_LOCALE);
     });

     afterEach(async () => {
          cleanup();
          await changeAppLanguage(DEFAULT_LOCALE);
     });

     it("translates navigation into English", async () => {
          await changeAppLanguage("en");

          render(
               <ThemeContext.Provider
                    value={{ theme: "system", setTheme: () => undefined }}
               >
                    <MemoryRouter>
                         <Navbar />
                    </MemoryRouter>
               </ThemeContext.Provider>,
          );

          expect(
               screen.getByRole("navigation", { name: "Main navigation" }),
          ).toBeTruthy();
          expect(screen.getByRole("link", { name: "Home" })).toBeTruthy();
          expect(screen.getByRole("link", { name: "Movies" })).toBeTruthy();
          expect(screen.getByRole("link", { name: "TV Shows" })).toBeTruthy();
          expect(screen.getByRole("link", { name: "Search" })).toBeTruthy();
          expect(screen.getByRole("link", { name: "Settings" })).toBeTruthy();
     });

     it("translates navigation and implemented pages into Persian", async () => {
          await changeAppLanguage("fa");

          render(
               <ThemeContext.Provider
                    value={{ theme: "system", setTheme: () => undefined }}
               >
                    <MemoryRouter>
                         <Navbar />
                    </MemoryRouter>
               </ThemeContext.Provider>,
          );

          expect(
               screen.getByRole("navigation", { name: "پیمایش اصلی" }),
          ).toBeTruthy();
          expect(screen.getByRole("link", { name: "خانه" })).toBeTruthy();
          expect(screen.getByRole("link", { name: "فیلم‌ها" })).toBeTruthy();
          expect(screen.getByRole("link", { name: "سریال‌ها" })).toBeTruthy();
          expect(screen.getByRole("link", { name: "جستجو" })).toBeTruthy();
          expect(screen.getByRole("link", { name: "تنظیمات" })).toBeTruthy();
     });

     it.each(localizedPages)(
          "translates the page at $path and preserves dynamic identifiers",
          async ({ path, initialEntry, title, element }) => {
               await changeAppLanguage("fa");
               renderPage(path, initialEntry, element);

               expect(
                    screen.getByRole("heading", { name: title }),
               ).toBeTruthy();

               if (path === "/movies/:id") {
                    expect(await screen.findByText("Example.mkv")).toBeTruthy();
               }
          },
     );

     it.each(localizedPages)(
          "shows the English page title at $path",
          async ({ path, initialEntry, englishTitle, element }) => {
               await changeAppLanguage("en");
               renderPage(path, initialEntry, element);

               expect(
                    screen.getByRole("heading", { name: englishTitle }),
               ).toBeTruthy();

               if (path === "/movies/:id") {
                    expect(await screen.findByText("Example.mkv")).toBeTruthy();
               }
          },
     );
});
