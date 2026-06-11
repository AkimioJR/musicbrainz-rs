use std::time::Duration;

use reqwest::Url;

/// MusicBrainz Web Service v2 默认地址。
pub const DEFAULT_BASE_URL: &str = "https://musicbrainz.org/ws/2/";

/// 默认超时时间。
pub const DEFAULT_TIME_OUT: Duration = Duration::from_secs(20);

/// 默认 User-Agent。
///
/// MusicBrainz 官方要求客户端提供可识别的 User-Agent，方便服务端在异常流量
/// 或兼容性问题出现时联系维护者。
pub const DEFAULT_UA: &str = concat!(
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/AkimioJR/",
    env!("CARGO_PKG_NAME"),
    ")"
);

/// 客户端配置。
#[derive(Debug, Clone)]
pub struct Config {
    base_url: Url,
    timeout: Duration,
    ua: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            base_url: Url::parse(DEFAULT_BASE_URL)
                .expect("default MusicBrainz URL should be valid"),
            timeout: DEFAULT_TIME_OUT,
            ua: DEFAULT_UA.to_owned(),
        }
    }
}

impl Config {
    /// 设置 API 根地址。
    pub fn set_base_url(&mut self, base_url: impl Into<Url>) {
        self.base_url = base_url.into();
    }

    /// 设置请求超时时间。
    pub fn set_timeout(&mut self, timeout: impl Into<Duration>) {
        self.timeout = timeout.into();
    }

    /// 设置 User-Agent。
    pub fn set_ua(&mut self, ua: impl Into<String>) {
        self.ua = ua.into();
    }

    pub(crate) fn snapshot(&self) -> Snapshot {
        Snapshot {
            base_url: self.base_url.clone(),
            timeout: self.timeout,
            ua: self.ua.clone(),
        }
    }
}

/// 单次请求使用的配置快照。
#[derive(Debug, Clone)]
pub(crate) struct Snapshot {
    pub(crate) base_url: Url,
    pub(crate) timeout: Duration,
    pub(crate) ua: String,
}
