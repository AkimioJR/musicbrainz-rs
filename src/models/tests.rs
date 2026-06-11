use super::*;

#[test]
/// 验证 artist lookup 常见字段、生命周期、别名、评分和 URL 关系可以反序列化。
fn deserializes_artist_lookup_common_fields() {
    let json = r#"
    {
      "id": "5b11f4ce-a62d-471e-81fc-a69a8278c7da",
      "name": "Nirvana",
      "sort-name": "Nirvana",
      "type": "Group",
      "type-id": "e431f5f6-b5d2-343d-8b36-72607fffb74b",
      "country": "US",
      "disambiguation": "90s US grunge band",
      "life-span": { "begin": "1988-01", "end": "1994-04-05", "ended": true },
      "begin-area": {
        "id": "a640b45c-c173-49b1-8030-973603e895b5",
        "name": "Aberdeen"
      },
      "aliases": [
        { "name": "Nirvana US", "sort-name": "Nirvana US", "locale": "en" }
      ],
      "genres": [{ "name": "grunge", "count": 9 }],
      "tags": [{ "name": "rock", "count": 12 }],
      "rating": { "value": 4.65, "votes-count": 35 },
      "relations": [
        {
          "type": "official homepage",
          "target-type": "url",
          "direction": "forward",
          "url": {
            "id": "46d8f693-52e4-4d03-936f-7ca8459019a7",
            "resource": "https://www.nirvana.com/"
          }
        }
      ]
    }
    "#;

    let artist: ArtistDto = serde_json::from_str(json).expect("artist JSON 应能反序列化");

    assert_eq!(artist.name.as_deref(), Some("Nirvana"));
    assert_eq!(artist.sort_name.as_deref(), Some("Nirvana"));
    assert_eq!(
        artist.life_span.as_ref().and_then(|span| span.ended),
        Some(true)
    );
    assert_eq!(
        artist
            .begin_area
            .as_ref()
            .and_then(|area| area.name.as_deref()),
        Some("Aberdeen")
    );
    assert_eq!(artist.aliases[0].name.as_deref(), Some("Nirvana US"));
    assert_eq!(
        artist.rating.as_ref().and_then(|rating| rating.votes_count),
        Some(35)
    );
    assert_eq!(
        artist.relations[0]
            .url
            .as_ref()
            .and_then(|url| url.resource.as_deref()),
        Some("https://www.nirvana.com/")
    );
}

#[test]
/// 验证 release lookup 的 artist credit、label-info、release group、media、track 和 recording 层级结构可以反序列化。
fn deserializes_release_lookup_nested_structure() {
    let json = r#"
    {
      "id": "59211ea4-ffd2-4ad9-9a4e-941d3148024a",
      "title": "Nevermind",
      "status": "Official",
      "date": "1991-09-24",
      "country": "US",
      "barcode": "720642442524",
      "artist-credit": [
        {
          "name": "Nirvana",
          "artist": {
            "id": "5b11f4ce-a62d-471e-81fc-a69a8278c7da",
            "name": "Nirvana",
            "sort-name": "Nirvana"
          }
        }
      ],
      "label-info": [
        {
          "catalog-number": "DGCD-24425",
          "label": {
            "id": "46f0f4cd-8aab-4b33-b698-f459faf64190",
            "name": "DGC"
          }
        }
      ],
      "release-group": {
        "id": "c9fdb94c-4975-4ed6-a96f-ef6d80bb7738",
        "title": "Nevermind",
        "primary-type": "Album",
        "secondary-types": ["Remix"]
      },
      "media": [
        {
          "position": 1,
          "format": "CD",
          "track-count": 1,
          "discs": [
            { "id": "abc", "sectors": 12345, "offset-count": 1, "offsets": [150] }
          ],
          "tracks": [
            {
              "id": "track-id",
              "number": "1",
              "title": "Smells Like Teen Spirit",
              "length": 301000,
              "recording": {
                "id": "b9ad642e-b012-41c7-b72a-42cf4911f9ff",
                "title": "Smells Like Teen Spirit",
                "isrcs": ["USGF19942501"]
              }
            }
          ]
        }
      ]
    }
    "#;

    let release: ReleaseDto = serde_json::from_str(json).expect("release JSON 应能反序列化");

    assert_eq!(release.title.as_deref(), Some("Nevermind"));
    assert_eq!(
        release.labels[0].catalog_number.as_deref(),
        Some("DGCD-24425")
    );
    assert_eq!(release.media[0].track_count, Some(1));
    assert_eq!(
        release.media[0].tracks[0]
            .recording
            .as_ref()
            .and_then(|r| r.title.as_deref()),
        Some("Smells Like Teen Spirit")
    );
    assert_eq!(
        release
            .release_group
            .as_ref()
            .and_then(|group| group.primary_type.as_deref()),
        Some("Album")
    );
}

