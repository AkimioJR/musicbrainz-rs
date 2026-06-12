use serde::{Deserialize, Serialize};

use super::common::*;
use super::relations::RelationDto;

/// 地区实体（area DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AreaDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 地区名称。
    pub name: Option<String>,
    /// 用于排序的名称。
    #[serde(rename = "sort-name")]
    pub sort_name: Option<String>,
    /// 地区类型，例如 country、city、subdivision。
    #[serde(rename = "type")]
    pub area_type: Option<String>,
    /// 地区类型的 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// 别名列表，通常需要 `inc=aliases`。
    pub aliases: Vec<AliasDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 用户评分，通常需要 `inc=ratings`。
    pub rating: Option<RatingDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
    /// 生命周期或存在时间范围。
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
    /// ISO 3166-1 国家/地区代码。
    #[serde(rename = "iso-3166-1-codes")]
    pub iso_3166_1_codes: Vec<String>,
    /// ISO 3166-2 行政区划代码。
    #[serde(rename = "iso-3166-2-codes")]
    pub iso_3166_2_codes: Vec<String>,
    /// ISO 3166-3 历史国家/地区代码。
    #[serde(rename = "iso-3166-3-codes")]
    pub iso_3166_3_codes: Vec<String>,
}

/// 艺人实体（artist DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ArtistDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 搜索结果相关度分数，仅搜索接口返回。
    pub score: Option<u32>,
    /// 艺人展示名。
    pub name: Option<String>,
    /// 用于排序的名称。
    #[serde(rename = "sort-name")]
    pub sort_name: Option<String>,
    /// ISO 3166-1 国家/地区代码。
    pub country: Option<String>,
    /// 艺人类型，例如 person、group、orchestra。
    #[serde(rename = "type")]
    pub artist_type: Option<String>,
    /// 艺人类型的 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 性别文本。
    pub gender: Option<String>,
    /// 性别类型的 MBID。
    #[serde(rename = "gender-id")]
    pub gender_id: Option<Mbid>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// 别名列表，通常需要 `inc=aliases`。
    pub aliases: Vec<AliasDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 用户评分，通常需要 `inc=ratings`。
    pub rating: Option<RatingDto>,
    /// 关联地区。
    pub area: Option<Box<AreaDto>>,
    /// 出生、成立或活动开始地区。
    #[serde(rename = "begin-area")]
    pub begin_area: Option<Box<AreaDto>>,
    /// 去世、解散或活动结束地区。
    #[serde(rename = "end-area")]
    pub end_area: Option<Box<AreaDto>>,
    /// 生命周期或活动时间范围。
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
    /// 关联录音列表，通常需要 `inc=recordings` 或 browse 返回。
    pub recordings: Vec<RecordingDto>,
    /// 关联发行列表，通常需要 `inc=releases` 或 browse 返回。
    pub releases: Vec<ReleaseDto>,
    /// 关联发行组列表，通常需要 `inc=release-groups` 或 browse 返回。
    #[serde(rename = "release-groups")]
    pub release_groups: Vec<ReleaseGroupDto>,
    /// 关联作品列表，通常需要 `inc=works` 或关系 include。
    pub works: Vec<WorkDto>,
}

/// 演出或活动实体（event DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EventDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 活动名称。
    pub name: Option<String>,
    /// 活动类型，例如 concert、festival。
    #[serde(rename = "type")]
    pub event_type: Option<String>,
    /// 活动类型的 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 活动开始时间或展示时间。
    pub time: Option<String>,
    /// 活动是否已取消。
    pub cancelled: Option<bool>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// 别名列表，通常需要 `inc=aliases`。
    pub aliases: Vec<AliasDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 用户评分，通常需要 `inc=ratings`。
    pub rating: Option<RatingDto>,
    /// 活动日期范围。
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
}

/// 流派实体（genre DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GenreDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 流派名称。
    pub name: Option<String>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
}

