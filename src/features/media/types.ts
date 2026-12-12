export type MediaType = "movie" | "tv_show";

export type LibraryRoot = {
     id: number;
     path: string;
     mediaType: MediaType;
};

export type FileStatus = "available" | "missing" | "unknown";

export class MediaFile {
     constructor(
          public id: number,
          public path: string,
          public filename: string,
          public fileSizeBytes: number | null,
          public availability: FileStatus,
     ) {}

     static fromJSON(value: MediaFileJSON): MediaFile {
          return new MediaFile(
               value.id,
               value.path,
               value.filename,
               value.fileSizeBytes,
               value.availability,
          );
     }

     isAvailable(): boolean {
          return this.availability === "available";
     }

     isMissing(): boolean {
          return this.availability === "missing";
     }
}

export type MediaFileJSON = {
     id: number;
     path: string;
     filename: string;
     fileSizeBytes: number | null;
     availability: FileStatus;
};

export class TvShow {
     constructor(
          public id: number,
          public title: string,
          public overview: string | null,
          public posterPath: string | null,
          public backdropPath: string | null,
          public rating: number | null,
     ) {}

     static fromJSON(value: TvShowJSON): TvShow {
          return new TvShow(
               value.id,
               value.title,
               value.overview,
               value.posterPath,
               value.backdropPath,
               value.rating,
          );
     }
}

export type TvShowJSON = {
     id: number;
     title: string;
     overview: string | null;
     posterPath: string | null;
     backdropPath: string | null;
     rating: number | null;
};

export class Episode {
     public id: number;
     public seasonNumber: number;
     public episodeNumber: number;
     public title: string;
     public overview: string | null;
     private readonly files: MediaFile[];

     constructor(value: {
          id: number;
          seasonNumber: number;
          episodeNumber: number;
          title: string;
          overview: string | null;
          files: MediaFileJSON[];
     }) {
          this.id = value.id;
          this.seasonNumber = value.seasonNumber;
          this.episodeNumber = value.episodeNumber;
          this.title = value.title;
          this.overview = value.overview;
          this.files = value.files.map(file => MediaFile.fromJSON(file));
     }

     getFiles(): readonly MediaFile[] {
          return this.files;
     }

     findFile(id: number): MediaFile | undefined {
          return this.files.find(file => file.id === id);
     }

     findFileByPath(path: string): MediaFile | undefined {
          return this.files.find(file => file.path === path);
     }
}

export type EpisodeJSON = {
     id: number;
     seasonNumber: number;
     episodeNumber: number;
     title: string;
     overview: string | null;
     files: MediaFileJSON[];
};

export class Season {
     public seasonNumber: number;
     private readonly episodes: Episode[];

     constructor(value: {
          seasonNumber: number;
          episodes: Array<Episode | EpisodeJSON>;
     }) {
          this.seasonNumber = value.seasonNumber;
          this.episodes = value.episodes.map(episode =>
               episode instanceof Episode ? episode : new Episode(episode),
          );
     }

     getEpisodes(): readonly Episode[] {
          return this.episodes;
     }

     findEpisode(episodeNumber: number): Episode | undefined {
          return this.episodes.find(
               episode => episode.episodeNumber === episodeNumber,
          );
     }

}

export type SeasonJSON = {
     seasonNumber: number;
     episodes: EpisodeJSON[];
};

export class TvShowDetails extends TvShow {
     private readonly seasons: Season[];

     constructor(value: {
          id: number;
          title: string;
          overview: string | null;
          posterPath: string | null;
          backdropPath: string | null;
          rating: number | null;
          seasons: Array<Season | SeasonJSON>;
     }) {
          super(
               value.id,
               value.title,
               value.overview,
               value.posterPath,
               value.backdropPath,
               value.rating,
          );
          this.seasons = value.seasons.map(season =>
               season instanceof Season ? season : new Season(season),
          );
     }

     static fromJSON(
          value: TvShowDetailsJSON | TvShowDetails,
     ): TvShowDetails {
          if (value instanceof TvShowDetails) {
               return value;
          }

          return new TvShowDetails(value);
     }

     getSeasons(): readonly Season[] {
          return this.seasons;
     }

     findSeason(seasonNumber: number): Season | undefined {
          return this.seasons.find(
               season => season.seasonNumber === seasonNumber,
          );
     }

     findEpisode(
          seasonNumber: number,
          episodeNumber: number,
     ): Episode | undefined {
          return this.findSeason(seasonNumber)?.findEpisode(episodeNumber);
     }
}

export type TvShowDetailsJSON = {
     id: number;
     title: string;
     overview: string | null;
     posterPath: string | null;
     backdropPath: string | null;
     rating: number | null;
     seasons: Array<{
          seasonNumber: number;
          episodes: Array<{
               id: number;
               seasonNumber: number;
               episodeNumber: number;
               title: string;
               overview: string | null;
               files: MediaFileJSON[];
          }>;
     }>;
};

export type LibraryScanSummary = {
     rootsTotal: number;
     rootsScanned: number;
     filesDiscovered: number;
     filesMarkedMissing: number;
     errorCount: number;
     errors: string[];
};
