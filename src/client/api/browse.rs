use reqwest::Url;
use serde::de::DeserializeOwned;

use super::params;
use crate::client::Client;
use crate::client::errors::{ClientError, ClientResult};
use crate::models::{RecordingListDto, ReleaseGroupListDto, ReleaseListDto};

/// 关联列表查询相关 API 接口。
impl Client {
    /// 根据艺人 MBID 浏览发行组列表。
    pub async fn browse_release_groups_by_artist(
        &self,
        artist_mbid: impl AsRef<str>,
        options: params::BrowseOptions,
    ) -> ClientResult<ReleaseGroupListDto> {
        self.browse("release-group", "artist", artist_mbid.as_ref(), options)
            .await
    }

    /// 根据艺人 MBID 浏览发行列表。
    pub async fn browse_releases_by_artist(
        &self,
        artist_mbid: impl AsRef<str>,
        options: params::BrowseOptions,
    ) -> ClientResult<ReleaseListDto> {
        self.browse("release", "artist", artist_mbid.as_ref(), options)
            .await
    }

    /// 根据发行组 MBID 浏览发行列表。
    pub async fn browse_releases_by_release_group(
        &self,
        release_group_mbid: impl AsRef<str>,
        options: params::BrowseOptions,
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
        options: params::BrowseOptions,
    ) -> ClientResult<RecordingListDto> {
        self.browse("recording", "artist", artist_mbid.as_ref(), options)
            .await
    }

    /// 根据发行 MBID 浏览录音列表。
    pub async fn browse_recordings_by_release(
        &self,
        release_mbid: impl AsRef<str>,
        options: params::BrowseOptions,
    ) -> ClientResult<RecordingListDto> {
        self.browse("recording", "release", release_mbid.as_ref(), options)
            .await
    }

    /// 根据已知实体 MBID 浏览关联实体列表。
    pub async fn browse<T>(
        &self,
        entity: &str,
        browse_by: &str,
        mbid: &str,
        options: params::BrowseOptions,
    ) -> ClientResult<T>
    where
        T: DeserializeOwned,
    {
        let config = self.config.read().await.snapshot();
        let url = Self::build_browse_url(&config.base_url, entity, browse_by, mbid, options)?;

        self.request(url, config.timeout, config.ua).await
    }

    fn build_browse_url(
        base_url: &Url,
        entity: &str,
        browse_by: &str,
        mbid: &str,
        options: params::BrowseOptions,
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
        options: params::BrowseOptions,
    ) {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair(browse_by, mbid);

        if let Some(inc) = params::join_includes(&options.inc) {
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
}

#[cfg(test)]
mod tests {
    use super::*;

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
            params::BrowseOptions::new()
                .with_inc(params::Include::ArtistCredits)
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
            params::BrowseOptions::new()
                .with_release_type(params::ReleaseType::Album)
                .with_status(params::ReleaseStatus::Official),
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
            params::BrowseOptions::new().with_inc(params::Include::Media),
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
            params::BrowseOptions::new().with_inc(params::Include::Isrcs),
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
            params::BrowseOptions::new().with_limit(250),
        )
        .expect("browse URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/recording?release=59211ea4-ffd2-4ad9-9a4e-941d3148024a&limit=100"
        );
    }
}
