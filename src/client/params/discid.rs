use super::Include;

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
