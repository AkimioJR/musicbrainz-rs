use std::fmt;

/// MusicBrainz `inc`（include）参数。
///
/// `inc` 用来要求 MusicBrainz 在响应中额外展开关联数据。多个值会被序列化为
/// `aliases+tags+url-rels` 这样的形式。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Include {
    /// 返回别名列表。
    Aliases,
    /// 返回 annotation（用户维护的长文本说明）。
    Annotation,
    /// 返回 artist-credit（展示用艺人署名）信息。
    ArtistCredits,
    /// 返回 Disc ID 信息。
    DiscIds,
    /// 返回流派标签。
    Genres,
    /// 返回 ISRC（International Standard Recording Code，国际标准录音编码）。
    Isrcs,
    /// 返回厂牌信息。
    Labels,
    /// 返回媒介、音轨和光盘信息。
    Media,
    /// 返回用户评分。
    Ratings,
    /// 返回录音信息。
    Recordings,
    /// 返回发行组信息。
    ReleaseGroups,
    /// 返回发行信息。
    Releases,
    /// 返回普通标签。
    Tags,
    /// 返回 URL 关系；`rels` 是 relationships 的缩写。
    UrlRels,
    /// 返回作品关系；`rels` 是 relationships 的缩写。
    WorkRels,
    /// 自定义 include 值，用于当前枚举尚未覆盖的 MusicBrainz 参数。
    Raw(String),
}

impl Include {
    /// 创建一个自定义 `inc` 值。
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
