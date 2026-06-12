use super::Include;

/// Disc ID 查询参数。
///
/// Disc ID 是根据音频 CD 的 TOC（table of contents，目录/轨道布局）计算出的标识。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiscIdLookupOptions {
    /// `inc`（include）参数，控制响应中额外展开的关联数据。
    pub inc: Vec<Include>,
    /// CD TOC（table of contents）字符串，用于在没有现成 Disc ID 时进行查询。
    pub toc: Option<String>,
    /// 是否返回 CD stub。CD stub 是尚未匹配正式 release 的光盘草稿信息。
    pub cdstubs: Option<bool>,
    /// 是否要求返回所有媒介格式，映射到 MusicBrainz 的 `media-format=all`。
    pub media_format_all: bool,
}

impl DiscIdLookupOptions {
    /// 创建空 Disc ID 查询参数。
    pub const fn new() -> Self {
        Self {
            inc: Vec::new(),
            toc: None,
            cdstubs: None,
            media_format_all: false,
        }
    }

    /// 追加一个 `inc`（include）值。
    pub fn with_inc(mut self, inc: Include) -> Self {
        self.inc.push(inc);
        self
    }

    /// 批量追加 `inc`（include）值。
    pub fn with_incs(mut self, incs: impl IntoIterator<Item = Include>) -> Self {
        self.inc.extend(incs);
        self
    }

    /// 设置 CD TOC（table of contents）字符串。
    pub fn with_toc(mut self, toc: impl Into<String>) -> Self {
        self.toc = Some(toc.into());
        self
    }

    /// 设置是否返回 CD stub。
    pub const fn with_cdstubs(mut self, cdstubs: bool) -> Self {
        self.cdstubs = Some(cdstubs);
        self
    }

    /// 要求 MusicBrainz 返回所有媒介格式。
    pub const fn with_media_format_all(mut self) -> Self {
        self.media_format_all = true;
        self
    }
}
