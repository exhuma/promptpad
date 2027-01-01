//! Pure-function tests for the update check in `update.rs`. No network:
//! the release lists are written out here.

use promptpad_core::update::{newer_release, newer_release_in_json, Release, Update};

fn release(tag: &str, draft: bool) -> Release {
    Release {
        tag_name: tag.to_string(),
        draft,
        html_url: format!("https://github.com/exhuma/promptpad/releases/tag/{tag}"),
    }
}

/// Ensure the newest published release is offered only when it is
/// newer than the running version.
#[test]
fn offers_the_newest_published_release() {
    let cases: &[(&str, &str, &[(&str, bool)], Option<&str>)] = &[
        // name, running version, tags (tag, draft), tag offered
        (
            "pre-release newer than the running pre-release",
            "2027.1.1-alpha.1",
            &[("v2027.1.1-alpha.1", false), ("v2027.1.1-alpha.2", false)],
            Some("v2027.1.1-alpha.2"),
        ),
        (
            "stable release beats its own pre-releases",
            "2027.1.1-alpha.2",
            &[("v2027.1.1-alpha.3", false), ("v2027.1.1", false)],
            Some("v2027.1.1"),
        ),
        (
            "pre-release of a later day beats a stable release",
            "2027.1.1",
            &[("v2027.1.1", false), ("v2027.1.2-alpha.1", false)],
            Some("v2027.1.2-alpha.1"),
        ),
        (
            "pre-release counters compare as numbers",
            "2027.1.1-alpha.2",
            &[("v2027.1.1-alpha.10", false), ("v2027.1.1-alpha.9", false)],
            Some("v2027.1.1-alpha.10"),
        ),
        (
            "tag without a leading v",
            "2027.1.1",
            &[("2027.2.1", false)],
            Some("2027.2.1"),
        ),
        (
            "draft is ignored",
            "2027.1.1",
            &[("v2027.1.2", false), ("v2027.3.1", true)],
            Some("v2027.1.2"),
        ),
        (
            "tag that is no version is skipped",
            "2027.1.1",
            &[("nightly", false), ("v2027.1.2", false)],
            Some("v2027.1.2"),
        ),
        (
            "same version gives no notice",
            "2027.1.1-alpha.1",
            &[("v2027.1.1-alpha.1", false)],
            None,
        ),
        (
            "only older releases give no notice",
            "2027.1.1",
            &[("v2027.1.1-alpha.2", false), ("v2026.12.28", false)],
            None,
        ),
        ("no releases give no notice", "2027.1.1", &[], None),
    ];
    for (name, current, tags, expected) in cases {
        let releases: Vec<Release> = tags
            .iter()
            .map(|(tag, draft)| release(tag, *draft))
            .collect();

        let found = newer_release(current, &releases);

        let expected = expected.map(|tag| Update {
            version: tag.trim_start_matches('v').to_string(),
            url: format!("https://github.com/exhuma/promptpad/releases/tag/{tag}"),
        });
        assert_eq!(found, expected, "{name}");
    }
}

/// Ensure GitHub's JSON is read, and that a body that is no release
/// list is an error rather than "no update".
#[test]
fn reads_the_release_list_of_github() {
    let body = r#"[{"tag_name": "v2027.1.2-alpha.1", "draft": false,
        "prerelease": true,
        "html_url": "https://github.com/exhuma/promptpad/releases/tag/v2027.1.2-alpha.1"}]"#;

    let found = newer_release_in_json("2027.1.1-alpha.1", body).unwrap();

    assert_eq!(
        found,
        Some(Update {
            version: "2027.1.2-alpha.1".to_string(),
            url: "https://github.com/exhuma/promptpad/releases/tag/v2027.1.2-alpha.1".to_string(),
        })
    );
    assert!(newer_release_in_json("2027.1.1", r#"{"message": "rate limited"}"#).is_err());
}
