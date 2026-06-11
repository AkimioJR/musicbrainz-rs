use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::common::*;
use super::entities::*;

/// 实体之间的关系。
///
/// MusicBrainz 的关系目标可能是任意实体，因此这里为每种常见目标保留一个可选字段。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Relation {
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
    pub area: Option<Box<Area>>,
    pub artist: Option<Box<Artist>>,
    pub event: Option<Box<Event>>,
    pub genre: Option<Box<Genre>>,
    pub instrument: Option<Box<Instrument>>,
    pub label: Option<Box<Label>>,
    pub place: Option<Box<Place>>,
    pub recording: Option<Box<Recording>>,
    pub release: Option<Box<Release>>,
    #[serde(rename = "release-group")]
    pub release_group: Option<Box<ReleaseGroup>>,
    pub series: Option<Box<Series>>,
    pub url: Option<Box<Url>>,
    pub work: Option<Box<Work>>,
}
