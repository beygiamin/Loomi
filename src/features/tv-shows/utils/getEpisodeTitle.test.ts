import { describe, expect, it } from "vitest";
import { getEpisodeTitle } from "./getEpisodeTitle";

describe("getEpisodeTitle", () => {
     it("uses only the episode number for an inferred English title", () => {
          expect(
               getEpisodeTitle(
                    { episodeNumber: 1, title: "Episode 01" },
                    "en",
               ),
          ).toBe("Episode 1");
     });

     it("localizes an inferred title in Persian", () => {
          expect(
               getEpisodeTitle(
                    { episodeNumber: 1, title: "Episode 1" },
                    "fa",
               ),
          ).toBe("قسمت 1");
     });

     it("keeps meaningful titles in both languages", () => {
          expect(
               getEpisodeTitle(
                    { episodeNumber: 1, title: "The Beginning" },
                    "en",
               ),
          ).toBe("Episode 1: The Beginning");
          expect(
               getEpisodeTitle(
                    { episodeNumber: 1, title: "The Beginning" },
                    "fa",
               ),
          ).toBe("قسمت 1: The Beginning");
     });

     it("keeps a generic-looking title when its number does not match", () => {
          expect(
               getEpisodeTitle(
                    { episodeNumber: 1, title: "Episode 2" },
                    "en",
               ),
          ).toBe("Episode 1: Episode 2");
     });
});
