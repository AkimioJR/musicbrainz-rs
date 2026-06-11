//! MusicBrainz Web Service 客户端基础库。
//!
//! 目前重点提供 MusicBrainz JSON 响应的数据模型，供客户端请求后使用
//! `serde_json` 进行反序列化。

pub mod client;
pub mod models;
