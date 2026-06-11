//! MusicBrainz JSON 响应模型。
//!
//! 模型按层级拆分：
//! - [`common`]：多个实体共用的小结构。
//! - [`relations`]：实体之间的关系结构。
//! - [`entities`]：核心实体与非核心实体。
//! - [`responses`]：lookup、browse、search 等接口的响应包装。
//!
//! 所有结构都面向 `serde_json` 反序列化设计，默认允许 MusicBrainz 返回额外字段。

pub mod common;
pub mod entities;
pub mod relations;
pub mod responses;

pub use common::*;
pub use entities::*;
pub use relations::*;
pub use responses::*;

#[cfg(test)]
mod tests;
