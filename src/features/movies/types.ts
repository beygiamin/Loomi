export type FileStatus = "available" | "missing" | "unknown";

export type MovieFile = {
     id: number;
     path: string;
     filename: string;
     fileSizeBytes: number | null;
     availability: FileStatus;
};

export type LibraryScanSummary = {
     rootsTotal: number;
     rootsScanned: number;
     filesDiscovered: number;
     filesMarkedMissing: number;
     errorCount: number;
     errors: string[];
};
