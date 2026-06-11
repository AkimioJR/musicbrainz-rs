//! MusicBrainz 读接口实现。
//!
//! 这里按 Web Service v2 的请求类型拆分：`search` 负责文本搜索，
//! `lookup` 负责按 MBID 查询详情，`browse` 负责查询关联列表，
//! `special` 放 ISRC、Disc ID 和 genre/all 这类特殊路径。

mod browse;
mod lookup;
mod search;
mod special;

use super::params;
