import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createMemoryRouter, RouterProvider } from "react-router-dom";
import { MediaLibraryProvider } from "@/features/media/MediaLibraryProvider";
import type { MediaLibraryRepository } from "@/features/media/repository";
import type { LibraryScanSummary } from "@/features/media/types";
import { AppShell } from "./AppShell";
import "@/i18n";

vi.mock("./Header", () => ({ Header: () => <header /> }));

const pendingScan = new Promise<LibraryScanSummary>(() => undefined);
const repository = {
     listMovieFiles: async () => [],
     listTvShows: async () => [],
     getTvShow: async () => null,
     listLibraryRoots: async () => [],
     addLibraryRoot: async (path, mediaType) => ({ id: 1, path, mediaType }),
     removeLibraryRoot: async () => undefined,
     retryLibraryStorage: async () => undefined,
     scanLibrary: async () => pendingScan,
     openMovieFile: async () => undefined,
     openTvEpisodeFile: async () => undefined,
} satisfies MediaLibraryRepository;

describe("AppShell", () => {
     afterEach(cleanup);

     it("does not render a footer landmark", () => {
          const router = createMemoryRouter([
               { path: "/", element: <AppShell /> },
          ]);

          render(
               <MediaLibraryProvider repository={repository}>
                    <RouterProvider router={router} />
               </MediaLibraryProvider>,
          );

          expect(screen.queryByRole("contentinfo")).toBeNull();
     });

     it("shows a loading page while the initial library scan is pending", () => {
          const router = createMemoryRouter([
               {
                    path: "/",
                    element: <AppShell />,
                    children: [{ index: true, element: <p>Library content</p> }],
               },
          ]);

          render(
               <MediaLibraryProvider repository={repository}>
                    <RouterProvider router={router} />
               </MediaLibraryProvider>,
          );

          expect(screen.getByRole("status").textContent).toBe(
               "Loading your local library...",
          );
          expect(screen.queryByText("Library content")).toBeNull();
     });
});