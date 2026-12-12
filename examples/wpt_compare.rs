//! Dev-only measurement: run the in-tree WPT fixtures against sorug, the `url`
//! crate, and `ada-url`.
//!
//! Not part of the published package (`Cargo.toml` `exclude`). `url` and
//! `ada-url` stay dev-dependencies of the library.
//!
//! ```text
//! cargo run --example wpt_compare --release
//! ```
//!
//! `urltestdata.json` checks match `tests/wpt.rs`: href, protocol, username,
//! password, host, hostname, port, pathname, search, hash, origin, and
//! `searchParams` when the fixture has a string. `search` / `hash` keep a lone
//! `?` or `#` (the `url::quirks` helpers collapse a one-character suffix).
//! `toascii.json` matches `tests/wpt_toascii.rs`.
//!
//! For the `url` crate, component strings come from `url::quirks`, whose
//! `search` / `hash` helpers match the WPT getter values (a lone `?` or `#`
//! in the serialization is reported as an empty string).

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::Command;

use serde::Deserialize;

const URLTESTDATA: &str = include_str!("../tests/urltestdata.json");
const TOASCII: &str = include_str!("../tests/toascii.json");
const LOCK: &str = include_str!("../Cargo.lock");

#[derive(Debug, Deserialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
enum UrlEntry {
    Comment(#[allow(dead_code)] String),
    Case(UrlCase),
}

#[derive(Debug, Deserialize)]
struct UrlCase {
    input: String,
    base: Option<String>,
    #[serde(default)]
    failure: Option<bool>,
    href: Option<String>,
    protocol: Option<String>,
    username: Option<String>,
    password: Option<String>,
    host: Option<String>,
    hostname: Option<String>,
    port: Option<String>,
    pathname: Option<String>,
    search: Option<String>,
    hash: Option<String>,
    origin: Option<String>,
    #[serde(default, rename = "relativeTo")]
    relative_to: Option<String>,
    #[serde(default, rename = "searchParams")]
    search_params: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
enum AsciiEntry {
    Comment(#[allow(dead_code)] String),
    Case(AsciiCase),
}

#[derive(Debug, Deserialize)]
struct AsciiCase {
    input: String,
    output: Option<String>,
}

struct Components {
    href: String,
    protocol: String,
    username: String,
    password: String,
    host: String,
    hostname: String,
    port: String,
    pathname: String,
    search: String,
    hash: String,
    origin: String,
}

struct Report {
    passed: usize,
    failed: usize,
    fields: BTreeMap<String, usize>,
    buckets: BTreeMap<&'static str, usize>,
    samples: Vec<String>,
}

impl Report {
    fn new() -> Self {
        Self {
            passed: 0,
            failed: 0,
            fields: BTreeMap::new(),
            buckets: BTreeMap::new(),
            samples: Vec::new(),
        }
    }

    fn ok(&mut self) {
        self.passed += 1;
    }

