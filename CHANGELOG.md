# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- CI, fuzz-smoke, WPT freshness, and the informational bench job now set
  `timeout-minutes`, and pull-request CI / fuzz-smoke runs cancel when a newer
  commit lands. A hung nightly or `cargo-fuzz` install fails the day instead of
  sitting until GitHub's 6-hour default. Parser behavior is unchanged.
- The MSRV job now also runs `cargo test -p sorug-ffi` on Rust 1.85. Library
  `cargo test` stays on stable: `ada-url` 4.0.0's `build.rs` uses let-chains
  that rustc 1.85 rejects. The declared library MSRV is still compile-checked.
- CI merge gate now also runs on a daily schedule (`08:00` UTC) against `main`,
  so clippy, MSRV, semver-checks, cargo-deny, and wasm stay checked on idle
  freeze days. Parser behavior is unchanged.
- Daily `fuzz-smoke` uploads `fuzz/artifacts/` and `fuzz/corpus/` when a run
  fails, so a 1.0-clock crash can be reproduced from the saved input. Parser
  behavior and fuzz duration are unchanged.
- CI now runs `cargo test --doc --workspace --all-features`. `--all-targets`
  skips rustdoc examples, so the public `PathSegmentsMut` and `QueryPairsMut`
  doctests were previously unchecked on the merge gate.
- 1.0 gate and fixture restore now treat WPT `toascii.json` as a first-class
  freeze input (87/87), matching the README badge. `build.rs` downloads the
  file when it is missing, the same way it already restores parser and setter
  fixtures.
- Document the 2026-12-25 Node 22 vs ada-url 4 split on Sidetic / Garay
  singleton IDNA labels. Parser behavior is unchanged; regression lock in
  `tests/fuzz_regressions.rs`.

- WPT parser fixture count is 987/987 after the 2026-12-15 `urltestdata.json`
  refresh. README badges, `docs/1.0-gate.md`, and the measured comparison now
  match the in-tree fixtures (`url` 2.5.9 scores 928/987 on the same set).
- Fuzz lockfile: bump `url` 2.5.8 → 2.5.9 (RUSTSEC-2026-0592) and refresh
  yanked `serde` 1.0.229 packages used by the differential harness.
- CI `cargo-deny` now also checks advisories on the separate `fuzz/` lockfile.
- CI runs `cargo-semver-checks` on the published `sorug` crate (`all-features`)
  against the latest crates.io release, matching the 1.0 API snapshot gate.

### Fixed

- IDNA CheckBidi now treats U+0640 ARABIC TATWEEL as strong RTL. Its Unicode
  script is Common, but Bidi_Class is AL, so RFC 5893 / Node / ada accept
  labels that start or end with tatweel. Weekly fuzz-long 2026-12-21 crashed
  on `ws:///x\t n--…%E1%80%8B…` because ACE validation decoded a tatweel-led
  Arabic label and sorug rejected the host. Regression:
  `tests/fuzz_regressions.rs`.
- Non-special URL port state now rejects `\` instead of treating it as a path
  delimiter. WHATWG ends a port on `\` only for special schemes. Crash input
  `w://&Xs:\\:3` (fuzz-smoke after the rust-url 2.5.9 oracle bump) previously
  serialized as `w://&Xs/\:3`; Node, ada, and rust-url 2.5.9 reject it.
  Regression: `tests/fuzz_regressions.rs`.
- IDNA simple-identity fast path no longer skips UTS #46 mapping for kana
  that the mapping table marks `mapped`. U+309F (hiragana yori) and U+30FF
  (katakana koto) are mapped before Punycode; U+309B / U+309C (voiced sound
  marks) are rejected. Regression: fuzz-smoke input `file://c%E3%82%9f1`
  (2026-11-04), which previously serialized as `file://xn--c1-7f4a/` instead
  of `file://xn--c1-8d4ai/`.

## [0.6.7] - 2026-12-02

### Fixed

- Fuzz differential: generalize the rust-url IDNA allowlist from ZWNJ-only to
  UTS #46 ignored / joiner format chars (`is_known_rust_url_format_char_idna`).
  Covers ACE labels littered with percent-encoded ZWSP (`U+200B`) and related
  ignored characters that Node/ada reject while rust-url accepts — triage for
  fuzz-long `url_fuzz` crash `crash-b3a13a9340e3b27770561e5dea09a03f1a8d593f`
  (2026-11-30). Regression locks in `tests/fuzz_regressions.rs`.

## [0.6.6] - 2026-10-27

### Fixed

- IDNA: Cherokee capital code points (`U+13A0..=U+13F5`) are canonical in UTS #46
  (small letters map up to them), so they are no longer flagged as "needs map"
  in `ace_label_is_valid`. Fixes a differential panic where a percent-encoded
  zero-width space collapsed an input label into an `xn--` ACE label that
  rust-url accepted but sorug rejected.
- Formatting: ran `cargo fmt` so CI's format check passes.

## [0.6.5] - 2026-10-04

