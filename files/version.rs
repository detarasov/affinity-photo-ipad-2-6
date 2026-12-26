//! Static build info for Affinity Photo Ipad 2 6.

pub const BUILD_VERSION: &str  = "v2.8.28";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "29e4b20603bc";
pub const BUILD_TIMESTAMP: u64 = 1762550555;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Affinity Photo Ipad 2 6", BUILD_VERSION, BUILD_CHANNEL)
}
