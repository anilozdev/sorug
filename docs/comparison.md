# Comparing sorug with other Rust WHATWG URL crates

Measured **2026-12-19** with `rustc 1.100.1 (20ddd0171 2026-11-25)` on the fixtures in this repository. Versions are the ones in `Cargo.lock` for that run.

urltestdata.json (987 cases): sorug 0.6.7 987/987, url 2.5.9 928/987, ada-url 4.0.0 987/987

toascii.json parser (87 cases): sorug 0.6.7 87/87, url 2.5.9 80/87, ada-url 4.0.0 87/87

toascii.json host setter (87 cases): sorug 0.6.7 87/87, url 2.5.9 80/87, ada-url 4.0.0 87/87

toascii.json hostname setter (87 cases): sorug 0.6.7 87/87, url 2.5.9 80/87, ada-url 4.0.0 87/87

`url` (servo/rust-url) is the mature default in the Rust ecosystem. `ada-url` matched sorug on these fixtures. The sections below separate measured behavior from crate metadata.

## How the numbers were produced

`cargo run --example wpt_compare` reads `tests/urltestdata.json` and `tests/toascii.json` and scores three parsers. The example is dev-only: `url` and `ada-url` are dev-dependencies, and `examples/wpt_compare.rs` is in the package `exclude` list, so it does not ship in the published crate.

`urltestdata.json` was last changed in commit `7539773` (2026-12-15). `toascii.json` was last changed in commit `58d0c8e` (2026-10-04). The file has 987 case objects and 146 comment strings; the 87 toascii cases are the non-comment entries. Those denominators are the same ones the in-tree harnesses count (`tests/wpt.rs`, `tests/wpt_toascii.rs`).

For each `urltestdata` success case the example compares `href`, `protocol`, `username`, `password`, `host`, `hostname`, `port`, `pathname`, `search`, `hash`, `origin` when present, and `searchParams` when the fixture has a string. `searchParams` is produced by parsing the candidate's `search` (without a leading `?`) with `sorug::SearchParams`, which is the serializer the in-tree harness uses. Failure cases must fail, including the `relativeTo` and absolute-failure checks from `tests/wpt.rs`.

Component strings for `url` 2.5.9 come from `url::quirks`. That module's `search` and `hash` helpers report a lone `?` or `#` as `""`, which is what these fixtures expect. `ada-url` 4.0.0 already exposes WHATWG-shaped getters (`href`, `protocol`, `host`, `hostname`, and the rest). sorug on this run scored 987/987 and 87/87, matching the in-tree tests, which is the check that the harness is aligned with them.

`toascii.json` follows `tests/wpt_toascii.rs`: parse `https://{input}/x` and compare `hostname` to `output` (`null` means the URL must fail). The same input is applied with the host setter and the hostname setter; on failure the hostname must stay `x`.

The example also prints a coarse bucket for each failure line. On this run `url` 2.5.9's 59 `urltestdata` failures were:

| Bucket | Count |
| --- | ---: |
| `file` URL `href` | 35 |
| drive-letter segment on a non-file URL | 1 |
| opaque-path space encoding | 5 |
| backslash in a non-special URL | 3 |
| rejected `xn--` host | 8 |
| rejected scheme-relative reference | 7 |

The 44 `href` mismatches are the first four rows. The 15 `unexpected_failure` rows are inputs the fixture accepts and `url` rejects: eight `xn--` hosts (`http://a.b.c.xn--pokxncvks` and case variants, `file://xn--/p`, `https://xn--/`) and seven `///...` references against an `http:` base. File mismatches include Windows drive `|` left un-normalized (`file:///w|/m` vs `file:///w:/m`) and slash/host differences such as `file:////` vs `file:///`. Opaque-path cases keep a space that the fixture percent-encodes (`non-special:opaque  ?hi`). The three backslash cases are relative inputs against `foo://foo/a`.

The seven `toascii` failures are the same inputs for the parser and both setters. The fixture expects the hostname to stay the input; `url` rejects the URL (the setter leaves `x`):

- `xn--a`
- `xn--a.xn--zca`
- `xn--ls8h=`
- `xn--1ug.example`
- `xn--a-yoc`
- `xn--zn7c.com`
- `xn--0.com`

`ada-url` 4.0.0 had zero failures on every table above. That is this fixture set, not a claim about future upstream WPT.

## Metadata

Sources are the published crate files named in the table, plus crates.io API responses fetched 2026-12-12. Download counts and reverse-dependency totals move; they are a snapshot, not a ranking that this repo updates.