### Fixed

- Setters now panic (`URL length exceeds u32 limit`) if the mutation causes the
  serialized URL length to exceed 4 GiB (`u32::MAX`). Previously, they silently
  corrupted internal offsets to `NONE`.
- FFI: Component getters (like `sorug_hostname` or `sorug_username`) now return
  a static pointer (`""`) rather than a potentially dangling pointer when the
  component is empty.
- Avoided unnecessary string allocations in `set_host` and `set_port_str`.


## [0.6.4] - 2026-10-04

### Fixed

- IDNA: `xn--` labels in hosts that go through the UTS #46 path (any
  non-ASCII label present) are now validated per UTS #46 v16 — the label must
  be ASCII, decode as Punycode, contain a non-ASCII code point, and decode to
  a valid, NFC, already-mapped label. Previously `xn--tešla` serialized as
  `xn--xn--tela-bxb` and `xn--a.ß` was accepted. All-ASCII hosts are
  unchanged (`xn--a` still passes through, per WPT).
- IDNA: forbidden domain code points are checked after NFC, so
  `<` + U+00AD + U+0338 now maps to `xn--gdh` (≮) instead of failing.

### Added

- Vendored WPT `toascii.json` with a parser + `host`/`hostname` setter
  harness (`tests/wpt_toascii.rs`, 87/87); `scripts/refresh-wpt.sh` fetches it.

## [0.6.3] - 2026-10-04

### Fixed

- `PathSegmentsMut::pop` / `pop_if_empty` on non-special anarchist URLs now
  drop the `/.` marker once the path no longer starts with `//`. Previously
  `foo:/.//b` + `pop()` serialized `foo:/./`, which re-parses as `foo:/`.
- `Url::parse*` returns `ParseError::InputTooLong` when the *serialized* URL
  (after percent-encoding growth) would not fit the `u32` offset space,
  instead of truncating offsets and risking getter panics on multi-GiB input.
- FFI: `sorug_origin` no longer mutates the handle through a shared getter
  (data race when called concurrently with other getters). The origin cache
  is now a `OnceLock`; the C signature takes `const SorugUrl *` (source
  compatible).

### Docs

- FFI `sorug_parse*` safety docs match behavior (null / invalid UTF-8 return
  null); `sorug_hostname` simplified (behavior unchanged).

## [0.6.2] - 2026-08-09

### Fixed

- `PathSegmentsMut::push` / `extend` on `file:` now normalize a leading Windows
  drive letter `|` → `:` (same as the basic URL parser). Previously
  `file:` + `push("h|")` serialized `file:///h|`, which re-parsed as
  `file:///h:` and failed weekly `url_mutate_fuzz` round-trip (2026-08-08).

### Changed

- Idempotent fast paths on `set_host` / `set_hostname` (non-empty match) and a
  broader `set_pathname` skip when the leading `/` is omitted or empty→`/`.
- WPT parser harness asserts `relativeTo` (`non-opaque-path-base` / `any-base`)
  and absolute-failure cases against hierarchical bases.

### Added

- Integration DX tests (`make_relative`, value-aware `SearchParams`, serde href).
- Criterion benches: `set_hostname` idempotent, `path_segments` push.

### Docs

- Cookbook path / file drive note; differential allowlist + 1.0-gate progress;
  Unicode 18 gate unchanged (stay on UCD 17.0.0).

## [0.6.1] - 2026-08-08

### Fixed

- Punycode ACE encoding no longer fails when the ASCII form exceeds 128 octets
  or when a label has more than 256 code points. WHATWG `beStrict = false`
  (Node/ada) accepts long labels; the former stack / code-point caps caused
  daily fuzz-smoke differential panics on oversized IDN hosts. Typical labels
  still encode on the stack; longer forms spill to the heap.
- `Url::set_host("")` now rejects when a password is present (same as
  `set_hostname`), avoiding unparseable `scheme://:password@` serializations.
- `PathSegmentsMut::clear` drops the non-special anarchist `/.` marker so
  cleared hrefs round-trip (`gi:/` instead of `gi:/./`).

### Changed

- Idempotent fast paths on `set_pathname` / `set_search` / `set_hash` /
  `set_scheme` / `set_port` / `set_password` when the component is already
  equal (skip CoW + reparse / authority surgery).
- `SchemeType` / default-port helpers live in `parser/scheme.rs` (behavior unchanged).

### Added

- FFI: `sorug_make_relative` + `sorug_string_free` (heap relative ref; pin GitHub
  Release tags). SearchParams / file-path stay Rust-only.
- Criterion peer mutate group and batch parse throughput benches.
- CI: wasm32 lib `cfg(test)` compile smoke (no WASI / ada-url).
- Fuzz regression for long ACE host with percent-encoded non-ASCII (`%C3%A9`).

### Docs

- Differential allowlist inventory: `docs/differential-allowlist.md`.
- Cookbook: relative resolution, opaque origins, file URLs, lifetimes,
  reqwest/hyper notes + rust-url divergence pointer.
