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
    /// 关系方向，例如 `forward` 或 `backward`。
    pub direction: Option<String>,
    /// 关系开始日期。
    pub begin: Option<PartialDate>,
    /// 关系结束日期。
    pub end: Option<PartialDate>,
    /// 关系是否已结束。
    pub ended: Option<bool>,
    /// 关系属性文本。
    pub attributes: Vec<String>,
    /// 关系属性 ID。
    #[serde(rename = "attribute-ids")]
    pub attribute_ids: Option<Value>,
    /// 属性值。
    #[serde(rename = "attribute-values")]
    pub attribute_values: Option<Value>,
    /// 当关系目标是地区时的完整地区实体。
    pub area: Option<Box<AreaDto>>,
    /// 当关系目标是艺人时的完整艺人实体。
    pub artist: Option<Box<ArtistDto>>,
    /// 当关系目标是活动时的完整活动实体。
    pub event: Option<Box<EventDto>>,
    /// 当关系目标是流派时的完整流派实体。
    pub genre: Option<Box<GenreDto>>,
    /// 当关系目标是乐器时的完整乐器实体。
    pub instrument: Option<Box<InstrumentDto>>,
    /// 当关系目标是厂牌时的完整厂牌实体。
    pub label: Option<Box<LabelDto>>,
    /// 当关系目标是地点时的完整地点实体。
    pub place: Option<Box<PlaceDto>>,
    /// 当关系目标是录音时的完整录音实体。
    pub recording: Option<Box<RecordingDto>>,
    /// 当关系目标是发行时的完整发行实体。
    pub release: Option<Box<ReleaseDto>>,
    /// 当关系目标是发行组时的完整发行组实体。
    #[serde(rename = "release-group")]
    pub release_group: Option<Box<ReleaseGroupDto>>,
    /// 当关系目标是系列时的完整系列实体。
    pub series: Option<Box<SeriesDto>>,
    /// 当关系目标是 URL 时的完整 URL 实体。
    pub url: Option<Box<UrlDto>>,
    /// 当关系目标是作品时的完整作品实体。
    pub work: Option<Box<WorkDto>>,
}