/// 乐器实体（instrument DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct InstrumentDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 乐器名称。
    pub name: Option<String>,
    /// 乐器类型，例如 string instrument、percussion instrument。
    #[serde(rename = "type")]
    pub instrument_type: Option<String>,
    /// 乐器类型的 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 乐器描述。
    pub description: Option<String>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// 别名列表，通常需要 `inc=aliases`。
    pub aliases: Vec<AliasDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
}

/// 厂牌实体（label DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LabelDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 厂牌名称。
    pub name: Option<String>,
    /// 用于排序的名称。
    #[serde(rename = "sort-name")]
    pub sort_name: Option<String>,
    /// ISO 3166-1 国家/地区代码。
    pub country: Option<String>,
    /// 厂牌代码（label code，常见于欧洲厂牌）。
    pub code: Option<i32>,
    /// 厂牌类型，例如 original production、bootleg production。
    #[serde(rename = "type")]
    pub label_type: Option<String>,
    /// 厂牌类型的 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// 别名列表，通常需要 `inc=aliases`。
    pub aliases: Vec<AliasDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 用户评分，通常需要 `inc=ratings`。
    pub rating: Option<RatingDto>,
    /// 关联地区。
    pub area: Option<Box<AreaDto>>,
    /// 厂牌存在时间范围。
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
    /// 关联发行列表，通常需要 `inc=releases` 或 browse 返回。
    pub releases: Vec<ReleaseDto>,
}

/// 地点实体（place DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PlaceDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 地点名称。
    pub name: Option<String>,
    /// 街道地址或文字地址。
    pub address: Option<String>,
    /// 地点类型，例如 venue、studio。
    #[serde(rename = "type")]
    pub place_type: Option<String>,
    /// 地点类型的 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// 别名列表，通常需要 `inc=aliases`。
    pub aliases: Vec<AliasDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 用户评分，通常需要 `inc=ratings`。
    pub rating: Option<RatingDto>,
    /// 所在地区。
    pub area: Option<Box<AreaDto>>,
    /// 经纬度坐标。
    pub coordinates: Option<CoordinatesDto>,
    /// 地点存在时间范围。
    #[serde(rename = "life-span")]
    pub life_span: Option<LifeSpanDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
}

/// 录音实体（recording DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RecordingDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 搜索结果相关度分数，仅搜索接口返回。
    pub score: Option<u32>,
    /// 录音标题。
    pub title: Option<String>,
    /// 录音长度，单位为毫秒。
    pub length: Option<u32>,
    /// 是否为视频录音。
    pub video: Option<bool>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// Artist credit（展示用艺人署名）列表。
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCreditDto>,
    /// ISRC（International Standard Recording Code，国际标准录音编码）列表。
    pub isrcs: Vec<String>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 用户评分，通常需要 `inc=ratings`。
    pub rating: Option<RatingDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
    /// 包含该录音的发行列表，通常需要 `inc=releases` 或 browse 返回。
    pub releases: Vec<ReleaseDto>,
}

/// 发行实体（release DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReleaseDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 搜索结果相关度分数，仅搜索接口返回。
    pub score: Option<u32>,
    /// 发行标题。
    pub title: Option<String>,
    /// 发行状态，例如 Official、Bootleg。
    pub status: Option<String>,
    /// 发行状态的 MBID。
    #[serde(rename = "status-id")]
    pub status_id: Option<Mbid>,
    /// 发行日期，可能只有年份或年月。
    pub date: Option<PartialDate>,
    /// ISO 3166-1 发行国家/地区代码。
    pub country: Option<String>,
    /// 条形码。
    pub barcode: Option<String>,
    /// 数据质量，例如 normal、high。
    pub quality: Option<String>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// Artist credit（展示用艺人署名）列表。
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCreditDto>,
    /// 厂牌与目录号信息，原始 JSON 字段为 `label-info`。
    #[serde(rename = "label-info")]
    pub labels: Vec<LabelInfoDto>,
    /// 媒介列表，例如 CD、Digital Media。
    pub media: Vec<MediumDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 用户评分，通常需要 `inc=ratings`。
    pub rating: Option<RatingDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
    /// 所属发行组。
    #[serde(rename = "release-group")]
    pub release_group: Option<Box<ReleaseGroupDto>>,
    /// 标题和艺人名的语言/文字系统信息。
    #[serde(rename = "text-representation")]
    pub text_representation: Option<TextRepresentationDto>,
    /// 包装形式，例如 Jewel Case、Digipak。
    #[serde(rename = "packaging")]
    pub packaging: Option<String>,
    /// 包装形式的 MBID。
    #[serde(rename = "packaging-id")]
    pub packaging_id: Option<Mbid>,
}

