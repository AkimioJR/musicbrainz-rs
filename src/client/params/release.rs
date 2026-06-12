/// Release 查询可用的状态过滤。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseStatus {
    /// 正式发行。
    Official,
    /// 宣传发行。
    Promotion,
    /// 非官方发行。
    Bootleg,
    /// 伪发行，通常是为另一种文字或语言建立的等价版本。
    PseudoRelease,
    /// 已撤回。
    Withdrawn,
    /// 已取消。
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
    /// 专辑。
    Album,
    /// 单曲。
    Single,
    /// EP（extended play，迷你专辑）。
    Ep,
    /// 广播节目。
    Broadcast,
    /// 其他类型。
    Other,
    /// 有声书。
    Audiobook,
    /// 广播剧或音频剧。
    AudioDrama,
    /// DJ mix。
    DjMix,
    /// 访谈。
    Interview,
    /// 现场录音。
    Live,
    /// Mixtape 或街头发行。
    Mixtape,
    /// Remix 发行。
    Remix,
    /// 原声带。
    Soundtrack,
    /// 朗读、演讲等 spoken word 作品。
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
