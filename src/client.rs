/// 默认 User-Agent。
///
/// MusicBrainz 官方要求客户端提供可识别的 User-Agent，方便服务端在异常流量
/// 或兼容性问题出现时联系维护者。
pub const DEFAULT_UA: &str = concat!(
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/AkimioJR/",
    env!("CARGO_PKG_NAME"),
    ")"
);
