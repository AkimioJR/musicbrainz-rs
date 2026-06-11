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

list_response!(AreaList, "areas", "area-count", "area-offset", Area);
list_response!(
    ArtistList,
    "artists",
    "artist-count",
    "artist-offset",
    Artist
);
list_response!(
    CollectionList,
    "collections",
    "collection-count",
    "collection-offset",
    Collection
);
list_response!(EventList, "events", "event-count", "event-offset", Event);
list_response!(GenreList, "genres", "genre-count", "genre-offset", Genre);
list_response!(
    InstrumentList,
    "instruments",
    "instrument-count",
    "instrument-offset",
    Instrument
);
list_response!(LabelList, "labels", "label-count", "label-offset", Label);
list_response!(PlaceList, "places", "place-count", "place-offset", Place);
list_response!(
    RecordingList,
    "recordings",
    "recording-count",
    "recording-offset",
    Recording
);
list_response!(
    ReleaseList,
    "releases",
    "release-count",
    "release-offset",
    Release
);
list_response!(
    ReleaseGroupList,
    "release-groups",
    "release-group-count",
    "release-group-offset",
    ReleaseGroup
);
list_response!(
    SeriesList,
    "series",
    "series-count",
    "series-offset",
    Series
);
list_response!(UrlList, "urls", "url-count", "url-offset", Url);
list_response!(WorkList, "works", "work-count", "work-offset", Work);

/// Disc ID 查询响应。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DiscIdLookup {
    pub id: Option<String>,
    pub sectors: Option<u32>,
    pub offsets: Vec<u32>,
    #[serde(rename = "offset-count")]
    pub offset_count: Option<u32>,
    pub releases: Vec<Release>,
    pub cdstub: Option<CdStub>,
}

/// CD stub 信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CdStub {
    pub id: Option<String>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub barcode: Option<String>,
    pub comment: Option<String>,
    pub tracks: Vec<CdStubTrack>,
}

/// CD stub 曲目。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CdStubTrack {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub length: Option<u32>,
}

/// ISRC 查询响应。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IsrcLookup {
    pub isrc: Option<String>,
    pub recordings: Vec<Recording>,
}

/// ISWC 查询响应。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct IswcLookup {
    pub iswc: Option<String>,
    pub works: Vec<Work>,
}

/// 标签提交或查询响应中的实体引用。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct EntityTagResponse {
    pub entity: Option<String>,
    pub id: Option<Mbid>,
    pub tags: Vec<Tag>,
    pub genres: Vec<GenreTag>,
}
