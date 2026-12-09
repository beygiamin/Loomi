import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MediaLibraryProvider } from "@/features/media/MediaLibraryProvider";
import { changeAppLanguage, DEFAULT_LOCALE } from "@/i18n";
import TvShowDetails from "./TvShowDetails";
import { TauriCommand } from "@/test/testConstants";

const { invokeMock } = vi.hoisted(() => ({
     invokeMock: vi.fn<
          (command: string, args?: Record<string, unknown>) => Promise<unknown>
     >(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

const scanSummary = {
     rootsTotal: 1,
     rootsScanned: 1,
     filesDiscovered: 1,
     filesMarkedMissing: 0,
     errorCount: 0,
     errors: [],
};

const showDetails = {
     id: 7,
     title: "Example Show",
     overview: "A locally indexed show.",
     posterPath: null,
     backdropPath: null,
     rating: null,
     seasons: [
          {
               seasonNumber: 1,
               episodes: [
                    {
                         id: 13,
                         seasonNumber: 1,
                         episodeNumber: 1,
                         title: "Episode 1",
                         overview: null,
                         files: [
                              {
                                   id: 22,
                                   path: "/tv/Example.Show.S01E01.mkv",
                                   filename: "Example.Show.S01E01.mkv",
                                   fileSizeBytes: 120,
                                   availability: "available",
                              },
                         ],
                    },
               ],
          },
          {
               seasonNumber: 2,
               episodes: [
                    {
                         id: 14,
                         seasonNumber: 2,
                         episodeNumber: 1,
                         title: "Finale",
                         overview: null,
                         files: [],
                    },
               ],
          },
     ],
};

describe("TV show details", () => {
     beforeEach(async () => {
          invokeMock.mockReset();
          await changeAppLanguage(DEFAULT_LOCALE);
          invokeMock.mockImplementation(async command => {
               if (command === TauriCommand.ScanLibrary) {
                    return scanSummary;
               }
               if (command === TauriCommand.ListMovieFiles) {
                    return [];
               }
               if (command === TauriCommand.ListTvShows) {
                    return [showDetails];
               }
               if (command === TauriCommand.GetTvShow) {
                    return showDetails;
               }
               return undefined;
          });
     });

     afterEach(async () => {
          cleanup();
          await changeAppLanguage(DEFAULT_LOCALE);
     });

     it("lists a selected season and opens its associated episode file", async () => {
          const user = userEvent.setup();
          render(
               <MediaLibraryProvider>
                    <MemoryRouter initialEntries={["/tv-shows/7"]}>
                         <Routes>
                              <Route
                                   element={<TvShowDetails />}
                                   path="/tv-shows/:id"
                              />
                         </Routes>
                    </MemoryRouter>
               </MediaLibraryProvider>,
          );

          expect(
               await screen.findByRole("heading", { name: "Example Show" }),
          ).toBeTruthy();
          expect(
               await screen.findByText("Episode 1: Episode 1"),
          ).toBeTruthy();
          await user.click(await screen.findByRole("button", { name: "Open" }));

          expect(invokeMock).toHaveBeenCalledWith(
               TauriCommand.OpenTvEpisodeFile,
               {
                    path: "/tv/Example.Show.S01E01.mkv",
               },
          );
     });

     it("updates the episode list when another season is selected", async () => {
          const user = userEvent.setup();
          render(
               <MediaLibraryProvider>
                    <MemoryRouter initialEntries={["/tv-shows/7"]}>
                         <Routes>
                              <Route
                                   element={<TvShowDetails />}
                                   path="/tv-shows/:id"
                              />
                         </Routes>
                    </MemoryRouter>
               </MediaLibraryProvider>,
          );

          expect(await screen.findByText("Episode 1: Episode 1")).toBeTruthy();

          const seasonSelect = screen.getByRole("combobox", {
               name: "Season",
          });
          await user.click(seasonSelect);
          await user.keyboard("{ArrowDown}");
          await user.click(await screen.findByRole("option", { name: "Season 2" }));

          expect(await screen.findByText("Episode 1: Finale")).toBeTruthy();
          expect(screen.queryByText("Episode 1: Episode 1")).toBeNull();
     });
});
