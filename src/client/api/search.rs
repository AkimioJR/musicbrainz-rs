use reqwest::Url;
use serde::de::DeserializeOwned;

use super::params;
use crate::client::Client;
use crate::client::errors::{ClientError, ClientResult};
use crate::models::{ArtistListDto, RecordingListDto, ReleaseGroupListDto, ReleaseListDto};

/// 搜索相关 API 接口。
impl Client {
    /// 搜索艺人。
    pub async fn search_artists(
        &self,
        query: impl AsRef<str>,
        options: params::SearchOptions,
    ) -> ClientResult<ArtistListDto> {
        self.search("artist", query.as_ref(), options).await
    }

    /// 搜索发行，也就是 MusicBrainz release，通常对应具体版本的专辑、单曲或 EP。
    pub async fn search_releases(
        &self,
        query: impl AsRef<str>,
        options: params::SearchOptions,
    ) -> ClientResult<ReleaseListDto> {
        self.search("release", query.as_ref(), options).await
    }

    /// 搜索发行组，也就是 MusicBrainz release-group，通常更接近“专辑”这个抽象概念。
    pub async fn search_release_groups(
        &self,
        query: impl AsRef<str>,
        options: params::SearchOptions,
    ) -> ClientResult<ReleaseGroupListDto> {
        self.search("release-group", query.as_ref(), options).await
    }

    /// 搜索录音，也就是 MusicBrainz recording，通常对应一首具体音轨或歌曲录音。
    pub async fn search_recordings(
        &self,
        query: impl AsRef<str>,
        options: params::SearchOptions,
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
        options: params::SearchOptions,
    ) -> ClientResult<T>
    where
        T: DeserializeOwned,
    {
        let config = self.config.read().await.snapshot();
        let url = Self::build_search_url(&config.base_url, entity, query, options)?;

        self.request(url, config.timeout, config.ua).await
    }

    fn build_search_url(
        base_url: &Url,
        entity: &str,
        query: &str,
        options: params::SearchOptions,
    ) -> ClientResult<Url> {
        let mut url = base_url
            .join(entity)
            .map_err(|_| ClientError::InvalidUrl(format!("{}{}", base_url, entity)))?;

        {
            let mut pairs = url.query_pairs_mut();
            pairs.append_pair("query", query);

            if let Some(limit) = options.limit {
                pairs.append_pair("limit", &limit.min(100).to_string());
            }

            if let Some(offset) = options.offset {
                pairs.append_pair("offset", &offset.to_string());
            }

            if options.dismax {
                pairs.append_pair("dismax", "true");
            }
        }

        Ok(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证搜索 URL 会补充 query、limit 和 offset 参数。
    #[test]
    fn builds_search_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_search_url(
            &config.base_url,
            "artist",
            "artist:nirvana",
            params::SearchOptions::new().with_limit(10).with_offset(20),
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
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_search_url(
            &config.base_url,
            "release",
            "nevermind",
            params::SearchOptions::new().with_limit(250),
        )
        .expect("search URL should be created");

        assert!(url.as_str().contains("limit=100"));
    }

    /// 验证 search 支持 dismax 参数，并且不会追加 fmt=json。
    #[test]
    fn builds_search_url_with_dismax() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_search_url(
            &config.base_url,
            "recording",
            "smells like teen spirit",
            params::SearchOptions::new().with_dismax(),
        )
        .expect("search URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/recording?query=smells+like+teen+spirit&dismax=true"
        );
        assert!(!url.query().unwrap_or_default().contains("fmt=json"));
    }

    /// 使用 MusicBrainz 官方接口搜索艺人，验证客户端请求、限流和 JSON 模型可以协同工作。
    #[tokio::test]
    async fn searches_artists_from_musicbrainz() {
        let client = Client::new();

        let response = client
            .search_artists("artist:nirvana", params::SearchOptions::new().with_limit(1))
            .await
            .expect("artist search should succeed");

        assert!(!response.items.is_empty());
    }

    /// 验证克隆客户端共享配置，并且配置写入不会破坏后续请求。
    #[tokio::test]
    async fn cloned_client_uses_shared_config() {
        let client = Client::new();
        let cloned = client.clone();

        cloned.set_ua("musicbrainz-rs-test/0.1.0").await;

        let response = client
            .search_artists("artist:nirvana", params::SearchOptions::new().with_limit(1))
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
                params::SearchOptions::new().with_limit(1),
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
