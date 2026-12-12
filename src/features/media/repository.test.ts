import { beforeEach, describe, expect, it, vi } from "vitest";
import { TauriMediaLibraryRepository } from "./repository";
import {
     Episode,
     MediaFile,
     Season,
     TvShow,
     TvShowDetails,
} from "./types";
import { TauriCommand } from "@/test/testConstants";

const { invokeMock } = vi.hoisted(() => ({
     invokeMock: vi.fn<
          (command: string, args?: Record<string, unknown>) => Promise<unknown>
     >(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

describe("TauriMediaLibraryRepository", () => {
     const repository = new TauriMediaLibraryRepository();

     beforeEach(() => {
          invokeMock.mockReset();
     });

     it("hydrates movie file JSON into MediaFile models", async () => {
          invokeMock.mockResolvedValue([
               {
                    id: 2,
                    path: "/movies/Example.mkv",
                    filename: "Example.mkv",
                    fileSizeBytes: 120,
                    availability: "available",
               },
          ]);

          const [file] = await repository.listMovieFiles();

          expect(file).toBeInstanceOf(MediaFile);
          expect(file.isAvailable()).toBe(true);
     });

     it("hydrates TV summaries into TvShow models", async () => {
          invokeMock.mockResolvedValue([
               {
                    id: 7,
                    title: "Example Show",
                    overview: null,
                    posterPath: null,
                    backdropPath: null,
                    rating: null,
               },
          ]);

          const [show] = await repository.listTvShows();

          expect(show).toBeInstanceOf(TvShow);
     });

     it("hydrates a nested TV detail graph into related models", async () => {
          invokeMock.mockResolvedValue({
               id: 7,
               title: "Example Show",
               overview: null,
               posterPath: null,
               backdropPath: null,
               rating: null,
               seasons: [
                    {
                         seasonNumber: 0,
                         episodes: [
                              {
                                   id: 13,
                                   seasonNumber: 0,
                                   episodeNumber: 1,
                                   title: "Special",
                                   overview: null,
                                   files: [
                                        {
                                             id: 22,
                                             path: "/tv/S00E01.mkv",
                                             filename: "S00E01.mkv",
                                             fileSizeBytes: 120,
                                             availability: "available",
                                        },
                                   ],
                              },
                         ],
                    },
               ],
          });

          const show = await repository.getTvShow(7);

          expect(show).toBeInstanceOf(TvShowDetails);
          expect(show?.getSeasons()[0]).toBeInstanceOf(Season);
          expect(show?.findEpisode(0, 1)).toBeInstanceOf(Episode);
          expect(show?.findEpisode(0, 1)?.getFiles()[0]).toBeInstanceOf(MediaFile);
     });

     it("routes library-root operations through their Tauri commands", async () => {
          const root = { id: 1, path: "/movies", mediaType: "movie" };
          invokeMock
               .mockResolvedValueOnce([root])
               .mockResolvedValueOnce(root)
               .mockResolvedValueOnce(undefined)
               .mockResolvedValueOnce(undefined);

          await expect(repository.listLibraryRoots("movie")).resolves.toEqual([
               root,
          ]);
          await repository.addLibraryRoot("/movies", "movie");
          await repository.removeLibraryRoot("/movies", "movie");
          await repository.retryLibraryStorage();

          expect(invokeMock).toHaveBeenNthCalledWith(
               1,
               TauriCommand.ListLibraryRoots,
               { mediaType: "movie" },
          );
          expect(invokeMock).toHaveBeenNthCalledWith(
               2,
               TauriCommand.AddLibraryRoot,
               { path: "/movies", mediaType: "movie" },
          );
          expect(invokeMock).toHaveBeenNthCalledWith(
               3,
               TauriCommand.RemoveLibraryRoot,
               { path: "/movies", mediaType: "movie" },
          );
          expect(invokeMock).toHaveBeenNthCalledWith(
               4,
               TauriCommand.RetryLibraryStorage,
          );
     });
});