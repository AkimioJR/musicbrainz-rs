use reqwest::Url;

use super::params;
use crate::client::Client;
use crate::client::errors::{ClientError, ClientResult};
use crate::models::{DiscIdLookupDto, GenreListDto, IsrcLookupDto};

/// 特殊查询 API 接口。
impl Client {
    /// 根据 ISRC 查询关联录音。
    pub async fn lookup_isrc(
        &self,
        isrc: impl AsRef<str>,
        options: params::LookupOptions,
    ) -> ClientResult<IsrcLookupDto> {
        let config = self.config.read().await.snapshot();
        let url = Self::build_lookup_url(&config.base_url, "isrc", isrc.as_ref(), options)?;

        self.request(url, config.timeout, config.ua).await
    }

    /// 根据 Disc ID 查询关联发行。
    pub async fn lookup_discid(
        &self,
        discid: impl AsRef<str>,
        options: params::DiscIdLookupOptions,
    ) -> ClientResult<DiscIdLookupDto> {
        let config = self.config.read().await.snapshot();
        let url = Self::build_discid_lookup_url(&config.base_url, discid.as_ref(), options)?;

        self.request(url, config.timeout, config.ua).await
    }

    /// 分页查询 MusicBrainz 流派列表。
    pub async fn all_genres(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> ClientResult<GenreListDto> {
        let config = self.config.read().await.snapshot();
        let url = Self::build_all_genres_url(&config.base_url, limit, offset)?;

        self.request(url, config.timeout, config.ua).await
    }

    fn build_discid_lookup_url(
        base_url: &Url,
        discid: &str,
        options: params::DiscIdLookupOptions,
    ) -> ClientResult<Url> {
        let mut url = base_url.clone();
        url.path_segments_mut()
            .map_err(|_| ClientError::InvalidUrl(base_url.to_string()))?
            .pop_if_empty()
            .extend(["discid", discid]);

        let mut pairs = url.query_pairs_mut();

        if let Some(inc) = params::join_includes(&options.inc) {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证 ISRC 查询 URL。
    #[test]
    fn builds_isrc_lookup_url() {
        let client = Client::new();
        let config = client.config.blocking_read().snapshot();

        let url = Client::build_lookup_url(
            &config.base_url,
            "isrc",
            "USGF19942501",
            params::LookupOptions::new().with_inc(params::Include::Recordings),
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
            params::DiscIdLookupOptions::new()
                .with_toc("1 12 267257 150")
                .with_cdstubs(false)
                .with_media_format_all()
                .with_inc(params::Include::Recordings),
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
}
