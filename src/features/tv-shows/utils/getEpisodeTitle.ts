import i18n from "@/i18n";

type EpisodeTitleInput = {
     episodeNumber: number;
     title: string;
};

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
