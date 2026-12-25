//! Examples quoted from `llms.txt` / `llms-full.txt`.
//!
//! Each ```rust fence in those files must appear, in order, as contiguous
//! non-empty lines in this file (indentation ignored). Feature-gated examples
//! run when `cargo test --all-features` enables them.

use std::path::Path;

fn repo_file(name: &str) -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    std::fs::read_to_string(path).ok()
}

fn rust_fences(markdown: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = markdown;
    while let Some(start) = rest.find("```rust\n") {
        rest = &rest[start + "```rust\n".len()..];
        let Some(end) = rest.find("\n```") else {
            break;
        };
        out.push(&rest[..end]);
        rest = &rest[end + 4..];
    }
    out
}

fn contiguous_lines(haystack: &str, fence: &str) -> bool {
    let hay: Vec<&str> = haystack
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let need: Vec<&str> = fence
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if need.is_empty() {
        return true;
    }
    hay.windows(need.len())
        .any(|window| window == need.as_slice())
}

#[test]
fn llms_rust_fences_are_compiled_here() {
    let this = include_str!("llms_examples.rs");
    for name in ["llms.txt", "llms-full.txt"] {
        let Some(text) = repo_file(name) else {
            continue;
        };
        for fence in rust_fences(&text) {
            assert!(
                contiguous_lines(this, fence),
                "{name} has a ```rust fence that is not compiled in tests/llms_examples.rs:\n{fence}"
            );
        }
    }
}

const MEASURED: &[&str] = &[
    "urltestdata.json (987 cases): sorug 0.6.7 987/987, url 2.5.9 928/987, ada-url 4.0.0 987/987",
    "toascii.json parser (87 cases): sorug 0.6.7 87/87, url 2.5.9 80/87, ada-url 4.0.0 87/87",
    "toascii.json host setter (87 cases): sorug 0.6.7 87/87, url 2.5.9 80/87, ada-url 4.0.0 87/87",
    "toascii.json hostname setter (87 cases): sorug 0.6.7 87/87, url 2.5.9 80/87, ada-url 4.0.0 87/87",
];

fn wpt_case_count(path: &str) -> usize {
    let text = repo_file(path).unwrap_or_else(|| panic!("{path}"));
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path} must be valid JSON: {e}"));
    entries.iter().filter(|entry| entry.is_object()).count()
}

fn setter_case_count() -> usize {
    let text = repo_file("tests/setters_tests.json").expect("tests/setters_tests.json");
    let root: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&text).expect("setters_tests.json must be valid JSON");
    root.iter()
        .filter(|(attr, _)| attr.as_str() != "comment")
        .map(|(_, cases)| cases.as_array().map_or(0, Vec::len))
        .sum()
}

#[test]
fn measured_wpt_lines_match_across_docs() {
    let comparison = repo_file("docs/comparison.md").expect("docs/comparison.md");
    for line in MEASURED {
        assert!(comparison.contains(line), "comparison.md missing {line}");
        for name in ["README.md", "llms.txt", "llms-full.txt"] {
            let Some(text) = repo_file(name) else {
                continue;
            };
            assert!(text.contains(line), "{name} missing {line}");
        }
    }
}

#[test]
fn documented_wpt_counts_match_in_tree_fixtures() {
    let parser = wpt_case_count("tests/urltestdata.json");
    let setters = setter_case_count();
    let toascii = wpt_case_count("tests/toascii.json");
    let readme = repo_file("README.md").expect("README.md");
    let gate = repo_file("docs/1.0-gate.md").expect("docs/1.0-gate.md");

    assert!(parser > 0 && setters > 0 && toascii > 0);

    assert!(
        readme.contains(&format!("WPT-{parser}%2F{parser}")),
        "README WPT badge must match {parser}/{parser}"
    );
    assert!(
        readme.contains(&format!("WPT%20setters-{setters}%2F{setters}")),
        "README setters badge must match {setters}/{setters}"
    );
    assert!(
        readme.contains(&format!("WPT%20toascii-{toascii}%2F{toascii}")),
        "README toascii badge must match {toascii}/{toascii}"
    );
    assert!(
        gate.contains(&format!("**{parser}/{parser}**")),
        "docs/1.0-gate.md parser count must match {parser}/{parser}"
    );
    assert!(
        gate.contains(&format!("**{setters}/{setters}**")),
        "docs/1.0-gate.md setters count must match {setters}/{setters}"
    );
    assert!(
        gate.contains(&format!("**{toascii}/{toascii}**")),
        "docs/1.0-gate.md toascii count must match {toascii}/{toascii}"
    );
}