/// 发行组实体（release group DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReleaseGroupDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 搜索结果相关度分数，仅搜索接口返回。
    pub score: Option<u32>,
    /// 发行组标题。
    pub title: Option<String>,
    /// 主要类型，例如 Album、Single、EP。
    #[serde(rename = "primary-type")]
    pub primary_type: Option<String>,
    /// 主要类型的 MBID。
    #[serde(rename = "primary-type-id")]
    pub primary_type_id: Option<Mbid>,
    /// 次要类型列表，例如 Live、Soundtrack。
    #[serde(rename = "secondary-types")]
    pub secondary_types: Vec<String>,
    /// 次要类型的 MBID 列表。
    #[serde(rename = "secondary-type-ids")]
    pub secondary_type_ids: Vec<Mbid>,
    /// 首次发行日期，可能只有年份或年月。
    #[serde(rename = "first-release-date")]
    pub first_release_date: Option<PartialDate>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// Artist credit（展示用艺人署名）列表。
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCreditDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 用户评分，通常需要 `inc=ratings`。
    pub rating: Option<RatingDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
    /// 发行组下的发行列表，通常需要 `inc=releases` 或 browse 返回。
    pub releases: Vec<ReleaseDto>,
}

/// 系列实体（series DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SeriesDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 系列名称。
    pub name: Option<String>,
    /// 系列类型，例如 release group series、catalogue。
    #[serde(rename = "type")]
    pub series_type: Option<String>,
    /// 系列类型的 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// 别名列表，通常需要 `inc=aliases`。
    pub aliases: Vec<AliasDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
}

/// 作品实体（work DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WorkDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 作品标题。
    pub title: Option<String>,
    /// 主要语言代码。
    pub language: Option<String>,
    /// 语言代码列表。
    pub languages: Vec<String>,
    /// ISWC（International Standard Musical Work Code，国际标准音乐作品编码）列表。
    pub iswcs: Vec<String>,
    /// 作品类型，例如 song、composition。
    #[serde(rename = "type")]
    pub work_type: Option<String>,
    /// 作品类型的 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 消歧义说明，用于区分同名实体。
    pub disambiguation: Option<String>,
    /// Annotation（用户维护的长文本说明）。
    pub annotation: Option<String>,
    /// 别名列表，通常需要 `inc=aliases`。
    pub aliases: Vec<AliasDto>,
    /// 标签列表，通常需要 `inc=tags`。
    pub tags: Vec<TagDto>,
    /// 流派标签列表，通常需要 `inc=genres`。
    pub genres: Vec<GenreTagDto>,
    /// 用户评分，通常需要 `inc=ratings`。
    pub rating: Option<RatingDto>,
    /// 与其他实体的关系，通常需要对应的 `*-rels` include。
    pub relations: Vec<RelationDto>,
}

/// URL 实体（URL DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct UrlDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// URL 字符串。
    pub resource: Option<String>,
    /// 与其他实体的关系，通常需要 `inc=url-rels`。
    pub relations: Vec<RelationDto>,
}

