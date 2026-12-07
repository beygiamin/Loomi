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
import { LibraryProvider } from "@/features/movies/LibraryProvider";

describe("Settings media folders", () => {
     beforeEach(() => {
          invokeMock.mockReset();
          openMock.mockReset();
     });

     afterEach(() => {
          cleanup();
     });

     it("loads saved folders from the persistent library", async () => {
          invokeMock.mockResolvedValue([{ id: 1, path: "/media/movies" }]);

          render(
               <LibraryProvider>
                    <Settings />
               </LibraryProvider>,
          );

          expect(await screen.findByText("/media/movies")).toBeTruthy();
          expect(invokeMock).toHaveBeenCalledWith("list_library_roots");
     });

     it("persists a selected folder through the Rust library command", async () => {
          invokeMock.mockResolvedValue([]);
          openMock.mockResolvedValue("/media/movies");

          render(
               <LibraryProvider>
                    <Settings />
               </LibraryProvider>,
          );
          const selectFolderButton = await screen.findByRole("button", {
               name: "Select folder",
          });
          await waitFor(() => {
               expect(selectFolderButton.hasAttribute("disabled")).toBe(false);
          });
          await userEvent.click(
               selectFolderButton,
          );

          expect(invokeMock).toHaveBeenCalledWith("add_library_root", {
               path: "/media/movies",
          });
          expect(invokeMock).toHaveBeenCalledWith("scan_library");
     });

     it("does not show an empty-library state when storage initialization fails", async () => {
          let listAttempts = 0;
          invokeMock.mockImplementation(async command => {
               if (command === "list_library_roots" && listAttempts++ === 0) {
                    throw new Error("database unavailable");
               }

               return [];
          });

          render(
               <LibraryProvider>
                    <Settings />
               </LibraryProvider>,
          );

          expect(
               await screen.findByText(/database unavailable/),
          ).toBeTruthy();
          expect(screen.queryByText("No folder selected")).toBeNull();
          expect(
               screen.getByRole("button", { name: "Select folder" }).hasAttribute(
                    "disabled",
               ),
          ).toBe(true);

          await userEvent.click(
               screen.getByRole("button", { name: "Retry storage" }),
          );

          expect(await screen.findByText("No folder selected")).toBeTruthy();
          expect(invokeMock).toHaveBeenCalledWith("retry_library_storage");
     });
});
