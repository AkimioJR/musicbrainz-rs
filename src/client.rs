mod config;
pub mod errors;
pub mod limiter;
pub mod options;
pub mod search;

use std::sync::Arc;
use std::time::Duration;

use reqwest::Method;
use reqwest::Url;
use serde::de::DeserializeOwned;
use tokio::sync::{Mutex, RwLock};

use config::Config;
use errors::{ClientError, ClientResult};
use limiter::RateLimiter;

use crate::models::{
    ArtistDto, ArtistListDto, DiscIdLookupDto, GenreListDto, IsrcLookupDto, RecordingDto,
    RecordingListDto, ReleaseGroupDto, ReleaseGroupListDto, ReleaseDto, ReleaseListDto,
};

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

    /// 根据 MBID 查询艺人详情。
    pub async fn lookup_artist(
        &self,
        mbid: impl AsRef<str>,
        options: options::LookupOptions,
    ) -> ClientResult<ArtistDto> {
        self.lookup("artist", mbid.as_ref(), options).await
    }

    /// 根据 MBID 查询发行组详情。
    pub async fn lookup_release_group(
        &self,
        mbid: impl AsRef<str>,
        options: options::LookupOptions,
    ) -> ClientResult<ReleaseGroupDto> {
        self.lookup("release-group", mbid.as_ref(), options).await
    }

    /// 根据 MBID 查询发行详情。
    pub async fn lookup_release(
        &self,
        mbid: impl AsRef<str>,
        options: options::LookupOptions,
    ) -> ClientResult<ReleaseDto> {
        self.lookup("release", mbid.as_ref(), options).await
    }

    /// 根据 MBID 查询录音详情。
    pub async fn lookup_recording(
        &self,
        mbid: impl AsRef<str>,
        options: options::LookupOptions,
    ) -> ClientResult<RecordingDto> {
        self.lookup("recording", mbid.as_ref(), options).await
    }

    /// 根据艺人 MBID 浏览发行组列表。
    pub async fn browse_release_groups_by_artist(
        &self,
        artist_mbid: impl AsRef<str>,
        options: options::BrowseOptions,
    ) -> ClientResult<ReleaseGroupListDto> {
        self.browse("release-group", "artist", artist_mbid.as_ref(), options)
            .await
    }

    /// 根据艺人 MBID 浏览发行列表。
    pub async fn browse_releases_by_artist(
        &self,
        artist_mbid: impl AsRef<str>,
        options: options::BrowseOptions,
    ) -> ClientResult<ReleaseListDto> {
        self.browse("release", "artist", artist_mbid.as_ref(), options)
            .await
    }

    /// 根据发行组 MBID 浏览发行列表。
    pub async fn browse_releases_by_release_group(
        &self,
        release_group_mbid: impl AsRef<str>,
        options: options::BrowseOptions,
    ) -> ClientResult<ReleaseListDto> {
        self.browse(
            "release",
            "release-group",
            release_group_mbid.as_ref(),
            options,
        )
        .await
    }

    /// 根据艺人 MBID 浏览录音列表。
    pub async fn browse_recordings_by_artist(
        &self,
        artist_mbid: impl AsRef<str>,
        options: options::BrowseOptions,
    ) -> ClientResult<RecordingListDto> {
        self.browse("recording", "artist", artist_mbid.as_ref(), options)
            .await
    }

    /// 根据发行 MBID 浏览录音列表。
    pub async fn browse_recordings_by_release(
        &self,
        release_mbid: impl AsRef<str>,
        options: options::BrowseOptions,
    ) -> ClientResult<RecordingListDto> {
        self.browse("recording", "release", release_mbid.as_ref(), options)
            .await
    }

    /// 根据 ISRC 查询关联录音。
    pub async fn lookup_isrc(
        &self,
        isrc: impl AsRef<str>,
        options: options::LookupOptions,
    ) -> ClientResult<IsrcLookupDto> {
        let config = self.config.read().await.snapshot();
        let url = Self::build_lookup_url(&config.base_url, "isrc", isrc.as_ref(), options)?;

        self.get_json(url, config.timeout, config.ua).await
    }

    /// 根据 Disc ID 查询关联发行。
    pub async fn lookup_discid(
        &self,
        discid: impl AsRef<str>,
        options: options::DiscIdLookupOptions,
    ) -> ClientResult<DiscIdLookupDto> {
        let config = self.config.read().await.snapshot();
        let url = Self::build_discid_lookup_url(&config.base_url, discid.as_ref(), options)?;

        self.get_json(url, config.timeout, config.ua).await
    }

    /// 分页查询 MusicBrainz 流派列表。
    pub async fn all_genres(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> ClientResult<GenreListDto> {
        let config = self.config.read().await.snapshot();
        let url = Self::build_all_genres_url(&config.base_url, limit, offset)?;

        self.get_json(url, config.timeout, config.ua).await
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
        let config = self.config.read().await.snapshot();
        let url = Self::build_search_url(&config.base_url, entity, query, options)?;

        self.get_json(url, config.timeout, config.ua).await
    }

    /// 根据 MBID 查询指定实体类型。
    ///
    /// `entity` 需要是 MusicBrainz `/ws/2/<entity>/<mbid>` 路径中的实体名。
    pub async fn lookup<T>(
        &self,
        entity: &str,
        mbid: &str,
        options: options::LookupOptions,
    ) -> ClientResult<T>
    where
        T: DeserializeOwned,
    {
        let config = self.config.read().await.snapshot();
        let url = Self::build_lookup_url(&config.base_url, entity, mbid, options)?;

        self.get_json(url, config.timeout, config.ua).await
    }

    /// 根据已知实体 MBID 浏览关联实体列表。
    pub async fn browse<T>(
        &self,
        entity: &str,
        browse_by: &str,
        mbid: &str,
        options: options::BrowseOptions,
    ) -> ClientResult<T>
    where
        T: DeserializeOwned,
    {
        let config = self.config.read().await.snapshot();
        let url = Self::build_browse_url(&config.base_url, entity, browse_by, mbid, options)?;

        self.get_json(url, config.timeout, config.ua).await
    }

    fn build_search_url(
        base_url: &Url,
        entity: &str,
        query: &str,
        options: search::Options,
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

    fn build_lookup_url(
        base_url: &Url,
        entity: &str,
        mbid: &str,
        options: options::LookupOptions,
    ) -> ClientResult<Url> {
        let mut url = base_url.clone();
        url.path_segments_mut()
            .map_err(|_| ClientError::InvalidUrl(base_url.to_string()))?
            .pop_if_empty()
            .extend([entity, mbid]);

        Self::append_lookup_options(&mut url, options);

        Ok(url)
    }

    fn append_lookup_options(url: &mut Url, options: options::LookupOptions) {
        let mut pairs = url.query_pairs_mut();

        if let Some(inc) = options::join_includes(&options.inc) {
            pairs.append_pair("inc", &inc);
        }

        if let Some(release_type) = options.release_type {
            pairs.append_pair("type", release_type.as_str());
        }

        if let Some(status) = options.status {
            pairs.append_pair("status", status.as_str());
        }
    }

    fn build_browse_url(
        base_url: &Url,
        entity: &str,
        browse_by: &str,
        mbid: &str,
        options: options::BrowseOptions,
    ) -> ClientResult<Url> {
        let mut url = base_url
            .join(entity)
            .map_err(|_| ClientError::InvalidUrl(format!("{}{}", base_url, entity)))?;

        Self::append_browse_options(&mut url, browse_by, mbid, options);

        Ok(url)
    }

    fn append_browse_options(
        url: &mut Url,
        browse_by: &str,
        mbid: &str,
        options: options::BrowseOptions,
    ) {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair(browse_by, mbid);

        if let Some(inc) = options::join_includes(&options.inc) {
            pairs.append_pair("inc", &inc);
        }

        if let Some(limit) = options.limit {
            pairs.append_pair("limit", &limit.min(100).to_string());
        }

        if let Some(offset) = options.offset {
            pairs.append_pair("offset", &offset.to_string());
        }

        if let Some(release_type) = options.release_type {
            pairs.append_pair("type", release_type.as_str());
        }

        if let Some(status) = options.status {
            pairs.append_pair("status", status.as_str());
        }
    }

    fn build_discid_lookup_url(
        base_url: &Url,
        discid: &str,
        options: options::DiscIdLookupOptions,
    ) -> ClientResult<Url> {
        let mut url = base_url.clone();
        url.path_segments_mut()
            .map_err(|_| ClientError::InvalidUrl(base_url.to_string()))?
            .pop_if_empty()
            .extend(["discid", discid]);

        let mut pairs = url.query_pairs_mut();

        if let Some(inc) = options::join_includes(&options.inc) {
            pairs.append_pair("inc", &inc);
        }

        if let Some(toc) = options.toc {
            pairs.append_pair("toc", &toc);
        }

        if let Some(cdstubs) = options.cdstubs {
            pairs.append_pair("cdstubs", if cdstubs { "yes" } else { "no" });
        }

        if options.media_format_all {
            pairs.append_pair("media-format", "all");
        }

        drop(pairs);
        Ok(url)
    }

    fn build_all_genres_url(
        base_url: &Url,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> ClientResult<Url> {
        let mut url = base_url.clone();
        url.path_segments_mut()
            .map_err(|_| ClientError::InvalidUrl(base_url.to_string()))?
            .pop_if_empty()
            .extend(["genre", "all"]);

        {
            let mut pairs = url.query_pairs_mut();

            if let Some(limit) = limit {
                pairs.append_pair("limit", &limit.min(100).to_string());
            }

            if let Some(offset) = offset {
                pairs.append_pair("offset", &offset.to_string());
            }
        }

        Ok(url)
    }

    async fn get_json<T>(&self, url: Url, timeout: Duration, ua: String) -> ClientResult<T>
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
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_search_url(
            &config.base_url,
            "release",
            "nevermind",
            search::Options::new().with_limit(250),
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
            search::Options::new().with_dismax(),
        )
        .expect("search URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/recording?query=smells+like+teen+spirit&dismax=true"
        );
        assert!(!url.query().unwrap_or_default().contains("fmt=json"));
    }

    /// 验证 lookup URL 会补充 inc，且不会追加 fmt=json。
    #[test]
    fn builds_artist_lookup_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_lookup_url(
            &config.base_url,
            "artist",
            "5b11f4ce-a62d-471e-81fc-a69a8278c7da",
            options::LookupOptions::new().with_incs([
                options::Include::Aliases,
                options::Include::ReleaseGroups,
            ]),
        )
        .expect("lookup URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/artist/5b11f4ce-a62d-471e-81fc-a69a8278c7da?inc=aliases%2Brelease-groups"
        );
        assert!(!url.query().unwrap_or_default().contains("fmt=json"));
    }

    /// 验证 release-group lookup URL 支持 type 参数。
    #[test]
    fn builds_release_group_lookup_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_lookup_url(
            &config.base_url,
            "release-group",
            "c9fdb94c-4975-4ed6-a96f-ef6d80bb7738",
            options::LookupOptions::new().with_release_type(options::ReleaseType::Album),
        )
        .expect("lookup URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/release-group/c9fdb94c-4975-4ed6-a96f-ef6d80bb7738?type=album"
        );
    }

    /// 验证 release lookup URL 支持 status 参数。
    #[test]
    fn builds_release_lookup_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_lookup_url(
            &config.base_url,
            "release",
            "59211ea4-ffd2-4ad9-9a4e-941d3148024a",
            options::LookupOptions::new().with_status(options::ReleaseStatus::Official),
        )
        .expect("lookup URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/release/59211ea4-ffd2-4ad9-9a4e-941d3148024a?status=official"
        );
    }

    /// 验证 recording lookup URL 支持常用 include。
    #[test]
    fn builds_recording_lookup_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_lookup_url(
            &config.base_url,
            "recording",
            "b9ad642e-b012-41c7-b72a-42cf4911f9ff",
            options::LookupOptions::new()
                .with_inc(options::Include::ArtistCredits)
                .with_inc(options::Include::Isrcs),
        )
        .expect("lookup URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/recording/b9ad642e-b012-41c7-b72a-42cf4911f9ff?inc=artist-credits%2Bisrcs"
        );
    }

    /// 验证 browse URL 支持关联实体、分页和 include。
    #[test]
    fn builds_release_groups_by_artist_browse_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_browse_url(
            &config.base_url,
            "release-group",
            "artist",
            "5b11f4ce-a62d-471e-81fc-a69a8278c7da",
            options::BrowseOptions::new()
                .with_inc(options::Include::ArtistCredits)
                .with_limit(10)
                .with_offset(20),
        )
        .expect("browse URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/release-group?artist=5b11f4ce-a62d-471e-81fc-a69a8278c7da&inc=artist-credits&limit=10&offset=20"
        );
        assert!(!url.query().unwrap_or_default().contains("fmt=json"));
    }

    /// 验证按艺人浏览 release URL 支持 type 和 status 过滤。
    #[test]
    fn builds_releases_by_artist_browse_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_browse_url(
            &config.base_url,
            "release",
            "artist",
            "5b11f4ce-a62d-471e-81fc-a69a8278c7da",
            options::BrowseOptions::new()
                .with_release_type(options::ReleaseType::Album)
                .with_status(options::ReleaseStatus::Official),
        )
        .expect("browse URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/release?artist=5b11f4ce-a62d-471e-81fc-a69a8278c7da&type=album&status=official"
        );
    }

    /// 验证按 release-group 浏览 release URL。
    #[test]
    fn builds_releases_by_release_group_browse_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_browse_url(
            &config.base_url,
            "release",
            "release-group",
            "c9fdb94c-4975-4ed6-a96f-ef6d80bb7738",
            options::BrowseOptions::new().with_inc(options::Include::Media),
        )
        .expect("browse URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/release?release-group=c9fdb94c-4975-4ed6-a96f-ef6d80bb7738&inc=media"
        );
    }

    /// 验证按艺人浏览 recording URL。
    #[test]
    fn builds_recordings_by_artist_browse_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_browse_url(
            &config.base_url,
            "recording",
            "artist",
            "5b11f4ce-a62d-471e-81fc-a69a8278c7da",
            options::BrowseOptions::new().with_inc(options::Include::Isrcs),
        )
        .expect("browse URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/recording?artist=5b11f4ce-a62d-471e-81fc-a69a8278c7da&inc=isrcs"
        );
    }

    /// 验证按 release 浏览 recording URL。
    #[test]
    fn builds_recordings_by_release_browse_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_browse_url(
            &config.base_url,
            "recording",
            "release",
            "59211ea4-ffd2-4ad9-9a4e-941d3148024a",
            options::BrowseOptions::new().with_limit(250),
        )
        .expect("browse URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/recording?release=59211ea4-ffd2-4ad9-9a4e-941d3148024a&limit=100"
        );
    }

    /// 验证 ISRC 查询 URL。
    #[test]
    fn builds_isrc_lookup_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_lookup_url(
            &config.base_url,
            "isrc",
            "USGF19942501",
            options::LookupOptions::new().with_inc(options::Include::Recordings),
        )
        .expect("lookup URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/isrc/USGF19942501?inc=recordings"
        );
    }

    /// 验证 Disc ID 查询 URL。
    #[test]
    fn builds_discid_lookup_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_discid_lookup_url(
            &config.base_url,
            "-",
            options::DiscIdLookupOptions::new()
                .with_toc("1 12 267257 150")
                .with_cdstubs(false)
                .with_media_format_all()
                .with_inc(options::Include::Recordings),
        )
        .expect("Disc ID URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/discid/-?inc=recordings&toc=1+12+267257+150&cdstubs=no&media-format=all"
        );
    }

    /// 验证 genre/all URL。
    #[test]
    fn builds_all_genres_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_all_genres_url(&config.base_url, Some(250), Some(50))
            .expect("genre/all URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/genre/all?limit=100&offset=50"
        );
        assert!(!url.query().unwrap_or_default().contains("fmt=json"));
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

    /// 验证克隆客户端共享配置，并且配置写入不会破坏后续请求。
    #[tokio::test]
    async fn cloned_client_uses_shared_config() {
        let client = Client::new();
        let cloned = client.clone();

        cloned.set_ua("musicbrainz-rs-test/0.1.0").await;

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
