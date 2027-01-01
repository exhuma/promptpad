//! Decides whether a newer promptpad is out, from GitHub's list of
//! releases. Fetching the list is up to the caller.

use semver::Version;
use serde::{Deserialize, Serialize};

/// The part of a GitHub release that matters here.
#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub draft: bool,
    pub html_url: String,
}

/// A release that is newer than the running version.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Update {
    /// The version without the leading `v` of the tag.
    pub version: String,
    /// The release page on GitHub.
    pub url: String,
}

/// The newest published release, pre-releases included, if it is newer
/// than *current*. Drafts and tags that are no version are skipped.
pub fn newer_release(current: &str, releases: &[Release]) -> Option<Update> {
    let current = parse_version(current)?;
    let (version, release) = releases
        .iter()
        .filter(|release| !release.draft)
        .filter_map(|release| Some((parse_version(&release.tag_name)?, release)))
        .max_by(|(a, _), (b, _)| a.cmp(b))?;
    (version > current).then(|| Update {
        version: version.to_string(),
        url: release.html_url.clone(),
    })
}

/// Same as [`newer_release`], for the JSON body of GitHub's
/// `GET /repos/{owner}/{repo}/releases`.
pub fn newer_release_in_json(current: &str, body: &str) -> serde_json::Result<Option<Update>> {
    let releases: Vec<Release> = serde_json::from_str(body)?;
    Ok(newer_release(current, &releases))
}

fn parse_version(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()
}
