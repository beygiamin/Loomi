import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MediaLibraryProvider } from "@/features/media/MediaLibraryProvider";
import Movies from "./Movies";
import { changeAppLanguage, DEFAULT_LOCALE } from "@/i18n";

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

     it("opens a selected available file and displays launch failures", async () => {
          invokeMock.mockImplementation(async command => {
               if (command === "scan_library") {
                    return scanSummary;
               }

               if (command === "list_movie_files") {
                    return [availableFile];
               }

               if (command === "list_tv_shows") {
                    return [];
               }

               if (command === "open_movie_file") {
                    throw new Error("default player could not be started");
               }

               throw new Error(`Unexpected command: ${command}`);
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

          expect(invokeMock).toHaveBeenCalledWith("open_movie_file", {
               path: availableFile.path,
          });
          expect((await screen.findByRole("alert")).textContent).toContain(
               "default player could not be started",
          );
     });

     it("rechecks files marked unavailable before attempting to open them", async () => {
          invokeMock.mockImplementation(async command => {
               if (command === "scan_library") {
                    return scanSummary;
               }

               if (command === "list_movie_files") {
                    return [{ ...availableFile, availability: "missing" }];
               }

               if (command === "list_tv_shows") {
                    return [];
               }

               if (command === "open_movie_file") {
                    throw new Error("Movie file is unavailable");
               }

               throw new Error(`Unexpected command: ${command}`);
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

          expect(invokeMock).toHaveBeenCalledWith("open_movie_file", {
               path: availableFile.path,
          });
          expect((await screen.findByRole("alert")).textContent).toContain(
               "Movie file is unavailable",
          );
     });
});
