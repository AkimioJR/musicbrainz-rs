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
            #[serde(rename = $count, alias = "count")]
            pub count: Option<u32>,
            #[serde(rename = $offset, alias = "offset")]
            pub offset: Option<u32>,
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
    pub id: Option<String>,
    pub sectors: Option<u32>,
    pub offsets: Vec<u32>,
    #[serde(rename = "offset-count")]
    pub offset_count: Option<u32>,
    pub releases: Vec<ReleaseDto>,
    pub cdstub: Option<CdStubDto>,
}

/// ISRC 查询响应。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IsrcLookupDto {
    pub isrc: Option<String>,
    pub recordings: Vec<RecordingDto>,
}

/// ISWC 查询响应。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IswcLookupDto {
    pub iswc: Option<String>,
    pub works: Vec<WorkDto>,
}

/// 标签提交或查询响应中的实体引用。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EntityTagResponseDto {
    pub entity: Option<String>,
    pub id: Option<Mbid>,
    pub tags: Vec<TagDto>,
    pub genres: Vec<GenreTagDto>,
}
