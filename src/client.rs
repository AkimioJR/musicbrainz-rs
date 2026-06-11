mod api;
mod config;
pub mod errors;
pub mod limiter;
pub mod params;

use std::sync::Arc;
use std::time::Duration;

use reqwest::Method;
use reqwest::Url;
use serde::de::DeserializeOwned;
use tokio::sync::{Mutex, RwLock};

use config::Config;
use errors::{ClientError, ClientResult};
use limiter::RateLimiter;

pub use config::{DEFAULT_BASE_URL, DEFAULT_TIME_OUT, DEFAULT_UA};

/// MusicBrainz 异步客户端。
///
/// 客户端默认使用官方建议的 1 request/second 限流。克隆后的客户端共享同一个
/// 限流器，适合在多个异步任务中复用。
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    limiter: Arc<Mutex<RateLimiter>>,
    config: Arc<RwLock<Config>>,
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
            config: Arc::new(RwLock::new(Config::default())),
        }
    }

    pub async fn with_url(self, base_url: impl Into<Url>) -> Self {
        self.set_baseurl(base_url).await;
        self
    }

    pub async fn with_timeout(self, timeout: impl Into<Duration>) -> Self {
        self.set_timeout(timeout).await;
        self
    }

    pub async fn with_ua(self, ua: impl Into<String>) -> Self {
        self.set_ua(ua).await;
        self
    }
}

/// 设置客户端的一些方法
impl Client {
    /// 设置 base_url
    pub async fn set_baseurl(&self, base_url: impl Into<Url>) {
        self.config.write().await.set_base_url(base_url);
    }

    /// 设置请求超时时间
    pub async fn set_timeout(&self, timeout: impl Into<Duration>) {
        self.config.write().await.set_timeout(timeout);
    }

    /// 设置 UserAgent
    pub async fn set_ua(&self, ua: impl Into<String>) {
        self.config.write().await.set_ua(ua);
    }
}

impl Client {
    /// 统一请求出口。
    ///
    /// 所有 API 方法最终都应通过这里发起 HTTP 请求，确保限流、请求头、
    /// 错误上下文和 JSON 反序列化行为保持一致。
    async fn request<T>(&self, url: Url, timeout: Duration, ua: String) -> ClientResult<T>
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
            .timeout(timeout)
            .header("User-Agent", ua)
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
