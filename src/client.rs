pub const DEFAULT_UA: &str = format!(
    "{}/{} (https://github.com/AkimioJR/{})",
    env!("CARGO_PKG_NAME"),
    env!("CARGO_PKG_VERSION"),
    env!("CARGO_PKG_NAME")
);
