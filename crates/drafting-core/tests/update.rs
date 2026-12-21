use drafting_core::update::*;

const SAMPLE: &str = r#"{
  "url": "https://api.github.com/repos/o/r/releases/1",
  "html_url": "https://github.com/o/r/releases/tag/v0.3.0",
  "tag_name": "v0.3.0",
  "name": "Drafting \"Three\"",
  "draft": false,
  "prerelease": false,
  "author": { "login": "x", "html_url": "https://github.com/x", "tag_name": "nested" },
  "assets": [ { "name": "a.msix", "tag_name": "inner" } ],
  "body": "notes {\"tag_name\": \"fake\"}"
}"#;

#[test]
fn parses_top_level_fields_only() {
    let r = parse_release(SAMPLE).unwrap();
    assert_eq!(r.tag, "v0.3.0");
    assert_eq!(r.url, "https://github.com/o/r/releases/tag/v0.3.0");
}

#[test]
fn rejects_drafts_and_garbage() {
    assert!(parse_release(r#"{"tag_name":"v1","draft":true}"#).is_none());
    assert!(parse_release("not json").is_none());
    assert!(parse_release(r#"{"message":"Not Found"}"#).is_none());
}

#[test]
fn escapes_and_unicode() {
    let r = parse_release(r#"{"tag_name":"v1.0.0","html_url":"https://x/\u0041\/b"}"#).unwrap();
    assert_eq!(r.url, "https://x/A/b");
}

#[test]
fn version_comparison() {
    assert!(is_newer("0.1.0", "v0.1.1"));
    assert!(is_newer("0.1.0", "0.2"));
    assert!(is_newer("0.9.0", "v0.10.0"));
    assert!(!is_newer("0.1.0", "v0.1.0"));
    assert!(!is_newer("0.2.0", "v0.1.9"));
    assert!(is_newer("1.0", "1.0.1"));
    assert!(!is_newer("1.0.0", "1"));
    assert!(!is_newer("0.1.0", "nightly"));
    assert!(is_newer("0.1.0", "v0.2.0-beta1")); // ส่วนหลัง - ถูกตัด
}