#[test]
fn parse_and_origin() -> Result<(), sorug::ParseError> {
    use sorug::Url;

    let url = Url::parse("https://example.com/path?q=1#frag")?;
    assert_eq!(url.scheme(), "https");
    assert_eq!(url.host(), Some("example.com"));
    assert_eq!(url.as_str(), "https://example.com/path?q=1#frag");
    assert_eq!(url.origin().serialized(), "https://example.com");
    Ok(())
}

#[test]
fn base_relative() -> Result<(), sorug::ParseError> {
    use sorug::Url;

    let base = Url::parse("https://example.com/dir/page")?;
    let joined = base.join("../other")?;
    assert_eq!(joined.as_str(), "https://example.com/other");

    let via_base = Url::parse_with_base("../other", Some(&base))?;
    assert_eq!(via_base.as_str(), joined.as_str());

    let target = Url::parse("https://example.com/dir/x")?;
    assert_eq!(base.make_relative(&target).as_deref(), Some("x"));
    Ok(())
}

#[test]
fn setters_and_search_params() -> Result<(), sorug::ParseError> {
    use sorug::{SearchParams, Url};

    let mut url = Url::parse("https://example.com/old")?;
    url.set_pathname("/api/v1");
    url.set_search("?q=1");
    assert_eq!(url.href(), "https://example.com/api/v1?q=1");
    url.set_host("api.example.com").expect("host");
    assert_eq!(url.hostname(), "api.example.com");

    let mut params = SearchParams::parse("q=1");
    params.append("lang", "tr");
    url.set_search_params(&params);
    assert_eq!(url.search(), "?q=1&lang=tr");

    let with_params = Url::parse_with_params("https://example.com/search", &[("q", "rust")])?;
    assert_eq!(with_params.query(), Some("q=rust"));
    Ok(())
}

#[test]
fn host_and_idna() -> Result<(), sorug::ParseError> {
    use sorug::{Host, Url};

    let url = Url::parse("https://türkçe.com/iletisim")?;
    assert_eq!(url.host(), Some("xn--trke-2oa7j.com"));
    assert!(matches!(url.host_parsed(), Some(Host::Domain(_))));

    let host = Host::parse("türkçe.com")?;
    assert_eq!(host.to_string(), "xn--trke-2oa7j.com");

    let v4 = Host::parse("127.0.0.1")?;
    assert!(matches!(v4, Host::Ipv4(_)));
    let v6 = Host::parse("[::1]")?;
    assert!(matches!(v6, Host::Ipv6(_)));
    Ok(())
}

#[test]
fn owned_url_without_std_only_apis() -> Result<(), sorug::ParseError> {
    use sorug::Url;

    fn parse_owned(input: &str) -> Result<Url<'static>, sorug::ParseError> {
        Url::parse(input).map(Url::into_owned)
    }

    let url = parse_owned("https://example.com/a")?;
    assert_eq!(url.as_str(), "https://example.com/a");
    assert_eq!(url.backing().as_str(), "https://example.com/a");
    Ok(())
}

#[cfg(feature = "serde")]
#[test]
fn serde_href_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    use serde_json::json;
    use sorug::Url;

    let url = Url::parse("https://example.com/a")?.into_owned();
    let v = serde_json::to_value(&url)?;
    assert_eq!(v, json!("https://example.com/a"));
    let back: Url = serde_json::from_value(v)?;
    assert_eq!(back.as_str(), "https://example.com/a");
    Ok(())
}

#[cfg(feature = "http")]
#[test]
fn http_uri_bridge() -> Result<(), Box<dyn std::error::Error>> {
    use http::Uri;
    use sorug::Url;

    let url = Url::parse("https://example.com/api")?;
    let uri: Uri = url.to_uri()?;
    let back = sorug::uri_to_url(&uri)?;
    assert_eq!(back.as_str(), "https://example.com/api");
    Ok(())
}
