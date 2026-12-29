//! Application metadata and semantic version comparison utilities.

pub const APP_NAME: &str = "LEHA Snap";
pub const APP_SLUG: &str = "leha-snap";
pub const APP_VERSION: &str = "1.3.1";
pub const APP_AUTHOR: &str = "Le Ha";
pub const APP_COPYRIGHT: &str = "Copyright (c) 2026 Le Ha";
pub const APP_LICENSE: &str = "Apache License 2.0";
pub const GITHUB_OWNER: &str = "leha-os";
pub const GITHUB_REPO: &str = "leha-snap";
pub const RELEASES_PAGE_URL: &str = "https://github.com/leha-os/leha-snap/releases/latest";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemVer {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl SemVer {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().trim_start_matches('v').trim_start_matches('V');
        let core = trimmed.split('-').next()?;
        let mut parts = core.split('.');
        let major = parts.next()?.parse::<u32>().ok()?;
        let minor = parts.next()?.parse::<u32>().ok()?;
        let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
        Some(Self { major, minor, patch })
    }

    pub fn current() -> Self {
        Self::parse(APP_VERSION).unwrap_or(Self {
            major: 1,
            minor: 3,
            patch: 1,
        })
    }

    pub fn is_newer_than(self, other: Self) -> bool {
        self > other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_compares_semver() {
        assert_eq!(
            SemVer::parse("v2.4.1"),
            Some(SemVer {
                major: 2,
                minor: 4,
                patch: 1
            })
        );
        let cur = SemVer::current();
        let next = SemVer {
            major: cur.major,
            minor: cur.minor,
            patch: cur.patch + 1,
        };
        assert!(next.is_newer_than(cur));
        assert!(!SemVer::parse(APP_VERSION).unwrap().is_newer_than(cur));
        assert_eq!(SemVer::parse("invalid"), None);
    }
}
