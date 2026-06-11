use reqwest::Url;
use serde::de::DeserializeOwned;

use super::params;
use crate::client::Client;
use crate::client::errors::{ClientError, ClientResult};
use crate::models::{ArtistDto, RecordingDto, ReleaseDto, ReleaseGroupDto};

/// 详情查询相关 API 接口。
impl Client {
    /// 根据 MBID 查询艺人详情。
    pub async fn lookup_artist(
        &self,
        mbid: impl AsRef<str>,
        options: params::LookupOptions,
    ) -> ClientResult<ArtistDto> {
        self.lookup("artist", mbid.as_ref(), options).await
    }

    /// 根据 MBID 查询发行组详情。
    pub async fn lookup_release_group(
        &self,
        mbid: impl AsRef<str>,
        options: params::LookupOptions,
    ) -> ClientResult<ReleaseGroupDto> {
        self.lookup("release-group", mbid.as_ref(), options).await
    }

    /// 根据 MBID 查询发行详情。
    pub async fn lookup_release(
        &self,
        mbid: impl AsRef<str>,
        options: params::LookupOptions,
    ) -> ClientResult<ReleaseDto> {
        self.lookup("release", mbid.as_ref(), options).await
    }

    /// 根据 MBID 查询录音详情。
    pub async fn lookup_recording(
        &self,
        mbid: impl AsRef<str>,
        options: params::LookupOptions,
    ) -> ClientResult<RecordingDto> {
        self.lookup("recording", mbid.as_ref(), options).await
    }

    /// 根据 MBID 查询指定实体类型。
    ///
    /// `entity` 需要是 MusicBrainz `/ws/2/<entity>/<mbid>` 路径中的实体名。
    pub async fn lookup<T>(
        &self,
        entity: &str,
        mbid: &str,
        options: params::LookupOptions,
    ) -> ClientResult<T>
    where
        T: DeserializeOwned,
    {
        let config = self.config.read().await.snapshot();
        let url = Self::build_lookup_url(&config.base_url, entity, mbid, options)?;

        self.request(url, config.timeout, config.ua).await
    }

    pub(super) fn build_lookup_url(
        base_url: &Url,
        entity: &str,
        mbid: &str,
        options: params::LookupOptions,
    ) -> ClientResult<Url> {
        let mut url = base_url.clone();
        url.path_segments_mut()
            .map_err(|_| ClientError::InvalidUrl(base_url.to_string()))?
            .pop_if_empty()
            .extend([entity, mbid]);

        Self::append_lookup_options(&mut url, options);

        Ok(url)
    }

    fn append_lookup_options(url: &mut Url, options: params::LookupOptions) {
        let mut pairs = url.query_pairs_mut();

        if let Some(inc) = params::join_includes(&options.inc) {
            pairs.append_pair("inc", &inc);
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

    /// 验证 lookup URL 会补充 inc，且不会追加 fmt=json。
    #[test]
    fn builds_artist_lookup_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_lookup_url(
            &config.base_url,
            "artist",
            "5b11f4ce-a62d-471e-81fc-a69a8278c7da",
            params::LookupOptions::new()
                .with_incs([params::Include::Aliases, params::Include::ReleaseGroups]),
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
            params::LookupOptions::new().with_release_type(params::ReleaseType::Album),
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
            params::LookupOptions::new().with_status(params::ReleaseStatus::Official),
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
            params::LookupOptions::new()
                .with_inc(params::Include::ArtistCredits)
                .with_inc(params::Include::Isrcs),
        )
        .expect("lookup URL should be created");

        assert_eq!(
            url.as_str(),
            "https://musicbrainz.org/ws/2/recording/b9ad642e-b012-41c7-b72a-42cf4911f9ff?inc=artist-credits%2Bisrcs"
        );
    }
}
