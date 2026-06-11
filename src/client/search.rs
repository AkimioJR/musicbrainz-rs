/// 搜索分页参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Options {
    /// 返回数量。MusicBrainz 最大支持 100。
    pub limit: Option<u32>,
    /// 起始偏移。
    pub offset: Option<u32>,
}

impl Options {
    /// 创建空搜索参数。
    pub const fn new() -> Self {
        Self {
            limit: None,
            offset: None,
        }
    }

    /// 设置返回数量。
    pub const fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// 设置起始偏移。
    pub const fn with_offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }
}
