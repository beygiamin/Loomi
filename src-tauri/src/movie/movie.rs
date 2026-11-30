use super::movie_type::MovieType;

#[derive(Debug)]
pub struct Movie {
    pub id: i64,
    pub title: String,
    pub release_year: Option<i32>,
    pub movie_files: Vec<MovieType>,
}
