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

/// Release 与 release-group 查询可用的类型过滤。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseType {
    Album,
    Single,
    Ep,
    Broadcast,
    Other,
    Audiobook,
    AudioDrama,
    DjMix,
    Interview,
    Live,
    Mixtape,
    Remix,
    Soundtrack,
    Spokenword,
}

impl ReleaseType {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Album => "album",
            Self::Single => "single",
            Self::Ep => "ep",
            Self::Broadcast => "broadcast",
            Self::Other => "other",
            Self::Audiobook => "audiobook",
            Self::AudioDrama => "audio drama",
            Self::DjMix => "dj-mix",
            Self::Interview => "interview",
            Self::Live => "live",
            Self::Mixtape => "mixtape/street",
            Self::Remix => "remix",
            Self::Soundtrack => "soundtrack",
            Self::Spokenword => "spokenword",
        }
    }
}

/// Lookup 接口参数。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LookupOptions {
    pub inc: Vec<Include>,
    pub release_type: Option<ReleaseType>,
    pub status: Option<ReleaseStatus>,
}

impl LookupOptions {
    pub const fn new() -> Self {
        Self {
            inc: Vec::new(),
            release_type: None,
            status: None,
        }
    }

    pub fn with_inc(mut self, inc: Include) -> Self {
        self.inc.push(inc);
        self
    }

    pub fn with_incs(mut self, incs: impl IntoIterator<Item = Include>) -> Self {
        self.inc.extend(incs);
        self
    }

    pub const fn with_release_type(mut self, release_type: ReleaseType) -> Self {
        self.release_type = Some(release_type);
        self
    }

    pub const fn with_status(mut self, status: ReleaseStatus) -> Self {
        self.status = Some(status);
        self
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

/// Browse 接口参数。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BrowseOptions {
    pub inc: Vec<Include>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub release_type: Option<ReleaseType>,
    pub status: Option<ReleaseStatus>,
}

impl BrowseOptions {
    pub const fn new() -> Self {
        Self {
            inc: Vec::new(),
            limit: None,
            offset: None,
            release_type: None,
            status: None,
        }
    }

    pub fn with_inc(mut self, inc: Include) -> Self {
        self.inc.push(inc);
        self
    }

    pub fn with_incs(mut self, incs: impl IntoIterator<Item = Include>) -> Self {
        self.inc.extend(incs);
        self
    }

    pub const fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub const fn with_offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    pub const fn with_release_type(mut self, release_type: ReleaseType) -> Self {
        self.release_type = Some(release_type);
        self
    }

    pub const fn with_status(mut self, status: ReleaseStatus) -> Self {
        self.status = Some(status);
        self
    }
}

/// Disc ID 查询参数。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiscIdLookupOptions {
    pub inc: Vec<Include>,
    pub toc: Option<String>,
    pub cdstubs: Option<bool>,
    pub media_format_all: bool,
}

impl DiscIdLookupOptions {
    pub const fn new() -> Self {
        Self {
            inc: Vec::new(),
            toc: None,
            cdstubs: None,
            media_format_all: false,
        }
    }

    pub fn with_inc(mut self, inc: Include) -> Self {
        self.inc.push(inc);
        self
    }

    pub fn with_incs(mut self, incs: impl IntoIterator<Item = Include>) -> Self {
        self.inc.extend(incs);
        self
    }

    pub fn with_toc(mut self, toc: impl Into<String>) -> Self {
        self.toc = Some(toc.into());
        self
    }

    pub const fn with_cdstubs(mut self, cdstubs: bool) -> Self {
        self.cdstubs = Some(cdstubs);
        self
    }

    pub const fn with_media_format_all(mut self) -> Self {
        self.media_format_all = true;
        self
    }
}
