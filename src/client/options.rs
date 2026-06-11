/// MusicBrainz `inc` 参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Include {
    Aliases,
    Annotation,
    ArtistCredits,
    DiscIds,
    Genres,
    Isrcs,
    Labels,
    Media,
    Ratings,
    Recordings,
    ReleaseGroups,
    Releases,
    Tags,
    UrlRels,
    WorkRels,
    Raw(String),
}

impl Include {
    pub fn raw(value: impl Into<String>) -> Self {
        Self::Raw(value.into())
    }

    pub(crate) fn as_str(&self) -> &str {
        match self {
            Self::Aliases => "aliases",
            Self::Annotation => "annotation",
            Self::ArtistCredits => "artist-credits",
            Self::DiscIds => "discids",
            Self::Genres => "genres",
            Self::Isrcs => "isrcs",
            Self::Labels => "labels",
            Self::Media => "media",
            Self::Ratings => "ratings",
            Self::Recordings => "recordings",
            Self::ReleaseGroups => "release-groups",
            Self::Releases => "releases",
            Self::Tags => "tags",
            Self::UrlRels => "url-rels",
            Self::WorkRels => "work-rels",
            Self::Raw(value) => value.as_str(),
        }
    }
}

/// Release 查询可用的状态过滤。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseStatus {
    Official,
    Promotion,
    Bootleg,
    PseudoRelease,
    Withdrawn,
    Cancelled,
}

impl ReleaseStatus {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Promotion => "promotion",
            Self::Bootleg => "bootleg",
            Self::PseudoRelease => "pseudo-release",
            Self::Withdrawn => "withdrawn",
            Self::Cancelled => "cancelled",
        }
    }
}
