export type MediaType = "movie" | "tv_show";

export type FileStatus = "available" | "missing" | "unknown";

export type MediaFile = {
     id: number;
     path: string;
     filename: string;
     fileSizeBytes: number | null;
     availability: FileStatus;
};

export type TvShow = {
     id: number;
     title: string;
     overview: string | null;
     posterPath: string | null;
     backdropPath: string | null;
     rating: number | null;
};

export type TvShowDetails = TvShow & {
     seasons: Season[];
};

export type Season = {
     seasonNumber: number;
     episodes: Episode[];
};

export type Episode = {
     id: number;
     seasonNumber: number;
     episodeNumber: number;
     title: string;
     overview: string | null;
     files: MediaFile[];
};

export type LibraryScanSummary = {
     rootsTotal: number;
     rootsScanned: number;
     filesDiscovered: number;
     filesMarkedMissing: number;
     errorCount: number;
     errors: string[];
};
