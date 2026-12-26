//! Static build info for Total Commander 11 Full.

pub const BUILD_VERSION: &str  = "v2.9.22";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "69d15226b6e2";
pub const BUILD_TIMESTAMP: u64 = 1755408813;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Total Commander 11 Full", BUILD_VERSION, BUILD_CHANNEL)
}
