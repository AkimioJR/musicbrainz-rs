/// MusicBrainz 客户端错误。
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    /// URL 无法解析或拼接。
    #[error("invalid MusicBrainz URL: {0}")]
    InvalidUrl(String),
    /// HTTP 请求失败。
    #[error(
        "MusicBrainz HTTP request failed: method={method}, url={url}, request_body={request_body:?}, response_body={response_body:?}, source={source}"
    )]
    Http {
        /// 请求方法。
        method: String,
        /// 请求 URL。
        url: String,
        /// 请求体。GET 请求通常为空。
        request_body: Option<String>,
        /// 响应体。如果请求没有收到响应，或读取响应体失败，则为空。
        response_body: Option<String>,
        /// 底层 HTTP 错误。
        #[source]
        source: reqwest::Error,
    },
    /// JSON 反序列化失败。
    #[error("failed to deserialize MusicBrainz JSON: raw={raw}, source={source}")]
    Json {
        /// 反序列化失败时的原始响应文本。
        raw: String,
        /// 底层 JSON 错误。
        #[source]
        source: serde_json::Error,
    },
}

/// 客户端结果类型。
pub type ClientResult<T> = Result<T, ClientError>;
