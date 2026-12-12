import i18n from "@/i18n";

type EpisodeTitleInput = {
     episodeNumber: number;
     title: string;
};

/** Checks whether a title is only a generic episode-number label.
 * @param title - Episode title to inspect.
 * @param episodeNumber - Number used by the generic title formats.
 * @returns True when the title contains no descriptive episode name.
 */
function isGenericEpisodeTitle(title: string, episodeNumber: number) {
     const normalizedTitle = title.trim();
     return (
          new RegExp(`^episode\\s+0*${episodeNumber}$`, "i").test(
               normalizedTitle,
          ) ||
          new RegExp(`^قسمت\\s+0*${episodeNumber}$`).test(normalizedTitle) ||
          normalizedTitle === String(episodeNumber)
     );
}

/** Formats an episode heading using the requested translation language.
 * @param episode - Episode number and stored title.
 * @param language - Locale used to select the translated heading.
 * @returns A localized generic heading or a heading containing the title.
 */
export function getEpisodeTitle(
     episode: EpisodeTitleInput,
     language: string,
): string {
     const t = i18n.getFixedT(language);

     return isGenericEpisodeTitle(episode.title, episode.episodeNumber)
          ? t("pages.tvShowDetails.episodeHeadingGeneric", {
                 number: episode.episodeNumber,
            })
          : t("pages.tvShowDetails.episodeHeading", {
                 number: episode.episodeNumber,
                 title: episode.title,
            });
}