    fn fail(&mut self, field: &str, sample: String) {
        self.failed += 1;
        *self.fields.entry(field.to_owned()).or_insert(0) += 1;
        *self.buckets.entry(bucket(&sample)).or_insert(0) += 1;
        if self.samples.len() < 8 {
            self.samples.push(sample);
        }
    }
}

/// Coarse grouping of a failure line so a re-run prints the same buckets.
fn bucket(sample: &str) -> &'static str {
    if sample.contains("expected success") {
        if sample.contains("xn--")
            || sample.contains("XN--")
            || sample.contains("Xn--")
            || sample.contains("xN--")
        {
            return "rejected xn-- host";
        }
        return "rejected scheme-relative reference";
    }
    if sample.contains("non-special:opaque") {
        return "opaque-path space encoding";
    }
    if sample.contains("foo://") {
        return "backslash in non-special URL";
    }
    if sample.contains("abc://") {
        return "drive-letter segment on non-file URL";
    }
    if sample.contains("file:") || sample.contains("C|") || sample.contains("C:") {
        return "file URL href";
    }
    if sample.contains("toascii")
        || sample.contains("expected Some")
        || sample.contains("expected \"")
    {
        return "toascii hostname";
    }
    "other"
}

fn lock_version(name: &str) -> String {
    let needle = format!("name = \"{name}\"");
    let mut lines = LOCK.lines();
    while let Some(line) = lines.next() {
        if line.trim() == needle {
            if let Some(ver) = lines.next() {
                let ver = ver.trim();
                if let Some(v) = ver.strip_prefix("version = \"") {
                    return v.trim_end_matches('"').to_owned();
                }
            }
        }
    }
    String::from("unknown")
}

fn command_stdout(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|s| s.trim().to_owned())
        .unwrap_or_else(|| "unknown".to_owned())
}

fn search_params_of(search: &str) -> String {
    let query = search.strip_prefix('?').unwrap_or(search);
    sorug::SearchParams::parse(query).serialize()
}

fn check_success(got: &Components, case: &UrlCase) -> Result<(), String> {
    let mismatch = |field: &str, actual: &str, expected: &str| -> Result<(), String> {
        if actual == expected {
            Ok(())
        } else {
            Err(format!("{field}: expected {expected:?}, got {actual:?}"))
        }
    };
    let href = case.href.as_deref().ok_or("missing href")?;
    let protocol = case.protocol.as_deref().ok_or("missing protocol")?;
    let username = case.username.as_deref().ok_or("missing username")?;
    let password = case.password.as_deref().ok_or("missing password")?;
    let host = case.host.as_deref().ok_or("missing host")?;
    let hostname = case.hostname.as_deref().ok_or("missing hostname")?;
    let port = case.port.as_deref().ok_or("missing port")?;
    let pathname = case.pathname.as_deref().ok_or("missing pathname")?;
    let search = case.search.as_deref().ok_or("missing search")?;
    let hash = case.hash.as_deref().ok_or("missing hash")?;
    mismatch("href", &got.href, href)?;
    mismatch("protocol", &got.protocol, protocol)?;
    mismatch("username", &got.username, username)?;
    mismatch("password", &got.password, password)?;
    mismatch("host", &got.host, host)?;
    mismatch("hostname", &got.hostname, hostname)?;
    mismatch("port", &got.port, port)?;
    mismatch("pathname", &got.pathname, pathname)?;
    mismatch("search", &got.search, search)?;
    mismatch("hash", &got.hash, hash)?;
    if let Some(origin) = case.origin.as_deref() {
        mismatch("origin", &got.origin, origin)?;
    }
    if let Some(serde_json::Value::String(expected)) = case.search_params.as_ref() {
        mismatch("searchParams", &search_params_of(&got.search), expected)?;
    }
    Ok(())
}

fn relative_to(parse_ok: &dyn Fn(&str) -> bool, input: &str, kind: &str) -> Result<(), String> {
    const HIERARCHICAL: &[&str] = &[
        "http://example.org/foo/bar",
        "https://example.org/foo/bar",
        "file:///tmp/x",
        "ws://example.org/x",
        "ftp://example.org/x",
    ];
    const OPAQUE: &[&str] = &["mailto:user@example.org", "data:text/plain,hi"];
    match kind {
        "non-opaque-path-base" => {
            if !HIERARCHICAL.iter().any(|base| parse_ok(base)) {
                return Err("relativeTo=non-opaque-path-base: no hierarchical success".into());
            }
            if let Some(base) = OPAQUE.iter().find(|base| parse_ok(base)) {
                return Err(format!(
                    "relativeTo=non-opaque-path-base parsed against {base}"
                ));
            }
            Ok(())
        }
        "any-base" => {
            if !HIERARCHICAL.iter().any(|base| parse_ok(base)) {
                return Err("relativeTo=any-base: no hierarchical success".into());
            }
            if !OPAQUE.iter().any(|base| parse_ok(base)) {
                return Err("relativeTo=any-base: no opaque-path success".into());
            }
            Ok(())
        }
        other => Err(format!("unknown relativeTo {other:?}")),
    }
    .map_err(|err| format!("{err} for <{input}>"))
}

fn field_of(err: &str) -> &str {
    err.split(':').next().unwrap_or("mismatch")
}

trait Engine {
    fn parse(&self, input: &str, base: Option<&str>) -> Result<Components, ()>;
    fn set_host_hostname(&self, setter: &str, input: &str) -> String;
}

struct Sorug;
struct RustUrl;
struct Ada;

fn sorug_parts(url: &sorug::Url<'_>) -> Components {
    Components {
        href: url.href().to_owned(),
        protocol: url.protocol().to_owned(),
        username: url.username().to_owned(),
        password: url.password().to_owned(),
        host: url.host_with_port().to_owned(),
        hostname: url.hostname().to_owned(),
        port: url.port_str(),
        pathname: url.pathname().to_owned(),
        search: url.search().to_owned(),
        hash: url.hash().to_owned(),
        origin: url.origin().serialized(),
    }
}

impl Engine for Sorug {
    fn parse(&self, input: &str, base: Option<&str>) -> Result<Components, ()> {
        let base_url = match base {
            Some(base) => Some(sorug::Url::parse(base).map_err(|_| ())?),
            None => None,
        };
        sorug::Url::parse_with_base(input, base_url.as_ref())
            .map(|url| sorug_parts(&url))
            .map_err(|_| ())
    }

