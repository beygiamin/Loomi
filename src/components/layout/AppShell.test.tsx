import { act, cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import userEvent from "@testing-library/user-event";
import { createMemoryRouter, Link, RouterProvider } from "react-router-dom";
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

function NextPage() {
     return <p>Next page</p>;
}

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

     it("renders the route while the initial library scan is pending", () => {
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

          expect(screen.getByText("Library content")).toBeTruthy();
          expect(
               screen.queryByText("Loading your local library..."),
          ).toBeNull();
     });

     it("keeps the current page visible while a destination route loads", async () => {
          let resolveNextRoute!: (route: { Component: typeof NextPage }) => void;
          const nextRoute = new Promise<{ Component: typeof NextPage }>(
               resolve => {
                    resolveNextRoute = resolve;
               },
          );
          const loadedRepository = {
               ...repository,
               scanLibrary: async () => ({
                    rootsTotal: 0,
                    rootsScanned: 0,
                    filesDiscovered: 0,
                    filesMarkedMissing: 0,
                    errorCount: 0,
                    errors: [],
               }),
          } satisfies MediaLibraryRepository;
          const router = createMemoryRouter([
               {
                    path: "/",
                    element: <AppShell />,
                    children: [
                         {
                              index: true,
                              element: (
                                   <>
                                        <p>Current page</p>
                                        <Link to="/next">Open next page</Link>
                                   </>
                              ),
                         },
                         { path: "next", lazy: () => nextRoute },
                    ],
               },
          ]);
          const user = userEvent.setup();

          render(
               <MediaLibraryProvider repository={loadedRepository}>
                    <RouterProvider router={router} />
               </MediaLibraryProvider>,
          );

          await screen.findByText("Current page");
          await user.click(screen.getByRole("link", { name: "Open next page" }));

          expect(screen.getByText("Current page")).toBeTruthy();
          expect(screen.queryByRole("status")).toBeNull();

          await act(async () => {
               resolveNextRoute({ Component: NextPage });
          });
          await screen.findByText("Next page");
     });
});