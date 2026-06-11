use std::fmt;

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
}

impl fmt::Display for Include {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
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
        };

        f.write_str(value)
    }
}

pub(crate) fn join_includes(incs: &[Include]) -> Option<String> {
    if incs.is_empty() {
        None
    } else {
        Some(
            incs.iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("+"),
        )
    }
}
