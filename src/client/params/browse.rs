use super::{Include, ReleaseStatus, ReleaseType};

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