#[test]
/// 验证核心搜索响应补充字段可以反序列化。
fn deserializes_core_search_extra_fields() {
    let artist: ArtistDto =
        serde_json::from_str(r#"{ "id": "artist-id", "name": "Nirvana", "score": 100 }"#)
            .expect("artist search JSON 应能反序列化");
    let release_group: ReleaseGroupDto =
        serde_json::from_str(r#"{ "id": "release-group-id", "title": "Nevermind", "score": 98 }"#)
            .expect("release-group search JSON 应能反序列化");
    let release: ReleaseDto =
        serde_json::from_str(r#"{ "id": "release-id", "title": "Nevermind", "score": 97 }"#)
            .expect("release search JSON 应能反序列化");
    let recording: RecordingDto = serde_json::from_str(
        r#"{ "id": "recording-id", "title": "Smells Like Teen Spirit", "score": 96, "video": false }"#,
    )
    .expect("recording search JSON 应能反序列化");

    assert_eq!(artist.score, Some(100));
    assert_eq!(release_group.score, Some(98));
    assert_eq!(release.score, Some(97));
    assert_eq!(recording.score, Some(96));
    assert_eq!(recording.video, Some(false));
}

#[test]
/// 验证 release media、track 和 recording 的嵌套结构可以反序列化。
fn deserializes_release_track_recording_nesting() {
    let json = r#"
    {
      "id": "release-id",
      "title": "Nevermind",
      "media": [
        {
          "position": 1,
          "tracks": [
            {
              "id": "track-id",
              "title": "Smells Like Teen Spirit",
              "recording": {
                "id": "recording-id",
                "title": "Smells Like Teen Spirit",
                "artist-credit": [
                  {
                    "name": "Nirvana",
                    "artist": { "id": "artist-id", "name": "Nirvana" }
                  }
                ]
              }
            }
          ]
        }
      ]
    }
    "#;

    let release: ReleaseDto = serde_json::from_str(json).expect("release JSON 应能反序列化");

    assert_eq!(
        release.media[0].tracks[0]
            .recording
            .as_ref()
            .and_then(|recording| recording.artist_credit[0].artist.as_ref())
            .and_then(|artist| artist.name.as_deref()),
        Some("Nirvana")
    );
}

#[test]
/// 验证 browse 响应中的实体专属分页字段，例如 `release-count` 和 `release-offset`。
fn deserializes_browse_list_response() {
    let json = r#"
    {
      "release-count": 2,
      "release-offset": 12,
      "releases": [
        { "id": "release-1", "title": "A" },
        { "id": "release-2", "title": "B" }
      ]
    }
    "#;

    let response: ReleaseListDto =
        serde_json::from_str(json).expect("release browse JSON 应能反序列化");

    assert_eq!(response.count, Some(2));
    assert_eq!(response.offset, Some(12));
    assert_eq!(response.items.len(), 2);
}

#[test]
/// 验证 area 的 ISO 代码字段使用 MusicBrainz JSON 中的短横线字段名。
fn deserializes_area_iso_codes() {
    let json = r#"
    {
      "id": "45f07934-675a-46d6-a577-6f8637a411b1",
      "name": "United States",
      "type": "Country",
      "iso-3166-1-codes": ["US"]
    }
    "#;

    let area: AreaDto = serde_json::from_str(json).expect("area JSON 应能反序列化");

    assert_eq!(area.iso_3166_1_codes, vec!["US"]);
}

#[tokio::test]
/// 请求 MusicBrainz 官方 example 地址，避免官方响应模型变化后本地模型没有及时更新。
async fn official_example_requests_still_deserialize() {
    type ExampleAssert = fn(&str);

    let examples: &[(&str, ExampleAssert)] = &[
        (
            "https://musicbrainz.org/ws/2/area/45f07934-675a-46d6-a577-6f8637a411b1?inc=aliases&fmt=json",
            |body| {
                let _: AreaDto = serde_json::from_str(body).expect("area example 应能反序列化");
            },
        ),
        (
            "https://musicbrainz.org/ws/2/artist/5b11f4ce-a62d-471e-81fc-a69a8278c7da?inc=aliases&fmt=json",
            |body| {
                let _: ArtistDto = serde_json::from_str(body).expect("artist example 应能反序列化");
            },
        ),
        (
            "https://musicbrainz.org/ws/2/recording/b9ad642e-b012-41c7-b72a-42cf4911f9ff?inc=artist-credits+isrcs+releases&fmt=json",
            |body| {
                let _: RecordingDto =
                    serde_json::from_str(body).expect("recording example 应能反序列化");
            },
        ),
        (
            "https://musicbrainz.org/ws/2/release/59211ea4-ffd2-4ad9-9a4e-941d3148024a?inc=artist-credits+labels+discids+recordings&fmt=json",
            |body| {
                let _: ReleaseDto =
                    serde_json::from_str(body).expect("release example 应能反序列化");
            },
        ),
        (
            "https://musicbrainz.org/ws/2/release?label=47e718e1-7ee4-460c-b1cc-1192a841c6e5&offset=12&limit=2&fmt=json",
            |body| {
                let _: ReleaseListDto =
                    serde_json::from_str(body).expect("release browse example 应能反序列化");
            },
        ),
    ];

    for (url, assert_json) in examples {
        let body = fetch_example(url).await;
        assert_json(&body);
    }
}

async fn fetch_example(url: &str) -> String {
    let client = reqwest::Client::builder()
        .user_agent(crate::client::DEFAULT_UA)
        .build()
        .expect("reqwest client 应能创建");

    client
        .get(url)
        .send()
        .await
        .and_then(|response| response.error_for_status())
        .unwrap_or_else(|error| panic!("请求 MusicBrainz example 失败：{url}\n{error}"))
        .text()
        .await
        .expect("MusicBrainz example 响应应为 UTF-8 文本")
}
