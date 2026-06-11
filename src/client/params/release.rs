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
