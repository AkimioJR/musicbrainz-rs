use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::common::*;
use super::entities::*;

/// 实体之间的关系。
///
/// MusicBrainz 的关系目标可能是任意实体，因此这里为每种常见目标保留一个可选字段。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RelationDto {
    /// 关系类型。
    #[serde(rename = "type")]
    pub relation_type: Option<String>,
    /// 关系类型 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 目标实体类型，例如 `artist`、`work`、`url`。
    #[serde(rename = "target-type")]
    pub target_type: Option<String>,
    /// 目标实体 MBID，URL 关系可能没有 MBID 形式的 target。
    pub target: Option<String>,
    /// 方向。
    pub direction: Option<String>,
    /// 起止日期。
    pub begin: Option<PartialDate>,
    pub end: Option<PartialDate>,
    pub ended: Option<bool>,
    /// 关系属性文本。
    pub attributes: Vec<String>,
    /// 关系属性 ID。
    #[serde(rename = "attribute-ids")]
    pub attribute_ids: Option<Value>,
    /// 属性值。
    #[serde(rename = "attribute-values")]
    pub attribute_values: Option<Value>,
    pub area: Option<Box<AreaDto>>,
    pub artist: Option<Box<ArtistDto>>,
    pub event: Option<Box<EventDto>>,
    pub genre: Option<Box<GenreDto>>,
    pub instrument: Option<Box<InstrumentDto>>,
    pub label: Option<Box<LabelDto>>,
    pub place: Option<Box<PlaceDto>>,
    pub recording: Option<Box<RecordingDto>>,
    pub release: Option<Box<ReleaseDto>>,
    #[serde(rename = "release-group")]
    pub release_group: Option<Box<ReleaseGroupDto>>,
    pub series: Option<Box<SeriesDto>>,
    pub url: Option<Box<UrlDto>>,
    pub work: Option<Box<WorkDto>>,
}
