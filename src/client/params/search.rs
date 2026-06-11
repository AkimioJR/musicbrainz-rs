/// 搜索分页参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SearchOptions {
    /// 返回数量。MusicBrainz 最大支持 100。
    pub limit: Option<u32>,
    /// 起始偏移。
    pub offset: Option<u32>,
    /// 是否启用 MusicBrainz dismax 搜索模式。
    pub dismax: bool,
}

impl SearchOptions {
    /// 创建空搜索参数。
    pub const fn new() -> Self {
        Self {
            limit: None,
            offset: None,
            dismax: false,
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

    /// 启用 dismax 搜索模式。
    pub const fn with_dismax(mut self) -> Self {
        self.dismax = true;
        self
    }
}