    fn set_host_hostname(&self, setter: &str, input: &str) -> String {
        let mut url = sorug::Url::parse("https://x/x").expect("base");
        let _ = match setter {
            "host" => url.set_host(input),
            _ => url.set_hostname(input),
        };
        url.hostname().to_owned()
    }
}

fn rust_url_parts(url: &url::Url) -> Components {
    Components {
        href: url::quirks::href(url).to_owned(),
        protocol: url::quirks::protocol(url).to_owned(),
        username: url::quirks::username(url).to_owned(),
        password: url::quirks::password(url).to_owned(),
        host: url::quirks::host(url).to_owned(),
        hostname: url::quirks::hostname(url).to_owned(),
        port: url::quirks::port(url).to_owned(),
        pathname: url::quirks::pathname(url).to_owned(),
        // Same collapse as the WPT `search` / `hash` getters and as sorug:
        // a serialization that is only "?" or "#" is reported as "".
        search: url::quirks::search(url).to_owned(),
        hash: url::quirks::hash(url).to_owned(),
        origin: url::quirks::origin(url),
    }
}

impl Engine for RustUrl {
    fn parse(&self, input: &str, base: Option<&str>) -> Result<Components, ()> {
        let parsed = match base {
            Some(base) => {
                let base = url::Url::parse(base).map_err(|_| ())?;
                url::Url::options().base_url(Some(&base)).parse(input)
            }
            None => url::Url::parse(input),
        };
        parsed.map(|url| rust_url_parts(&url)).map_err(|_| ())
    }

    fn set_host_hostname(&self, setter: &str, input: &str) -> String {
        let mut url = url::Url::parse("https://x/x").expect("base");
        let _ = match setter {
            "host" => url::quirks::set_host(&mut url, input),
            _ => url::quirks::set_hostname(&mut url, input),
        };
        url::quirks::hostname(&url).to_owned()
    }
}

fn ada_parts(url: &ada_url::Url) -> Components {
    Components {
        href: url.href().to_owned(),
        protocol: url.protocol().to_owned(),
        username: url.username().to_owned(),
        password: url.password().to_owned(),
        host: url.host().to_owned(),
        hostname: url.hostname().to_owned(),
        port: url.port().to_owned(),
        pathname: url.pathname().to_owned(),
        search: url.search().to_owned(),
        hash: url.hash().to_owned(),
        origin: url.origin(),
    }
}

impl Engine for Ada {
    fn parse(&self, input: &str, base: Option<&str>) -> Result<Components, ()> {
        ada_url::Url::parse(input, base)
            .map(|url| ada_parts(&url))
            .map_err(|_| ())
    }

