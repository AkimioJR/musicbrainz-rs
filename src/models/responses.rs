use serde::{Deserialize, Serialize};

use super::common::*;
use super::entities::*;

/// 搜索或 browse 的列表响应通用结构。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ListResponse<T> {
    /// 总数量。
    pub count: Option<u32>,
    /// 当前偏移。
    pub offset: Option<u32>,
    /// 实体列表。
    pub items: Vec<T>,
}

macro_rules! list_response {
    ($name:ident, $field:literal, $count:literal, $offset:literal, $item:ty) => {
        #[doc = concat!(stringify!($item), " 列表响应。")]
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
        #[serde(default)]
        pub struct $name {
            /// 匹配的总数量。
            ///
            /// Search 响应通常使用实体专属字段名，例如 `artist-count`；部分接口也可能使用 `count`。
            #[serde(rename = $count, alias = "count")]
            pub count: Option<u32>,
            /// 当前页起始偏移。
            ///
            /// Search 响应通常使用实体专属字段名，例如 `artist-offset`；部分接口也可能使用 `offset`。
            #[serde(rename = $offset, alias = "offset")]
            pub offset: Option<u32>,
            /// 当前页实体列表。
            #[serde(rename = $field)]
            pub items: Vec<$item>,
        }
    };
}

list_response!(AreaListDto, "areas", "area-count", "area-offset", AreaDto);
list_response!(
    ArtistListDto,
    "artists",
    "artist-count",
    "artist-offset",
    ArtistDto
);
list_response!(
    CollectionListDto,
    "collections",
    "collection-count",
    "collection-offset",
    CollectionDto
);
list_response!(
    EventListDto,
    "events",
    "event-count",
    "event-offset",
    EventDto
);
list_response!(
    GenreListDto,
    "genres",
    "genre-count",
    "genre-offset",
    GenreDto
);
list_response!(
    InstrumentListDto,
    "instruments",
    "instrument-count",
    "instrument-offset",
    InstrumentDto
);
list_response!(
    LabelListDto,
    "labels",
    "label-count",
    "label-offset",
    LabelDto
);
list_response!(
    PlaceListDto,
    "places",
    "place-count",
    "place-offset",
    PlaceDto
);
list_response!(
    RecordingListDto,
    "recordings",
    "recording-count",
    "recording-offset",
    RecordingDto
);
list_response!(
    ReleaseListDto,
    "releases",
    "release-count",
    "release-offset",
    ReleaseDto
);
list_response!(
    ReleaseGroupListDto,
    "release-groups",
    "release-group-count",
    "release-group-offset",
    ReleaseGroupDto
);
list_response!(
    SeriesListDto,
    "series",
    "series-count",
    "series-offset",
    SeriesDto
);
list_response!(UrlListDto, "urls", "url-count", "url-offset", UrlDto);
list_response!(WorkListDto, "works", "work-count", "work-offset", WorkDto);

/// Disc ID 查询响应。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DiscIdLookupDto {
    /// Disc ID，根据音频 CD 的 TOC（table of contents）计算。
    pub id: Option<String>,
    /// 光盘总扇区数。
    pub sectors: Option<u32>,
    /// 每条音轨的起始扇区偏移。
    pub offsets: Vec<u32>,
    /// 偏移数量，通常对应曲目数量。
    #[serde(rename = "offset-count")]
    pub offset_count: Option<u32>,
    /// 匹配到的正式发行列表。
    pub releases: Vec<ReleaseDto>,
    /// 匹配到的 CD stub 草稿信息。
    pub cdstub: Option<CdStubDto>,
}

/// ISRC 查询响应。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IsrcLookupDto {
    /// ISRC（International Standard Recording Code，国际标准录音编码）。
    pub isrc: Option<String>,
    /// 使用该 ISRC 的录音列表。
    pub recordings: Vec<RecordingDto>,
}

/// ISWC 查询响应。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IswcLookupDto {
    /// ISWC（International Standard Musical Work Code，国际标准音乐作品编码）。
    pub iswc: Option<String>,
    /// 使用该 ISWC 的作品列表。
    pub works: Vec<WorkDto>,
}

/// 标签提交或查询响应中的实体引用。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EntityTagResponseDto {
    /// 实体类型名称，例如 `artist`、`release`。
    pub entity: Option<String>,
    /// 实体 MBID。
    pub id: Option<Mbid>,
    /// 普通标签列表。
    pub tags: Vec<TagDto>,
    /// 流派标签列表。
    pub genres: Vec<GenreTagDto>,
}
