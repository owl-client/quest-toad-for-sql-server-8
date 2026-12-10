//! Static build info for Quest Toad For Sql Server 8.

pub const BUILD_VERSION: &str  = "v4.8.4";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "67da22979001";
pub const BUILD_TIMESTAMP: u64 = 1771994781;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Quest Toad For Sql Server 8", BUILD_VERSION, BUILD_CHANNEL)
}