/// 收藏集实体（collection DTO，data transfer object）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CollectionDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 收藏集名称。
    pub name: Option<String>,
    /// 收藏集类型。
    #[serde(rename = "type")]
    pub collection_type: Option<String>,
    /// 收藏集类型的 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 收藏集中收录的实体类型，例如 release、artist。
    #[serde(rename = "entity-type")]
    pub entity_type: Option<String>,
    /// 收藏集所有者的编辑者名称。
    pub editor: Option<String>,
}

/// Artist credit 的单个片段。
///
/// Artist credit 是 MusicBrainz 用于表达“页面上应如何显示艺人署名”的结构，
/// 例如同一个艺人可以在不同发行中使用不同展示名。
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
    /// 厂牌实体。
    pub label: Option<Box<LabelDto>>,
    /// 目录号或唱片编号，原始 JSON 字段为 `catalog-number`。
    #[serde(rename = "catalog-number")]
    pub catalog_number: Option<String>,
}

/// 发行的媒介信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct MediumDto {
    /// 媒介标题，常见于多碟发行的单碟标题。
    pub title: Option<String>,
    /// 媒介在发行中的序号，从 1 开始。
    pub position: Option<u32>,
    /// 媒介格式，例如 CD、Vinyl、Digital Media。
    pub format: Option<String>,
    /// 媒介格式的 MBID。
    #[serde(rename = "format-id")]
    pub format_id: Option<Mbid>,
    /// 音轨数量。
    #[serde(rename = "track-count")]
    pub track_count: Option<u32>,
    /// 音轨偏移量，用于某些 browse 响应中的分页。
    #[serde(rename = "track-offset")]
    pub track_offset: Option<u32>,
    /// 音轨列表，通常需要 `inc=media+recordings` 或相关 include。
    pub tracks: Vec<TrackDto>,
    /// Disc ID 列表，通常需要 `inc=discids`。
    pub discs: Vec<DiscDto>,
}

/// 曲目信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TrackDto {
    /// MusicBrainz 标识符（MBID）。
    pub id: Option<Mbid>,
    /// 曲目标题。
    pub title: Option<String>,
    /// 曲目编号，可能包含 A1、B2 等非纯数字格式。
    pub number: Option<String>,
    /// 曲目在媒介中的位置，从 1 开始。
    pub position: Option<u32>,
    /// 曲目长度，单位为毫秒。
    pub length: Option<u32>,
    /// Artist credit（展示用艺人署名）列表。
    #[serde(rename = "artist-credit")]
    pub artist_credit: Vec<ArtistCreditDto>,
    /// 对应的录音实体。
    pub recording: Option<Box<RecordingDto>>,
}

/// 光盘 ID 信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DiscDto {
    /// Disc ID，根据音频 CD 的 TOC 计算。
    pub id: Option<String>,
    /// 光盘总扇区数。
    pub sectors: Option<u32>,
    /// 每条音轨的起始扇区偏移。
    pub offsets: Vec<u32>,
    /// 偏移数量，通常对应曲目数量。
    #[serde(rename = "offset-count")]
    pub offset_count: Option<u32>,
}

/// CD stub 信息。
///
/// 这是 Disc ID 查询中可能返回的非核心实体，用于表示尚未匹配到正式 release 的光盘草稿信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CdStubDto {
    /// CD stub 标识符。
    pub id: Option<String>,
    /// CD stub 标题。
    pub title: Option<String>,
    /// CD stub 艺人文本。
    pub artist: Option<String>,
    /// 条形码。
    pub barcode: Option<String>,
    /// 用户提交的备注。
    pub comment: Option<String>,
    /// CD stub 曲目列表。
    pub tracks: Vec<CdStubTrackDto>,
}

/// CD stub 曲目。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CdStubTrackDto {
    /// 曲目标题。
    pub title: Option<String>,
    /// 曲目艺人文本。
    pub artist: Option<String>,
    /// 曲目长度，单位为毫秒。
    pub length: Option<u32>,
}

/// 发行文本表示。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TextRepresentationDto {
    /// ISO 639 语言代码。
    pub language: Option<String>,
    /// ISO 15924 文字系统代码。
    pub script: Option<String>,
}