- Unicode 18 refresh gate documented in `data/ucd/README.md` (not ready yet).
- 1.0-gate progress + freeze readiness procedure (no 1.0 cut yet).

## [0.6.0] - 2026-08-07

### Changed

- IDNA membership tables refreshed to **Unicode UCD 17.0.0** (`./scripts/refresh-ucd.sh`).
- Node-aligned Arabic Extended-C mix checks for newly-valid U+10EC5..=U+10EC7 (reject mixes with classic Arabic / historic RTL).

## [0.5.0] - 2026-08-07

### Added

- SearchParams value-aware `has` / `delete` and WHATWG-aligned `size` accessor.
- WPT harness asserts for `origin` and `searchParams` when present in fixtures.
- Mutation/setter fuzz target, daily fuzz smoke, and weekly long fuzz workflow.
- FFI `set_username` / `set_password` / `set_host`.
- Ecosystem cookbook (`serde`, `http::Uri`, `no_std`, rust-url migration, file paths).
- Semver and MSRV policy documented in README; public API audit decisions locked for the 1.0 path.
- CI: MSRV 1.85, wasm `no_std` check, `cargo test --no-default-features`, clippy `-D warnings`, cargo-deny, informational Criterion job.
- `scripts/refresh-wpt.sh` and weekly WPT freshness workflow.
- `scripts/refresh-ucd.sh` supports Unicode 17+ IdnaMappingTable layout (`Public/<ver>/idna/`).

### Changed

- Fast-path ASCII parse tuned toward ada parity (no `unsafe`).
- Criterion benches cover setters, `join`, SearchParams mutation, and href round-trip.

## [0.4.0] - 2026-08-04

### Added

- `Url::from_file_path` / `from_directory_path` / `to_file_path` (`std`, supported platforms).
- Unique opaque origins: `Origin::Opaque(OpaqueOrigin)`, `Origin::new_opaque()`.
- `Url::set_ip_host` / `Url::socket_addrs`.
- `SearchParams::sort`, `Url::parse_with_params`.
- FFI: `join`, origin getter, core setters; GitHub Release binaries for linux-x86_64, macos-aarch64, windows-x86_64.
- crates.io Trusted Publishing (OIDC) via `.github/workflows/publish.yml`.

### Changed

- **Breaking:** `Origin::Opaque` is now `Opaque(OpaqueOrigin)` with unique nonces — distinct opaque origins no longer compare equal. ASCII serialization remains `"null"`.

## [0.3.0] - 2026-08-03

### Added

- `Url::join` / `make_relative` / `path_segments` / `path_segments_mut` / `query_pairs` / `query_pairs_mut`.
- Public `Host` (`Domain` / `Ipv4` / `Ipv6`) with `Host::parse`.
- Optional features: `serde` (href string), `http` (`http::Uri` bridge; implies `std`).
- `no_std` + `alloc` via `default-features = false`.
- IDNA membership tables from vendored Unicode UCD + `data/idna_overlay.txt`.

### Changed

- Port API: `Url::set_port` takes `Option<u16>` (rust-url shape); quirks string setter is `set_port_str`.

## [0.2.0] - 2026-08-02

### Added

- WHATWG / WPT component setters (`set_href`, `set_protocol`, host/path/query/fragment, credentials).
- `SearchParams` and form-urlencoded helpers.
- `Origin` (tuple / opaque) with ASCII serialization.
- WPT setters suite: **278 / 278**.

## [0.1.1] - 2026-08-01

### Added

- IDNA range tables derived at build time; fuzz campaign lock-in.

## [0.1.0] - 2026-08-01

### Added

- Initial WHATWG URL parser with zero-copy CoW serialization.
- WPT parser suite: **891 / 891**.
- In-crate Punycode / UTS #46; SWAR + `memchr` delimiter scans.
- `forbid(unsafe_code)` on the main crate.

[Unreleased]: https://github.com/hocestnonsatis/sorug/compare/v0.6.7...HEAD
[0.6.7]: https://github.com/hocestnonsatis/sorug/compare/v0.6.6...v0.6.7
[0.6.6]: https://github.com/hocestnonsatis/sorug/compare/v0.6.5...v0.6.6
[0.6.5]: https://github.com/hocestnonsatis/sorug/compare/v0.6.4...v0.6.5
[0.6.4]: https://github.com/hocestnonsatis/sorug/compare/v0.6.3...v0.6.4
[0.6.3]: https://github.com/hocestnonsatis/sorug/compare/v0.6.2...v0.6.3
[0.6.2]: https://github.com/hocestnonsatis/sorug/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/hocestnonsatis/sorug/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/hocestnonsatis/sorug/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/hocestnonsatis/sorug/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/hocestnonsatis/sorug/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/hocestnonsatis/sorug/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/hocestnonsatis/sorug/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/hocestnonsatis/sorug/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/hocestnonsatis/sorug/releases/tag/v0.1.0