| | sorug 0.6.7 | `url` 2.5.9 | `ada-url` 4.0.0 |
| --- | --- | --- | --- |
| WHATWG `urltestdata` on these fixtures | 987/987 | 928/987 | 987/987 |
| WHATWG `toascii` parser / host / hostname | 87/87, 87/87, 87/87 | 80/87, 80/87, 80/87 | 87/87, 87/87, 87/87 |
| `unsafe` in published `src/` | 0 lines; `unsafe_code = "forbid"` | 1 line (`from_utf8_unchecked` on ASCII digits in `parser.rs`) | 81 lines, FFI into C++ |
| `no_std` | `default-features = false` (`alloc`). No C toolchain | Crate is `#![no_std]`; `default = ["std"]`. Dependencies request `alloc`. No separate `alloc` feature on `url` itself | `no-default-features` selects `no_std`. Default `bundled` still compiles C++ with the `cc` crate |
| MSRV | `rust-version = "1.85"`, edition 2024 | `rust-version = "1.63"`, edition 2018 | No `rust-version` field. `edition = "2024"` (Rust 1.85 or newer) |
| IDNA / Unicode | Vendored Unicode **17.0.0** (`data/ucd/UNICODE_VERSION`), in-tree Punycode and UTS #46. No `idna` crate | `idna` 1.1.0 via `idna_adapter` 1.2.1 (ICU4X). `icu_normalizer` 2.1.1 and `icu_normalizer_data` 2.1.1. That data's README says it was generated with CLDR 48.0.0 and ICU `release-78.1rc`. [CLDR 48](https://cldr.unicode.org/downloads/cldr-48) (2025-10-29) says the release was updated for Unicode 17 | Bundled ada `ADA_VERSION` `"4.0.0"`. Crate docs say it supports UTS #46. The published sources do not name a Unicode revision; `ada.h` mentions the Unicode 15.0.0 mapping-table URL only as an example of where tables are published |
| Features | `std` (default), `serde`, `http` (`http` implies `std`) | `std` (default), `serde`, `debugger_visualizer`, `expose_internals` | `std` and `bundled` (default), `serde` (implies `std`), `libcpp` |
| FFI | `sorug-ffi` in `ffi/`, `publish = false`, `unsafe_code = "allow"`. C ABI (`sorug.h`) | Rust API only. Published `include` is `src/`, licenses, README, and tests | Public API is Rust. Implementation is `unsafe` FFI to bundled C++ (`deps/ada.cpp`, `ada.h`) |
| Parse errors | `ParseError::Failure` and `ParseError::InputTooLong` | 10 `ParseError` variants, including `IdnaError`, `InvalidIpv6Address`, `RelativeUrlWithoutBase`, `Overflow` | `ParseUrlError<Input>` holds the rejected input |
| crates.io downloads (total / recent) | 3,088 / 2,737 | 1,197,917,693 / 329,340,334 | 544,435 / 334,369 |
| crates.io reverse dependencies (`meta.total`) | 0 | 19,612 | 7 |
| First published | 2026-08-01 | 2014-11-14 | 2023-05-10 |

`recent_downloads` is the crates.io field of that name. Reverse-dependency `meta.total` counts dependency edges the API returns (the `url` payload's first entry was reqwest 0.13.5 depending on `url` `^2.4`), not a hand-counted list of unique crates.

## Where `url` is the better fit

- Age and adoption. `url` has been published since 2014 and has four orders of magnitude more downloads and reverse dependencies than sorug. reqwest 0.13.5 depends on it. Choosing `url` is the compatible choice for existing Rust HTTP stacks.
- Lower declared MSRV (`1.63` versus sorug's `1.85`).
- Richer `ParseError`. Callers can match `InvalidIpv4Address` or `RelativeUrlWithoutBase` instead of a single `Failure`.
- `no_std` + `alloc` is already there, without a C++ build step.

The 59 `urltestdata` gaps and 7 `toascii` gaps above are real on these fixtures. They are also a minority of the suite (928/987 and 80/87). Several are long-standing `file:` and IDNA differences; this repo tracks related rust-url differentials in [differential-allowlist.md](differential-allowlist.md).

## Where `ada-url` matches, and what it costs

On this fixture set `ada-url` 4.0.0 scored the same as sorug: 987/987 and 87/87. The crate's own docs say Ada is the default URL parser of Node.js since Node 18.16.0 and that it supports UTS #46. Those sentences are the project's claim; the pass counts above are the measurement.

The Rust crate compiles and links C++ (`cc` build-dependency, `links = "ada-url"`). Its `src/` contains 81 `unsafe` lines. `no_std` does not remove that native library. There is no `rust-version` field; edition 2024 means Rust 1.85 or newer to compile it.

## Other crates

A crates.io search for `whatwg url` on 2026-12-12 also returned smaller parsers. They were not run through this harness. Download totals from that search response: `southstar-url` 356, `parsec-url` 90, `verilith-url` 6, `torajs-url` 2. `url-pattern` describes itself as an incomplete URL Pattern implementation and is a different API.

## Honest Limits

This section restates measurements already on this page and in the README. It does not add a new benchmark.

| Topic | Recorded fact |
| --- | --- |
| WHATWG fixtures (2026-12-19 run) | sorug 987/987 and 87/87; ada-url 4.0.0 the same; url 2.5.9 928/987 and 80/87 |
| `unsafe` in published parser `src/` | sorug 0 lines (`forbid`); url 1 line; ada-url 81 lines plus C++ |
| `no_std` | sorug: `default-features = false`, no C toolchain. ada-url `no_std` still links the native library |
| MSRV | sorug `1.85`; url `1.63`; ada-url has no `rust-version` field (edition 2024) |
| crates.io snapshot 2026-12-12 | sorug 3,088 downloads / 0 reverse deps; url 1,197,917,693 / 19,612; ada-url 544,435 / 7 |
| Parse errors | sorug: `Failure`, `InputTooLong`. url: 10 variants |
| Speed | README Criterion table is 2026-08-07 and machine-specific; 1.0 freezes new perf work |
| Release | sorug is 0.6.7; 1.0 waits on [1.0-gate.md](1.0-gate.md) |

`url` is the better fit when an existing stack already depends on it, when MSRV 1.63 matters, or when callers match specific `ParseError` variants. ada-url matches this fixture set and is the Node.js parser; the Rust crate still builds C++.

## Speed

This document does not report a new benchmark. The README's Criterion table is from 2026-08-07 and is labeled there as machine-specific. The [1.0 gate](1.0-gate.md) freezes performance work, so this comparison does not re-time the parsers.

## Reproduce

```bash
cargo run --example wpt_compare
```

The example prints pass counts, failure fields, buckets, and the `Cargo.lock` versions of `sorug`, `url`, `ada-url`, `idna`, `idna_adapter`, and the ICU4X crates.
