export type MediaType = "movie" | "tv_show";

export type LibraryRoot = {
     id: number;
     path: string;
     mediaType: MediaType;
};

export type FileStatus = "available" | "missing" | "unknown";

export class MediaFile {
     /** Creates a media-file model from its scalar fields.
      * @param id - Stable identifier of the persisted file.
      * @param path - Normalized filesystem path of the file.
      * @param filename - Name of the file at the end of its path.
      * @param fileSizeBytes - File size in bytes, or null when unavailable.
      * @param availability - Last known availability state.
      */
     constructor(
          public id: number,
          public path: string,
          public filename: string,
          public fileSizeBytes: number | null,
          public availability: FileStatus,
     ) {}

     /** Creates a media-file model from its serialized representation.
      * @param value - Serialized file fields.
      * @returns The corresponding media-file model.
      */
     static fromJSON(value: MediaFileJSON): MediaFile {
          return new MediaFile(
               value.id,
               value.path,
               value.filename,
               value.fileSizeBytes,
               value.availability,
          );
     }

     /** Indicates whether the file was last recorded as available.
      * @returns True when the file's availability is available.
      */
     isAvailable(): boolean {
          return this.availability === "available";
     }

     /** Indicates whether the file was last recorded as missing.
      * @returns True when the file's availability is missing.
      */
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
     /** Creates a TV-show summary model.
      * @param id - Stable identifier of the show.
      * @param title - Display title of the show.
      * @param overview - Optional show summary.
      * @param posterPath - Optional poster image path.
      * @param backdropPath - Optional backdrop image path.
      * @param rating - Optional rating value.
      */
     constructor(
          public id: number,
          public title: string,
          public overview: string | null,
          public posterPath: string | null,
          public backdropPath: string | null,
          public rating: number | null,
     ) {}

     /** Creates a TV-show model from its serialized representation.
      * @param value - Serialized show fields.
      * @returns The corresponding TV-show model.
      */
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

     /** Creates an episode and converts its media-file records to models.
      * @param value - Episode fields and serialized media-file records.
      */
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

     /** Returns the episode's media files as a read-only collection.
      * @returns The media files associated with the episode.
      */
     getFiles(): readonly MediaFile[] {
          return this.files;
     }

     /** Finds one local file by its stable identifier.
      * @param id - Identifier of the file to find.
      * @returns The matching file, or undefined when it is absent.
      */
     findFile(id: number): MediaFile | undefined {
          return this.files.find(file => file.id === id);
     }

     /** Finds one local file by its path.
      * @param path - Exact path of the file to find.
      * @returns The matching file, or undefined when it is absent.
      */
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

     /** Creates a season and converts serialized episode children to models.
      * @param value - Season number and its episode records or models.
      */
     constructor(value: {
          seasonNumber: number;
          episodes: Array<Episode | EpisodeJSON>;
     }) {
          this.seasonNumber = value.seasonNumber;
          this.episodes = value.episodes.map(episode =>
               episode instanceof Episode ? episode : new Episode(episode),
          );
     }

     /** Returns the season's episodes as a read-only collection.
      * @returns The episodes in this season.
      */
     getEpisodes(): readonly Episode[] {
          return this.episodes;
     }

     /** Finds an episode by its number within the season.
      * @param episodeNumber - Number of the episode to find.
      * @returns The matching episode, or undefined when it is absent.
      */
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

     /** Creates detailed show data and converts serialized season children.
      * @param value - Show fields and season records or models.
      */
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

     /** Creates detailed show data from a serialized object or existing model.
      * @param value - Serialized show details or an existing details model.
      * @returns The supplied model or its converted equivalent.
      */
     static fromJSON(
          value: TvShowDetailsJSON | TvShowDetails,
     ): TvShowDetails {
          if (value instanceof TvShowDetails) {
               return value;
          }

          return new TvShowDetails(value);
     }

     /** Returns the show's seasons as a read-only collection.
      * @returns The seasons in this show.
      */
     getSeasons(): readonly Season[] {
          return this.seasons;
     }

     /** Finds a season by its number.
      * @param seasonNumber - Number of the season to find.
      * @returns The matching season, or undefined when it is absent.
      */
     findSeason(seasonNumber: number): Season | undefined {
          return this.seasons.find(
               season => season.seasonNumber === seasonNumber,
          );
     }

     /** Finds an episode by its season and episode numbers.
      * @param seasonNumber - Number of the season containing the episode.
      * @param episodeNumber - Number of the episode to find.
      * @returns The matching episode, or undefined when either is absent.
      */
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
