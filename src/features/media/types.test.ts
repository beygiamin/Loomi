import { describe, expect, it } from "vitest";
import {
     Episode,
     MediaFile,
     Season,
     TvShowDetails,
} from "./types";

describe("TV show domain relationships", () => {
     it("finds seasons, episodes, and their media files", () => {
          const episode = new Episode({
               id: 13,
               seasonNumber: 1,
               episodeNumber: 2,
               title: "Episode 2",
               overview: null,
               files: [{
                    id: 22,
                    path: "/tv/Example.Show.S01E02.mkv",
                    filename: "Example.Show.S01E02.mkv",
                    fileSizeBytes: 120,
                    availability: "available",
               }],
          });
          const season = new Season({
               seasonNumber: 1,
               episodes: [episode],
          });
          const show = new TvShowDetails({
               id: 7,
               title: "Example Show",
               overview: null,
               posterPath: null,
               backdropPath: null,
               rating: null,
               seasons: [season],
          });

          expect(show.findSeason(1)).toBe(season);
          expect(season.findEpisode(2)).toBe(episode);
          expect(episode.findFile(22)?.filename).toBe("Example.Show.S01E02.mkv");
     });

     it("keeps owned child collections read-only to callers", () => {
          const file = new MediaFile(
               22,
               "/tv/Example.Show.S01E02.mkv",
               "Example.Show.S01E02.mkv",
               120,
               "available",
          );
          const episode = new Episode({
               id: 13,
               seasonNumber: 1,
               episodeNumber: 2,
               title: "Episode 2",
               overview: null,
               files: [file],
          });
          const season = new Season({
               seasonNumber: 1,
               episodes: [episode],
          });
          const show = new TvShowDetails({
               id: 7,
               title: "Example Show",
               overview: null,
               posterPath: null,
               backdropPath: null,
               rating: null,
               seasons: [season],
          });

          if (false) {
               // @ts-expect-error Child collections are not public mutable arrays.
               show.seasons.push(season);
               // @ts-expect-error Child collections are not public mutable arrays.
               season.episodes.push(episode);
               // @ts-expect-error Child collections are not public mutable arrays.
               episode.files.push(file);
          }

          expect(show.getSeasons()).toEqual([season]);
          expect(season.getEpisodes()).toEqual([episode]);
          expect(episode.getFiles()).toEqual([file]);
     });
});
