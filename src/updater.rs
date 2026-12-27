//! GitHub Releases update checker. Never auto-updates silently; requires explicit user confirmation.

use crate::version::{SemVer, APP_VERSION, GITHUB_OWNER, GITHUB_REPO, RELEASES_PAGE_URL};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub title: String,
    pub notes: String,
    pub html_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    UpToDate { current: String },
    UpdateAvailable(ReleaseInfo),
    Error(String),
}

pub fn parse_github_release_json(json: &str) -> Result<ReleaseInfo, String> {
    let tag = extract_json_string(json, "tag_name")
        .ok_or_else(|| "Release payload missing tag_name".to_string())?;
    let title = extract_json_string(json, "name").unwrap_or_else(|| tag.clone());
    let notes = extract_json_string(json, "body")
        .unwrap_or_else(|| "See GitHub Releases for detailed release notes.".to_string());
    let html_url = extract_json_string(json, "html_url")
        .unwrap_or_else(|| RELEASES_PAGE_URL.to_string());

    Ok(ReleaseInfo {
        version: tag,
        title,
        notes,
        html_url,
    })
}

pub fn evaluate_release(json: &str) -> UpdateStatus {
    match parse_github_release_json(json) {
        Ok(info) => {
            let current = SemVer::current();
            match SemVer::parse(&info.version) {
                Some(remote) if remote.is_newer_than(current) => {
                    UpdateStatus::UpdateAvailable(info)
                }
                Some(_) => UpdateStatus::UpToDate {
                    current: APP_VERSION.to_string(),
                },
                None => UpdateStatus::Error(format!(
                    "Unable to parse remote version '{}'",
                    info.version
                )),
            }
        }
        Err(err) => UpdateStatus::Error(err),
    }
}

pub fn check_for_updates() -> UpdateStatus {
    match fetch_latest_release_json() {
        Ok(body) => evaluate_release(&body),
        Err(err) => UpdateStatus::Error(err),
    }
}

#[cfg(target_os = "windows")]
fn fetch_latest_release_json() -> Result<String, String> {
    crate::platform::win32_ffi::https_get_json(
        "api.github.com",
        &format!("/repos/{}/{}/releases/latest", GITHUB_OWNER, GITHUB_REPO),
        &format!("LEHA-Snap/{}", APP_VERSION),
    )
}

#[cfg(not(target_os = "windows"))]
fn fetch_latest_release_json() -> Result<String, String> {
    Err(format!(
        "Offline mode: check https://github.com/{}/{}/releases/latest in your browser.",
        GITHUB_OWNER, GITHUB_REPO
    ))
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    let val = rest[colon + 1..].trim_start();
    if !val.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = val[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            },
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_newer_github_release() {
        let next_major = SemVer::current().major + 1;
        let next_tag = format!("v{}.0.0", next_major);
        let sample = format!(
            r#"{{"tag_name":"{}","name":"LEHA Snap {}","body":"Faster blur and arrow styling","html_url":"https://github.com/leha-os/leha-snap/releases/tag/{}"}}"#,
            next_tag, next_tag, next_tag
        );
        match evaluate_release(&sample) {
            UpdateStatus::UpdateAvailable(info) => {
                assert_eq!(info.version, next_tag);
                assert_eq!(info.notes, "Faster blur and arrow styling");
            }
            other => panic!("Expected update available, got {:?}", other),
        }
    }
}
