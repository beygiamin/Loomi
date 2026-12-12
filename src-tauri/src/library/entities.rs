pub(crate) mod library_root {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "library_roots")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub path: String,
        pub path_key: String,
        pub media_type: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub(crate) mod movie_file {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "movie_files")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub path: String,
        pub path_key: String,
        pub filename: String,
        pub file_size_bytes: Option<i64>,
        pub availability: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub(crate) mod tv_show {
    use sea_orm::entity::prelude::*;

    #[sea_orm::model]
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "tv_shows")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub title: String,
        pub title_key: String,
        pub overview: Option<String>,
        pub poster_path: Option<String>,
        pub backdrop_path: Option<String>,
        pub rating: Option<f64>,
        #[sea_orm(has_many)]
        pub seasons: HasMany<super::tv_season::Entity>,
    }

    impl ActiveModelBehavior for ActiveModel {}
}

pub(crate) mod tv_season {
    use sea_orm::entity::prelude::*;

    #[sea_orm::model]
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "tv_seasons")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub show_id: i64,
        pub season_number: i64,
        #[sea_orm(belongs_to, from = "show_id", to = "id", on_delete = "Cascade")]
        pub show: BelongsTo<super::tv_show::Entity>,
        #[sea_orm(has_many)]
        pub episodes: HasMany<super::tv_episode::Entity>,
    }

    impl ActiveModelBehavior for ActiveModel {}
}

pub(crate) mod tv_episode {
    use sea_orm::entity::prelude::*;

    #[sea_orm::model]
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "tv_episodes")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub season_id: i64,
        pub episode_number: i64,
        pub title: String,
        pub overview: Option<String>,
        #[sea_orm(belongs_to, from = "season_id", to = "id", on_delete = "Cascade")]
        pub season: BelongsTo<super::tv_season::Entity>,
        #[sea_orm(has_many)]
        pub files: HasMany<super::tv_episode_file::Entity>,
    }

    impl ActiveModelBehavior for ActiveModel {}
}

pub(crate) mod tv_episode_file {
    use sea_orm::entity::prelude::*;

    #[sea_orm::model]
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "tv_episode_files")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub episode_id: i64,
        pub path: String,
        pub path_key: String,
        pub filename: String,
        pub file_size_bytes: Option<i64>,
        pub availability: String,
        #[sea_orm(belongs_to, from = "episode_id", to = "id", on_delete = "Cascade")]
        pub episode: BelongsTo<super::tv_episode::Entity>,
    }

    impl ActiveModelBehavior for ActiveModel {}
}
