import { act, cleanup, render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MediaLibraryProvider } from "@/features/media/MediaLibraryProvider";
import { changeAppLanguage, DEFAULT_LOCALE } from "@/i18n";
import {
     MockError,
     TauriCommand,
     unexpectedCommand,
} from "@/test/testConstants";
import Home from "./Home";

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

const movieFile = {
     id: 1,
     path: "/media/Example Movie.mkv",
     filename: "Example Movie.mkv",
     fileSizeBytes: 100,
     availability: "available",
};

const tvShow = {
     id: 1,
     title: "Example Show",
     overview: null,
     posterPath: null,
     backdropPath: null,
     rating: null,
};

describe("Home", () => {
     beforeEach(async () => {
          invokeMock.mockReset();
          await changeAppLanguage(DEFAULT_LOCALE);
     });

     afterEach(async () => {
          cleanup();
          await changeAppLanguage(DEFAULT_LOCALE);
     });

     it("shows TV loading instead of an uninitialized TV count", async () => {
          let finishTvLoad:
               | ((shows: Array<typeof tvShow>) => void)
               | undefined;
          invokeMock.mockImplementation(async command => {
               if (command === TauriCommand.ScanLibrary) {
                    return scanSummary;
               }
               if (command === TauriCommand.ListMovieFiles) {
                    return [movieFile];
               }
               if (command === TauriCommand.ListTvShows) {
                    return new Promise<Array<typeof tvShow>>(resolve => {
                         finishTvLoad = resolve;
                    });
               }
               return unexpectedCommand(command);
          });

          render(
               <MemoryRouter>
                    <MediaLibraryProvider>
                         <Home />
                    </MediaLibraryProvider>
               </MemoryRouter>,
          );

          expect(
               await screen.findByText(
                    "Your library contains 1 movie files.",
               ),
          ).toBeTruthy();
          expect(
               screen
                    .getAllByRole("status")
                    .some(status => status.textContent === "Scanning..."),
          ).toBe(true);
          expect(
               screen.queryByText("0 TV shows are in your library."),
          ).toBeNull();

          await act(async () => {
               finishTvLoad?.([tvShow]);
          });
     });

     it("shows movie information when the TV library fails to load", async () => {
          invokeMock.mockImplementation(async command => {
               if (command === TauriCommand.ScanLibrary) {
                    return scanSummary;
               }
               if (command === TauriCommand.ListMovieFiles) {
                    return [movieFile];
               }
               if (command === TauriCommand.ListTvShows) {
                    throw new Error(MockError.DatabaseUnavailable);
               }
               return unexpectedCommand(command);
          });

          render(
               <MemoryRouter>
                    <MediaLibraryProvider>
                         <Home />
                    </MediaLibraryProvider>
               </MemoryRouter>,
          );

          expect(
               await screen.findByText(
                    "Your library contains 1 movie files.",
               ),
          ).toBeTruthy();
          expect(
               screen.getByRole("alert").textContent,
          ).toContain("Unable to load TV shows.");
          expect(
               screen.queryByText("0 TV shows are in your library."),
          ).toBeNull();
     });

     it("shows TV information when the movie library fails to load", async () => {
          invokeMock.mockImplementation(async command => {
               if (command === TauriCommand.ScanLibrary) {
                    return scanSummary;
               }
               if (command === TauriCommand.ListMovieFiles) {
                    throw new Error(MockError.DatabaseUnavailable);
               }
               if (command === TauriCommand.ListTvShows) {
                    return [tvShow];
               }
               return unexpectedCommand(command);
          });

          render(
               <MemoryRouter>
                    <MediaLibraryProvider>
                         <Home />
                    </MediaLibraryProvider>
               </MemoryRouter>,
          );

          expect(
               await screen.findByText("1 TV shows are in your library."),
          ).toBeTruthy();
          expect(
               screen.getByRole("alert").textContent,
          ).toContain("Unable to load your local library.");
          expect(
               screen.queryByText(
                    "Your library contains 0 movie files.",
               ),
          ).toBeNull();
     });
});
