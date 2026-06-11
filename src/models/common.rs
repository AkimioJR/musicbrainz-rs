use serde::{Deserialize, Serialize};
use serde_json::Value;

/// MusicBrainz 标识符。
pub type Mbid = String;

/// MusicBrainz 返回的日期通常不是完整日期，可能只有年份或年月。
pub type PartialDate = String;

/// 未建模但需要保留的 JSON 片段。
pub type JsonValue = Value;

/// 别名信息。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AliasDto {
    /// 别名文本。
    pub name: Option<String>,
    /// 排序名。
    #[serde(rename = "sort-name")]
    pub sort_name: Option<String>,
    /// 语言代码。
    pub locale: Option<String>,
    /// 类型名称。
    #[serde(rename = "type")]
    pub alias_type: Option<String>,
    /// 类型 MBID。
    #[serde(rename = "type-id")]
    pub type_id: Option<Mbid>,
    /// 是否为主别名。
    pub primary: Option<bool>,
    /// 生效开始日期。
    pub begin: Option<PartialDate>,
    /// 生效结束日期。
    pub end: Option<PartialDate>,
    /// 是否已结束。
    pub ended: Option<bool>,
}

/// 公开标签或流派。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TagDto {
    /// 投票或出现次数。
    pub count: Option<i64>,
    /// 标签名称。
    pub name: Option<String>,
}

/// 流派和 tag 结构一致，但单独命名能让业务代码更直观。
pub type GenreTagDto = TagDto;

/// 评分。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RatingDto {
    /// 评分值。
    pub value: Option<f32>,
    /// 评分次数。
    #[serde(rename = "votes-count")]
    pub votes_count: Option<u32>,
}

/// 生命周期。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LifeSpanDto {
    /// 开始日期。
    pub begin: Option<PartialDate>,
    /// 结束日期。
    pub end: Option<PartialDate>,
    /// 是否已结束。
    pub ended: Option<bool>,
}

/// 起止时间段，常见于关系属性。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DateRangeDto {
    /// 开始日期。
    pub begin: Option<PartialDate>,
    /// 结束日期。
    pub end: Option<PartialDate>,
    /// 是否已结束。
    pub ended: Option<bool>,
}

/// 文字 annotation。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AnnotationDto {
    /// Annotation 内容。
    pub text: Option<String>,
    /// 创建时间。
    pub created: Option<String>,
}

/// 地理坐标。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CoordinatesDto {
    /// 纬度。
    pub latitude: Option<String>,
    /// 经度。
    pub longitude: Option<String>,
}

/// 分页字段。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PagingDto {
    /// 总数量。
    pub count: Option<u32>,
    /// 当前偏移。
    pub offset: Option<u32>,
}

/// 外部标识码。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ExternalIdDto {
    /// 标识码文本。
    pub id: Option<String>,
}
