use serde::{Deserialize, Serialize};

use super::common::*;
use super::relations::RelationDto;

/// 地区实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AreaDto {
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
    pub aliases: Vec<AliasDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub rating: Option<RatingDto>,
    pub relations: Vec<RelationDto>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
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
pub struct ArtistDto {
    pub id: Option<Mbid>,
    pub score: Option<u32>,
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
    pub aliases: Vec<AliasDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub rating: Option<RatingDto>,
    pub area: Option<Box<AreaDto>>,
    #[serde(rename = "begin-area")]
    pub begin_area: Option<Box<AreaDto>>,
    #[serde(rename = "end-area")]
    pub end_area: Option<Box<AreaDto>>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
    pub relations: Vec<RelationDto>,
    pub recordings: Vec<RecordingDto>,
    pub releases: Vec<ReleaseDto>,
    #[serde(rename = "release-groups")]
    pub release_groups: Vec<ReleaseGroupDto>,
    pub works: Vec<WorkDto>,
}

/// 演出或活动实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EventDto {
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
    pub aliases: Vec<AliasDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub rating: Option<RatingDto>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
    pub relations: Vec<RelationDto>,
}

/// 流派实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GenreDto {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    pub disambiguation: Option<String>,
}

/// 乐器实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct InstrumentDto {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub instrument_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub description: Option<String>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<AliasDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub relations: Vec<RelationDto>,
}

/// 厂牌实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LabelDto {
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
    pub aliases: Vec<AliasDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub rating: Option<RatingDto>,
    pub area: Option<Box<AreaDto>>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
    pub relations: Vec<RelationDto>,
    pub releases: Vec<ReleaseDto>,
}

/// 地点实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PlaceDto {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    pub address: Option<String>,
    #[serde(rename = "type")]
    pub place_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<AliasDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub rating: Option<RatingDto>,
    pub area: Option<Box<AreaDto>>,
    pub coordinates: Option<CoordinatesDto>,
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
    pub relations: Vec<RelationDto>,
}

/// 录音实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RecordingDto {
    pub id: Option<Mbid>,
    pub score: Option<u32>,
    pub title: Option<String>,
    pub length: Option<u32>,
    pub video: Option<bool>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCreditDto>,
    pub isrcs: Vec<String>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub rating: Option<RatingDto>,
    pub relations: Vec<RelationDto>,
    pub releases: Vec<ReleaseDto>,
}

/// 发行实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReleaseDto {
    pub id: Option<Mbid>,
    pub score: Option<u32>,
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
    pub artist_credit: Vec<ArtistCreditDto>,
    #[serde(rename = "label-info")]
    pub labels: Vec<LabelInfoDto>,
    pub media: Vec<MediumDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub rating: Option<RatingDto>,
    pub relations: Vec<RelationDto>,
    #[serde(rename = "release-group")]
    pub release_group: Option<Box<ReleaseGroupDto>>,
    #[serde(rename = "text-representation")]
    pub text_representation: Option<TextRepresentationDto>,
    #[serde(rename = "packaging")]
    pub packaging: Option<String>,
    #[serde(rename = "packaging-id")]
    pub packaging_id: Option<Mbid>,
}

/// 发行组实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReleaseGroupDto {
    pub id: Option<Mbid>,
    pub score: Option<u32>,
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
    pub artist_credit: Vec<ArtistCreditDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub rating: Option<RatingDto>,
    pub relations: Vec<RelationDto>,
    pub releases: Vec<ReleaseDto>,
}

/// 系列实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SeriesDto {
    pub id: Option<Mbid>,
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub series_type: Option<String>,
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    pub disambiguation: Option<String>,
    pub annotation: Option<String>,
    pub aliases: Vec<AliasDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub relations: Vec<RelationDto>,
}

/// 作品实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WorkDto {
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
    pub aliases: Vec<AliasDto>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
    pub rating: Option<RatingDto>,
    pub relations: Vec<RelationDto>,
}

/// URL 实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct UrlDto {
    pub id: Option<Mbid>,
    pub resource: Option<String>,
    pub relations: Vec<RelationDto>,
}

/// 收藏集实体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CollectionDto {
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
pub struct ArtistCreditDto {
    /// 展示名。
    pub name: Option<String>,
    /// 连接词，例如 `&` 或 ` feat. `。
    pub joinphrase: Option<String>,
    /// 对应艺人。
    pub artist: Option<Box<ArtistDto>>,
}

/// 厂牌与发行号信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LabelInfoDto {
    pub label: Option<Box<LabelDto>>,
    #[serde(rename = "catalog-number")]
    pub catalog_number: Option<String>,
}

/// 发行的媒介信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MediumDto {
    pub title: Option<String>,
    pub position: Option<u32>,
    pub format: Option<String>,
    #[serde(rename = "format-id")]
    pub format_id: Option<Mbid>,
    #[serde(rename = "track-count")]
    pub track_count: Option<u32>,
    #[serde(rename = "track-offset")]
    pub track_offset: Option<u32>,
    pub tracks: Vec<TrackDto>,
    pub discs: Vec<DiscDto>,
}

/// 曲目信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TrackDto {
    pub id: Option<Mbid>,
    pub title: Option<String>,
    pub number: Option<String>,
    pub position: Option<u32>,
    pub length: Option<u32>,
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCreditDto>,
    pub recording: Option<Box<RecordingDto>>,
}

/// 光盘 ID 信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DiscDto {
    pub id: Option<String>,
    pub sectors: Option<u32>,
    pub offsets: Vec<u32>,
    #[serde(rename = "offset-count")]
    pub offset_count: Option<u32>,
}

/// CD stub 信息。
///
/// 这是 Disc ID 查询中可能返回的非核心实体，用于表示尚未匹配到正式 release 的光盘草稿信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CdStubDto {
    pub id: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub barcode: Option<String>,
    pub comment: Option<String>,
    pub tracks: Vec<CdStubTrackDto>,
}

/// CD stub 曲目。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CdStubTrackDto {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub length: Option<u32>,
}

/// 发行文本表示。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TextRepresentationDto {
    pub language: Option<String>,
    pub script: Option<String>,
}
