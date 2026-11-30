#[derive(Debug)]
pub struct MovieType {
    pub id: i64,
    pub path: String,
    pub movie_id: i64,
    pub status: FileStatus,
}

#[derive(Debug)]
pub enum FileStatus {
    Available,
    Missing,
    Unknown,
}
