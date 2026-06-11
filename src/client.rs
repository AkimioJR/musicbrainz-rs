pub mod errors;
pub mod limiter;
pub mod search;

use std::sync::Arc;
use std::time::Duration;

use reqwest::Method;
use reqwest::Url;
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;

use errors::{ClientError, ClientResult};
use limiter::RateLimiter;

use crate::models::{ArtistListDto, RecordingListDto, ReleaseGroupListDto, ReleaseListDto};

/// MusicBrainz Web Service v2 默认地址。
pub const DEFAULT_BASE_URL: &str = "https://musicbrainz.org/ws/2/";

/// 默认超时时间
const DEFAULT_TIME_OUT: Duration = Duration::from_secs(20);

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

/// MusicBrainz 异步客户端。
///
/// 客户端默认使用官方建议的 1 request/second 限流。克隆后的客户端共享同一个
/// 限流器，适合在多个异步任务中复用。
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    limiter: Arc<Mutex<RateLimiter>>,
    base_url: Url,
    timeout: Duration,
    ua: String,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

/// 创建客户端相关方法
impl Client {
    /// 使用默认配置创建客户端。
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .build()
            .expect("default reqwest client should be created");

        Self {
            http,
            limiter: Arc::new(Mutex::new(RateLimiter::new(Duration::from_secs(1)))),
            base_url: Url::parse(DEFAULT_BASE_URL)
                .expect("default MusicBrainz URL should be valid"),
            timeout: DEFAULT_TIME_OUT,
            ua: DEFAULT_UA.to_owned(),
        }
    }

    pub fn with_url(mut self, base_url: impl Into<Url>) -> Self {
        self.set_baseurl(base_url);
        self
    }

    pub fn with_timeout(mut self, timeout: impl Into<Duration>) -> Self {
        self.set_timeout(timeout);
        self
    }

    pub fn with_ua(mut self, ua: impl Into<String>) -> Self {
        self.set_ua(ua);
        self
    }
}

/// 设置客户端的一些方法
impl Client {
    /// 设置 base_url
    pub fn set_baseurl(&mut self, base_url: impl Into<Url>) {
        self.base_url = base_url.into()
    }

    /// 设置请求超时时间
    pub fn set_timeout(&mut self, timeout: impl Into<Duration>) {
        self.timeout = timeout.into()
    }

    /// 设置 UserAgent
    pub fn set_ua(&mut self, ua: impl Into<String>) {
        self.ua = ua.into()
    }
}

/// API 请求相关函数
impl Client {
    /// 搜索艺人。
    pub async fn search_artists(
        &self,
        query: impl AsRef<str>,
        options: search::Options,
    ) -> ClientResult<ArtistListDto> {
        self.search("artist", query.as_ref(), options).await
    }

    /// 搜索发行，也就是 MusicBrainz release，通常对应具体版本的专辑、单曲或 EP。
    pub async fn search_releases(
        &self,
        query: impl AsRef<str>,
        options: search::Options,
    ) -> ClientResult<ReleaseListDto> {
        self.search("release", query.as_ref(), options).await
    }

    /// 搜索发行组，也就是 MusicBrainz release-group，通常更接近“专辑”这个抽象概念。
    pub async fn search_release_groups(
        &self,
        query: impl AsRef<str>,
        options: search::Options,
    ) -> ClientResult<ReleaseGroupListDto> {
        self.search("release-group", query.as_ref(), options).await
    }

    /// 搜索录音，也就是 MusicBrainz recording，通常对应一首具体音轨或歌曲录音。
    pub async fn search_recordings(
        &self,
        query: impl AsRef<str>,
        options: search::Options,
    ) -> ClientResult<RecordingListDto> {
        self.search("recording", query.as_ref(), options).await
    }

    /// 搜索指定实体类型。
    ///
    /// `entity` 需要是 MusicBrainz `/ws/2/<entity>` 路径中的实体名，例如
    /// `artist`、`release`、`release-group` 或 `recording`。
    pub async fn search<T>(
        &self,
        entity: &str,
        query: &str,
        options: search::Options,
    ) -> ClientResult<T>
    where
        T: DeserializeOwned,
    {
        let url = self.build_search_url(entity, query, options)?;

        self.get_json(url).await
    }