    fn set_host_hostname(&self, setter: &str, input: &str) -> String {
        let mut url = ada_url::Url::parse("https://x/x", None).expect("base");
        let _ = match setter {
            "host" => url.set_host(Some(input)),
            _ => url.set_hostname(Some(input)),
        };
        url.hostname().to_owned()
    }
}

fn catch_parse(engine: &dyn Engine, input: &str, base: Option<&str>) -> Result<Components, ()> {
    match catch_unwind(AssertUnwindSafe(|| engine.parse(input, base))) {
        Ok(result) => result,
        Err(_) => Err(()),
    }
}

fn run_url_case(engine: &dyn Engine, case: &UrlCase, report: &mut Report) {
    let name = match &case.base {
        Some(base) => format!("<{}> against <{base}>", case.input),
        None => format!("<{}>", case.input),
    };
    let result = catch_parse(engine, &case.input, case.base.as_deref());
    if case.failure == Some(true) {
        if result.is_ok() {
            report.fail(
                "unexpected_success",
                format!("{name}: expected failure, got a URL"),
            );
            return;
        }
        if let Some(kind) = case.relative_to.as_deref() {
            let parse_ok = |base: &str| catch_parse(engine, &case.input, Some(base)).is_ok();
            if let Err(err) = relative_to(&parse_ok, &case.input, kind) {
                report.fail("relativeTo", format!("{name}: {err}"));
            } else {
                report.ok();
            }
            return;
        }
        if case.base.is_none() {
            let hierarchical = "https://example.org/foo/bar";
            if catch_parse(engine, &case.input, Some(hierarchical)).is_ok() {
                report.fail(
                    "absolute_failure",
                    format!("{name}: parsed against a hierarchical base"),
                );
                return;
            }
        }
        report.ok();
        return;
    }
    match result {
        Err(()) => report.fail("unexpected_failure", format!("{name}: expected success")),
        Ok(got) => match check_success(&got, case) {
            Ok(()) => report.ok(),
            Err(err) => {
                let field = field_of(&err).to_owned();
                report.fail(&field, format!("{name}: {err}"));
            }
        },
    }
}

fn run_urltestdata(engine: &dyn Engine, cases: &[UrlCase]) -> Report {
    let mut report = Report::new();
    for case in cases {
        run_url_case(engine, case, &mut report);
    }
    report
}

fn run_toascii(engine: &dyn Engine, cases: &[AsciiCase]) -> (Report, Report, Report) {
    let mut parser = Report::new();
    let mut host = Report::new();
    let mut hostname = Report::new();
    for case in cases {
        let href = format!("https://{}/x", case.input);
        let got = catch_parse(engine, &href, None)
            .ok()
            .map(|parts| parts.hostname);
        if got == case.output {
            parser.ok();
        } else {
            parser.fail(
                "hostname",
                format!("{:?}: expected {:?}, got {got:?}", case.input, case.output),
            );
        }
        for (setter, report) in [("host", &mut host), ("hostname", &mut hostname)] {
            let actual = match catch_unwind(AssertUnwindSafe(|| {
                engine.set_host_hostname(setter, &case.input)
            })) {
                Ok(value) => value,
                Err(_) => String::from("<panic>"),
            };
            let expected = case.output.clone().unwrap_or_else(|| "x".to_owned());
            if actual == expected {
                report.ok();
            } else {
                report.fail(
                    setter,
                    format!("{:?}: expected {expected:?}, got {actual:?}", case.input),
                );
            }
        }
    }
    (parser, host, hostname)
}

fn print_report(label: &str, report: &Report, total: usize) {
    println!(
        "{label}: {}/{} passed, {} failed",
        report.passed, total, report.failed
    );
    if report.failed > 0 {
        for (field, count) in &report.fields {
            println!("  {field}: {count}");
        }
        for (bucket, count) in &report.buckets {
            println!("  bucket {bucket}: {count}");
        }
        for sample in &report.samples {
            println!("  sample: {sample}");
        }
    }
}

fn main() {
    let url_entries: Vec<UrlEntry> =
        serde_json::from_str(URLTESTDATA).expect("urltestdata.json must parse");
    let mut comments = 0usize;
    let mut cases = Vec::new();
    for entry in url_entries {
        match entry {
            UrlEntry::Comment(_) => comments += 1,
            UrlEntry::Case(case) => cases.push(case),
        }
    }
    let ascii_entries: Vec<AsciiEntry> =
        serde_json::from_str(TOASCII).expect("toascii.json must parse");
    let ascii_cases: Vec<AsciiCase> = ascii_entries
        .into_iter()
        .filter_map(|entry| match entry {
            AsciiEntry::Comment(_) => None,
            AsciiEntry::Case(case) => Some(case),
        })
        .collect();

    println!("date: {}", command_stdout("date", &["-u", "+%Y-%m-%d"]));
    println!("rustc: {}", command_stdout("rustc", &["--version"]));
    println!(
        "versions: sorug {} | url {} | ada-url {} | idna {} | idna_adapter {} | icu_normalizer {} | icu_normalizer_data {} | icu_properties {}",
        lock_version("sorug"),
        lock_version("url"),
        lock_version("ada-url"),
        lock_version("idna"),
        lock_version("idna_adapter"),
        lock_version("icu_normalizer"),
        lock_version("icu_normalizer_data"),
        lock_version("icu_properties"),
    );
    println!(
        "urltestdata.json: {} cases, {comments} comments",
        cases.len()
    );
    println!("toascii.json: {} cases", ascii_cases.len());

    let engines: [(&str, &dyn Engine); 3] =
        [("sorug", &Sorug), ("url", &RustUrl), ("ada-url", &Ada)];
    for (name, engine) in engines {
        println!("--- {name} ---");
        let report = run_urltestdata(engine, &cases);
        print_report("urltestdata", &report, cases.len());
        let (parser, host, hostname) = run_toascii(engine, &ascii_cases);
        print_report("toascii-parser", &parser, ascii_cases.len());
        print_report("toascii-set_host", &host, ascii_cases.len());
        print_report("toascii-set_hostname", &hostname, ascii_cases.len());
    }
}
