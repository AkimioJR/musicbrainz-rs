use super::{Include, ReleaseStatus, ReleaseType};

/// Lookup 接口参数。
///
/// Lookup 用于按 MBID 读取单个 MusicBrainz 实体，并可通过 `inc` 展开关联数据。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LookupOptions {
    /// `inc`（include）参数，控制响应中额外展开的关联数据。
    pub inc: Vec<Include>,
    /// 发行或发行组类型过滤，例如 album、single、ep。
    pub release_type: Option<ReleaseType>,
    /// 发行状态过滤，例如 official、bootleg。
    pub status: Option<ReleaseStatus>,
}

impl LookupOptions {
    /// 创建空 lookup 参数。
    pub const fn new() -> Self {
        Self {
            inc: Vec::new(),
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