    fn build_search_url(
        &self,
        entity: &str,
        query: &str,
        options: search::Options,
    ) -> ClientResult<Url> {
        let mut url = self
            .base_url
            .join(entity)
            .map_err(|_| ClientError::InvalidUrl(format!("{}{}", self.base_url, entity)))?;

        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("query", query);

            if let Some(limit) = options.limit {
                pairs.append_pair("limit", &limit.min(100).to_string());
            }

            if let Some(offset) = options.offset {
                pairs.append_pair("offset", &offset.to_string());
            }
        }

        Ok(url)
    }

    async fn get_json<T>(&self, url: Url) -> ClientResult<T>
    where
        T: DeserializeOwned,
    {
        self.wait_for_rate_limit().await;

        let method = Method::GET;
        let url_text = url.to_string();
        let request_body: Option<String> = None;

        let response = self
            .http
            .request(method.clone(), url)
            .timeout(self.timeout)
            .header("User-Agent", &self.ua)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|source| ClientError::Http {
                method: method.to_string(),
                url: url_text.clone(),
                request_body: request_body.clone(),
                response_body: None,
                source,
            })?;

        let status_error = response.error_for_status_ref().err();
        let body = response.text().await.map_err(|source| ClientError::Http {
            method: method.to_string(),
            url: url_text.clone(),
            request_body: request_body.clone(),
            response_body: None,
            source,
        })?;

        if let Some(source) = status_error {
            return Err(ClientError::Http {
                method: method.to_string(),
                url: url_text,
                request_body,
                response_body: Some(body),
                source,
            });
        }

        serde_json::from_str(&body).map_err(|source| ClientError::Json { raw: body, source })
    }

    async fn wait_for_rate_limit(&self) {
        self.limiter.lock().await.wait().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证搜索 URL 会补充 query、fmt、limit 和 offset 参数。
    #[test]
    fn builds_search_url() {
        let client = Client::new();

        let url = client
            .build_search_url(
                "artist",
                "artist:nirvana",
                search::Options::new().with_limit(10).with_offset(20),
            )
            .expect("search URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/artist?query=artist%3Anirvana&limit=10&offset=20"
        );
    }

    /// 验证 limit 会按照 MusicBrainz 最大值限制为 100。
    #[test]
    fn caps_search_limit_at_100() {
        let client = Client::new();

        let url = client
            .build_search_url(
                "release",
                "nevermind",
                search::Options::new().with_limit(250),
            )
            .expect("search URL should be created");

        assert!(url.as_str().contains("limit=100"));
    }

    /// 使用 MusicBrainz 官方接口搜索艺人，验证客户端请求、限流和 JSON 模型可以协同工作。
    #[tokio::test]
    async fn searches_artists_from_musicbrainz() {
        let client = Client::new();

        let response = client
            .search_artists("artist:nirvana", search::Options::new().with_limit(1))
            .await
            .expect("artist search should succeed");

        assert!(!response.items.is_empty());
    }

    /// 验证 HTTP 状态错误会保留请求 URL、请求方法和响应体。
    #[tokio::test]
    async fn http_error_keeps_request_and_response_context() {
        let client = Client::new();

        let error = client
            .search::<ArtistListDto>(
                "not-found",
                "artist:nirvana",
                search::Options::new().with_limit(1),
            )
            .await
            .expect_err("invalid endpoint should fail");

        match error {
            ClientError::Http {
                method,
                url,
                request_body,
                response_body,
                ..
            } => {
                assert_eq!(method, "GET");
                assert!(url.contains("/ws/2/not-found"));
                assert_eq!(request_body, None);
                assert!(response_body.is_some());
            }
            other => panic!("expected HTTP error, got {other:?}"),
        }
    }

    /// 验证 JSON 错误会保留原始响应文本。
    #[test]
    fn json_error_keeps_raw_body() {
        let raw = "not json".to_owned();
        let error = serde_json::from_str::<ArtistListDto>(&raw)
            .map_err(|source| ClientError::Json {
                raw: raw.clone(),
                source,
            })
            .expect_err("invalid JSON should fail");

        match error {
            ClientError::Json { raw, .. } => assert_eq!(raw, "not json"),
            other => panic!("expected JSON error, got {other:?}"),
        }
    }
}
