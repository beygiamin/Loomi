import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock, openMock } = vi.hoisted(() => ({
     invokeMock: vi.fn<
          (command: string, args?: Record<string, unknown>) => Promise<unknown>
     >(),
     openMock: vi.fn<() => Promise<unknown>>(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: openMock }));

import Settings from "./Settings";
import { MediaLibraryProvider } from "@/features/media/MediaLibraryProvider";
import {
     MockError,
     TauriCommand,
     TestUiText,
} from "@/test/testConstants";

describe("Settings media folders", () => {
     beforeEach(() => {
          invokeMock.mockReset();
          openMock.mockReset();
     });

     afterEach(() => {
          cleanup();
     });

     it("loads saved folders from the persistent library", async () => {
          invokeMock.mockImplementation(async (command, args) => {
               if (
                    command === TauriCommand.ListLibraryRoots &&
                    args?.mediaType === "movie"
               ) {
                    return [
                         {
                              id: 1,
                              path: "/media/movies",
                              mediaType: "movie",
                         },
                    ];
               }

               return [];
          });

          render(
               <MediaLibraryProvider>
                    <Settings />
               </MediaLibraryProvider>,
          );

          expect(await screen.findByText("/media/movies")).toBeTruthy();
          expect(invokeMock).toHaveBeenCalledWith(TauriCommand.ListLibraryRoots, {
               mediaType: "movie",
          });
     });

     it("persists a selected folder through the Rust library command", async () => {
          invokeMock.mockResolvedValue([]);
          openMock.mockResolvedValue("/media/movies");

          render(
               <MediaLibraryProvider>
                    <Settings />
               </MediaLibraryProvider>,
          );
          const selectFolderButton = await screen.findByRole("button", {
               name: "Add Movies folder",
          });
          await waitFor(() => {
               expect(selectFolderButton.hasAttribute("disabled")).toBe(false);
          });
          await userEvent.click(
               selectFolderButton,
          );

          expect(invokeMock).toHaveBeenCalledWith(TauriCommand.AddLibraryRoot, {
               path: "/media/movies",
               mediaType: "movie",
          });
          expect(invokeMock).toHaveBeenCalledWith(TauriCommand.ScanLibrary, {
               mediaType: "movie",
          });
     });

     it("adds a TV Shows folder to its independent library", async () => {
          invokeMock.mockResolvedValue([]);
          openMock.mockResolvedValue("/media/tv");

          render(
               <MediaLibraryProvider>
                    <Settings />
               </MediaLibraryProvider>,
          );
          const button = await screen.findByRole("button", {
               name: "Add TV Shows folder",
          });
          await waitFor(() => {
               expect(button.hasAttribute("disabled")).toBe(false);
          });
          await userEvent.click(button);

          expect(invokeMock).toHaveBeenCalledWith(TauriCommand.AddLibraryRoot, {
               path: "/media/tv",
               mediaType: "tv_show",
          });
          expect(invokeMock).toHaveBeenCalledWith(TauriCommand.ScanLibrary, {
               mediaType: "tv_show",
          });
     });

     it("does not show an empty-library state when storage initialization fails", async () => {
          let listAttempts = 0;
          invokeMock.mockImplementation(async command => {
               if (
                    command === TauriCommand.ListLibraryRoots &&
                    listAttempts++ === 0
               ) {
                    throw new Error(MockError.DatabaseUnavailable);
               }

               return [];
          });

          render(
               <MediaLibraryProvider>
                    <Settings />
               </MediaLibraryProvider>,
          );

          const alerts = await screen.findAllByRole("alert");
          expect(
               alerts.some(alert =>
                    alert.textContent?.includes(MockError.DatabaseUnavailable),
               ),
          ).toBe(true);
          expect(screen.queryByText(TestUiText.NoFolderSelected)).toBeNull();
          expect(
               screen.getByRole("button", { name: "Add Movies folder" }).hasAttribute(
                    "disabled",
               ),
          ).toBe(true);

          await userEvent.click(
               screen.getByRole("button", { name: TestUiText.RetryStorage }),
          );

          expect(
               await screen.findAllByText(TestUiText.NoFolderSelected),
          ).toHaveLength(2);
          expect(invokeMock).toHaveBeenCalledWith(
               TauriCommand.RetryLibraryStorage,
          );
     });
});
