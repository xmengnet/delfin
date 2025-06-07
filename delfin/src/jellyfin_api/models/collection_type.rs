use std::fmt::Display;

use jellyfin_api::types::{BaseItemKind, CollectionType as JFCollectionType};

#[derive(Debug, Clone, Copy)]
pub enum CollectionType {
    Movies,
    TvShows,
    Music,
    Playlists,
    Other,
    Boxsets,
}

// TODO: Get rid of our own CollectionType
impl From<Option<JFCollectionType>> for CollectionType {
    fn from(value: Option<JFCollectionType>) -> Self {
        value
            .map(|value| match value {
                JFCollectionType::Movies => CollectionType::Movies,
                JFCollectionType::Tvshows => CollectionType::TvShows,
                JFCollectionType::Music => CollectionType::Music,
                JFCollectionType::Playlists => CollectionType::Playlists,
                JFCollectionType::Boxsets => CollectionType::Boxsets,
                _ => CollectionType::Other,
            })
            .unwrap_or(CollectionType::Other)
    }
}

impl Display for CollectionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Movies => "Movies",
                Self::TvShows => "Shows",
                Self::Music => "Music",
                Self::Playlists => "Playlists",
                Self::Boxsets => "Collections",
                Self::Other => "Folder",
            }
        )
    }
}

impl CollectionType {
    pub fn icon(&self) -> String {
        match self {
            Self::Movies => "movies-and-tv-filled",
            Self::TvShows => "tv-filled",
            Self::Music => "music-note-2-filled",
            Self::Boxsets | Self::Playlists => "tag-multiple-filled",
            Self::Other => "folder-filled",
        }
        .to_string()
    }

    pub fn item_type(&self) -> Vec<BaseItemKind> {
        match self {
            Self::Movies => vec![BaseItemKind::Movie],
            Self::TvShows => vec![BaseItemKind::Series],
            Self::Music => vec![BaseItemKind::MusicAlbum],
            Self::Playlists => vec![BaseItemKind::Playlist],
            Self::Boxsets => vec![BaseItemKind::BoxSet],
            Self::Other => vec![BaseItemKind::Movie, BaseItemKind::Series],
        }
    }
}
