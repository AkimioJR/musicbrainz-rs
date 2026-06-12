use super::{Include, ReleaseStatus, ReleaseType};

/// Browse 接口参数。
///
/// Browse 用于“按某个关联实体列出另一类实体”，例如按 artist 浏览 releases。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BrowseOptions {
    /// `inc`（include）参数，控制响应中额外展开的关联数据。
    pub inc: Vec<Include>,
    /// 返回数量。MusicBrainz 通常最大支持 100。
    pub limit: Option<u32>,
    /// 起始偏移，用于分页。
    pub offset: Option<u32>,
    /// 发行或发行组类型过滤，例如 album、single、ep。
    pub release_type: Option<ReleaseType>,
    /// 发行状态过滤，例如 official、bootleg。
    pub status: Option<ReleaseStatus>,
}

impl BrowseOptions {
    /// 创建空 browse 参数。
    pub const fn new() -> Self {
        Self {
            inc: Vec::new(),
            limit: None,
            offset: None,
            release_type: None,
            status: None,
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

    /// 设置发行或发行组类型过滤。
    pub const fn with_release_type(mut self, release_type: ReleaseType) -> Self {
        self.release_type = Some(release_type);
        self
    }

    /// 设置发行状态过滤。
    pub const fn with_status(mut self, status: ReleaseStatus) -> Self {
        self.status = Some(status);
        self
    }
}
