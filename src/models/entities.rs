use serde::{Deserialize, Serialize};

use super::common::*;
use super::relations::Relation;

/// 地区实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Area {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    #[serde(rename = "sort-name")]
    pub sort_name: Option<String>,
    #[serde(rename = "type")]
    pub area_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<Alias>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub rating: Option<Rating>,
    pub relations: Vec<Relation>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpan>,
    #[serde(rename = "iso-3166-1-codes")]
    pub iso_3166_1_codes: Vec<String>,
    #[serde(rename = "iso-3166-2-codes")]
    pub iso_3166_2_codes: Vec<String>,
    #[serde(rename = "iso-3166-3-codes")]
    pub iso_3166_3_codes: Vec<String>,
}

/// 艺人实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Artist {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    #[serde(rename = "sort-name")]
    pub sort_name: Option<String>,
    pub country: Option<String>,
    #[serde(rename = "type")]
    pub artist_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub gender: Option<String>,
    #[serde(rename = "gender-id")]
    pub gender_id: Option<Mbid>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<Alias>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub rating: Option<Rating>,
    pub area: Option<Box<Area>>,
    #[serde(rename = "begin-area")]
    pub begin_area: Option<Box<Area>>,
    #[serde(rename = "end-area")]
    pub end_area: Option<Box<Area>>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpan>,
    pub relations: Vec<Relation>,
    pub recordings: Vec<Recording>,
    pub releases: Vec<Release>,
    #[serde(rename = "release-groups")]
    pub release_groups: Vec<ReleaseGroup>,
    pub works: Vec<Work>,
}

/// 演出或活动实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Event {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub event_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub time: Option<String>,
    pub cancelled: Option<bool>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<Alias>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub rating: Option<Rating>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpan>,
    pub relations: Vec<Relation>,
}

/// 流派实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Genre {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    pub disambiguation: Option<String>,
}

/// 乐器实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Instrument {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub instrument_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub description: Option<String>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<Alias>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub relations: Vec<Relation>,
}

/// 厂牌实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Label {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    #[serde(rename = "sort-name")]
    pub sort_name: Option<String>,
    pub country: Option<String>,
    pub code: Option<i32>,
    #[serde(rename = "type")]
    pub label_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<Alias>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub rating: Option<Rating>,
    pub area: Option<Box<Area>>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpan>,
    pub relations: Vec<Relation>,
    pub releases: Vec<Release>,
}

/// 地点实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Place {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    pub address: Option<String>,
    #[serde(rename = "type")]
    pub place_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<Alias>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub rating: Option<Rating>,
    pub area: Option<Box<Area>>,
    pub coordinates: Option<Coordinates>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpan>,
    pub relations: Vec<Relation>,
}

/// 录音实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Recording {
    pub id: Option<Mbid>,
    pub title: Option<String>,
    pub length: Option<u32>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCredit>,
    pub isrcs: Vec<String>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub rating: Option<Rating>,
    pub relations: Vec<Relation>,
    pub releases: Vec<Release>,
}

/// 发行实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Release {
    pub id: Option<Mbid>,
    pub title: Option<String>,
    pub status: Option<String>,
    #[serde(rename = "status-id")]
    pub status_id: Option<Mbid>,
    pub date: Option<PartialDate>,
    pub country: Option<String>,
    pub barcode: Option<String>,
    pub quality: Option<String>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCredit>,
    #[serde(rename = "label-info")]
    pub labels: Vec<LabelInfo>,
    pub media: Vec<Medium>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub rating: Option<Rating>,
    pub relations: Vec<Relation>,
    #[serde(rename = "release-group")]
    pub release_group: Option<Box<ReleaseGroup>>,
    #[serde(rename = "text-representation")]
    pub text_representation: Option<TextRepresentation>,
    #[serde(rename = "packaging")]
    pub packaging: Option<String>,
    #[serde(rename = "packaging-id")]
    pub packaging_id: Option<Mbid>,
}

/// 发行组实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReleaseGroup {
    pub id: Option<Mbid>,
    pub title: Option<String>,
    #[serde(rename = "primary-type")]
    pub primary_type: Option<String>,
    #[serde(rename = "primary-type-id")]
    pub primary_type_id: Option<Mbid>,
    #[serde(rename = "secondary-types")]
    pub secondary_types: Vec<String>,
    #[serde(rename = "secondary-type-ids")]
    pub secondary_type_ids: Vec<Mbid>,
    #[serde(rename = "first-release-date")]
    pub first_release_date: Option<PartialDate>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCredit>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub rating: Option<Rating>,
    pub relations: Vec<Relation>,
    pub releases: Vec<Release>,
}

/// 系列实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Series {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub series_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<Alias>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub relations: Vec<Relation>,
}

/// 作品实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Work {
    pub id: Option<Mbid>,
    pub title: Option<String>,
    pub language: Option<String>,
    pub languages: Vec<String>,
    pub iswcs: Vec<String>,
    #[serde(rename = "type")]
    pub work_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<Alias>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
    pub rating: Option<Rating>,
    pub relations: Vec<Relation>,
}

/// URL 实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Url {
    pub id: Option<Mbid>,
    pub resource: Option<String>,
    pub relations: Vec<Relation>,
}

/// 收藏集实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Collection {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub collection_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    #[serde(rename = "entity-type")]
    pub entity_type: Option<String>,
    pub editor: Option<String>,
}

/// Artist credit 的单个片段。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ArtistCredit {
    /// 展示名。
    pub name: Option<String>,
    /// 连接词，例如 `&` 或 ` feat. `。
    pub joinphrase: Option<String>,
    /// 对应艺人。
    pub artist: Option<Box<Artist>>,
}

/// 厂牌与发行号信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LabelInfo {
    pub label: Option<Box<Label>>,
    #[serde(rename = "catalog-number")]
    pub catalog_number: Option<String>,
}

/// 发行的媒介信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Medium {
    pub title: Option<String>,
    pub position: Option<u32>,
    pub format: Option<String>,
    #[serde(rename = "format-id")]
    pub format_id: Option<Mbid>,
    #[serde(rename = "track-count")]
    pub track_count: Option<u32>,
    #[serde(rename = "track-offset")]
    pub track_offset: Option<u32>,
    pub tracks: Vec<Track>,
    pub discs: Vec<Disc>,
}

/// 曲目信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Track {
    pub id: Option<Mbid>,
    pub title: Option<String>,
    pub number: Option<String>,
    pub position: Option<u32>,
    pub length: Option<u32>,
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCredit>,
    pub recording: Option<Box<Recording>>,
}

/// 光盘 ID 信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Disc {
    pub id: Option<String>,
    pub sectors: Option<u32>,
    pub offsets: Vec<u32>,
    #[serde(rename = "offset-count")]
    pub offset_count: Option<u32>,
}

/// 发行文本表示。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TextRepresentation {
    pub language: Option<String>,
    pub script: Option<String>,
}
