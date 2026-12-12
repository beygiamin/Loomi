import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MediaLibraryProvider } from "@/features/media/MediaLibraryProvider";
import Movies from "./Movies";
import { changeAppLanguage, DEFAULT_LOCALE } from "@/i18n";
import {
     MockError,
     TauriCommand,
     unexpectedCommand,
} from "@/test/testConstants";

const { invokeMock } = vi.hoisted(() => ({
     invokeMock: vi.fn<
          (command: string, args?: Record<string, unknown>) => Promise<unknown>
     >(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

const availableFile = {
     id: 1,
     path: "/media/Example Movie.mkv",
     filename: "Example Movie.mkv",
     fileSizeBytes: 100,
     availability: "available",
};

const scanSummary = {
     rootsTotal: 1,
     rootsScanned: 1,
     filesDiscovered: 1,
     filesMarkedMissing: 0,
     errorCount: 0,
     errors: [],
};

describe("Movies", () => {
     beforeEach(async () => {
          invokeMock.mockReset();
          await changeAppLanguage(DEFAULT_LOCALE);
     });

     afterEach(async () => {
          cleanup();
          await changeAppLanguage(DEFAULT_LOCALE);
     });

     it("stacks search and scan controls on narrow screens", async () => {
          invokeMock.mockImplementation(async command => {
               if (command === TauriCommand.ScanLibrary) {
                    return scanSummary;
               }

               if (
                    command === TauriCommand.ListMovieFiles ||
                    command === TauriCommand.ListTvShows
               ) {
                    return [];
               }

               return unexpectedCommand(command);
          });

          render(
               <MemoryRouter>
                    <MediaLibraryProvider>
                         <Movies />
                    </MediaLibraryProvider>
               </MemoryRouter>,
          );

          const search = await screen.findByRole("searchbox", {
               name: "Search by filename",
          });
          const controls = search.parentElement;
          const scanButton = screen.getByRole("button", {
               name: "Scan library",
          });

          expect(controls?.className).not.toMatch(/\b(?:flex-col|sm:flex-row)\b/);
          expect(search.className).not.toContain("w-full");
          expect(scanButton.className).not.toContain("w-full");
     });

     it("opens a selected available file and displays launch failures", async () => {
          invokeMock.mockImplementation(async command => {
               if (command === TauriCommand.ScanLibrary) {
                    return scanSummary;
               }

               if (command === TauriCommand.ListMovieFiles) {
                    return [availableFile];
               }

               if (command === TauriCommand.ListTvShows) {
                    return [];
               }

               if (command === TauriCommand.OpenMovieFile) {
                    throw new Error(MockError.DefaultPlayerUnavailable);
               }

               return unexpectedCommand(command);
          });

          const user = userEvent.setup();
          render(
               <MemoryRouter>
                    <MediaLibraryProvider>
                         <Movies />
                    </MediaLibraryProvider>
               </MemoryRouter>,
          );

          await user.click(await screen.findByRole("button", { name: "Open" }));

          expect(invokeMock).toHaveBeenCalledWith(TauriCommand.OpenMovieFile, {
               path: availableFile.path,
          });
          expect((await screen.findByRole("alert")).textContent).toContain(
               MockError.DefaultPlayerUnavailable,
          );
     });

     it("rechecks files marked unavailable before attempting to open them", async () => {
          invokeMock.mockImplementation(async command => {
               if (command === TauriCommand.ScanLibrary) {
                    return scanSummary;
               }

               if (command === TauriCommand.ListMovieFiles) {
                    return [{ ...availableFile, availability: "missing" }];
               }

               if (command === TauriCommand.ListTvShows) {
                    return [];
               }

               if (command === TauriCommand.OpenMovieFile) {
                    throw new Error(MockError.MovieUnavailable);
               }

               return unexpectedCommand(command);
          });

          const user = userEvent.setup();
          render(
               <MemoryRouter>
                    <MediaLibraryProvider>
                         <Movies />
                    </MediaLibraryProvider>
               </MemoryRouter>,
          );

          await user.click(await screen.findByRole("button", { name: "Open" }));

          expect(invokeMock).toHaveBeenCalledWith(TauriCommand.OpenMovieFile, {
               path: availableFile.path,
          });
          expect((await screen.findByRole("alert")).textContent).toContain(
               MockError.MovieUnavailable,
          );
     });
});
