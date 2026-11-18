//! Static build info for Antares Mic Mod Ef.

pub const BUILD_VERSION: &str  = "v4.5.10";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "fb19befdc21d";
pub const BUILD_TIMESTAMP: u64 = 1708579485;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Antares Mic Mod Ef", BUILD_VERSION, BUILD_CHANNEL)
}
