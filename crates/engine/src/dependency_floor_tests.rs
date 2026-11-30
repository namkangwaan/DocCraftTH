//! Lockfile floors for two RustSec advisories that ride in through dependencies.
//!
//! RUSTSEC-2026-0592 is `url` <= 2.5.8 (`Url::origin` recurses on nested `blob:` URLs until the
//! thread stack overflows). RUSTSEC-2026-0620 is `curve25519-dalek` <= 5.0.0 (the AVX-512 IFMA
//! backend). The fixed releases are 2.5.9 and 5.1.0. `cargo test -p pdfcraft-engine --lib
//! dependency_floor` fails if `Cargo.lock` resolves either crate below that.

use std::path::Path;

const URL_FLOOR: (u64, u64, u64) = (2, 5, 9);
const DALEK_FLOOR: (u64, u64, u64) = (5, 1, 0);

/// `major.minor.patch` with no pre-release or build metadata. Anything else fails the floor.
fn numeric_version(version: &str) -> Option<(u64, u64, u64)> {
    if version.contains('-') || version.contains('+') {
        return None;
    }
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn meets_floor(version: &str, floor: (u64, u64, u64)) -> bool {
    numeric_version(version).is_some_and(|found| found >= floor)
}

/// `(name, version)` of every `[[package]]` in a lockfile. A package block that omits either
/// field is skipped; a non-package table is ignored.
fn package_versions(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut in_package = false;
    let mut name = None;
    let mut version = None;
    for line in text.lines() {
        let line = line.trim();
        if let Some(header) = line.strip_prefix("[[") {
            push_package(&mut out, in_package, &mut name, &mut version);
            in_package = header.starts_with("package]");
            continue;
        }
        if !in_package {
            continue;
        }
        if name.is_none()
            && let Some(value) = quoted_field(line, "name")
        {
            name = Some(value.to_owned());
        }
        if version.is_none()
            && let Some(value) = quoted_field(line, "version")
        {
            version = Some(value.to_owned());
        }
    }
    push_package(&mut out, in_package, &mut name, &mut version);
    out
}

fn quoted_field<'a>(line: &'a str, field: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(field)?.strip_prefix(" = \"")?;
    rest.strip_suffix('"')
}

fn push_package(out: &mut Vec<(String, String)>, in_package: bool, name: &mut Option<String>, version: &mut Option<String>) {
    let name = name.take();
    let version = version.take();
    if in_package && let (Some(name), Some(version)) = (name, version) {
        out.push((name, version));
    }
}

/// Versions of `crate_name` that are missing or below `floor`. An absent crate is reported as
/// missing so deleting the entry does not look like a pass.
fn below_floor(text: &str, crate_name: &str, floor: (u64, u64, u64)) -> Vec<String> {
    let found: Vec<String> = package_versions(text).into_iter().filter(|(name, _)| name == crate_name).map(|(_, version)| version).collect();
    if found.is_empty() {
        return vec!["<missing>".to_owned()];
    }
    found.into_iter().filter(|version| !meets_floor(version, floor)).collect()
}

#[test]
fn an_old_url_or_curve25519_dalek_fails_the_floor() {
    let old = "\
[[package]]
name = \"url\"
version = \"2.5.8\"

[[package]]
name = \"curve25519-dalek\"
version = \"5.0.0\"
";
    assert!(!below_floor(old, "url", URL_FLOOR).is_empty(), "url 2.5.8 is RUSTSEC-2026-0592");
    assert!(!below_floor(old, "curve25519-dalek", DALEK_FLOOR).is_empty(), "curve25519-dalek 5.0.0 is RUSTSEC-2026-0620");
}

#[test]
fn the_fixed_releases_and_a_later_patch_meet_the_floor() {
    let fixed = "\
[[package]]
name = \"url\"
version = \"2.5.10\"

[[package]]
name = \"curve25519-dalek\"
version = \"5.1.0\"
";
    assert!(below_floor(fixed, "url", URL_FLOOR).is_empty(), "2.5.10 is above 2.5.9");
    assert!(below_floor(fixed, "curve25519-dalek", DALEK_FLOOR).is_empty());
}

#[test]
fn a_second_vulnerable_copy_still_fails() {
    let mixed = "\
[[package]]
name = \"url\"
version = \"2.5.9\"

[[package]]
name = \"url\"
version = \"2.5.8\"
";
    let below = below_floor(mixed, "url", URL_FLOOR);
    assert_eq!(below.len(), 1, "{below:?}");
    assert!(below.iter().any(|version| version == "2.5.8"));
}

#[test]
fn committed_lockfile_keeps_url_and_curve25519_dalek_above_the_advisory_floors() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    let read = std::fs::read_to_string(&path);
    assert!(read.is_ok(), "reading {}", path.display());
    let text = read.unwrap_or_default();
    let url = below_floor(&text, "url", URL_FLOOR);
    let dalek = below_floor(&text, "curve25519-dalek", DALEK_FLOOR);
    assert!(url.is_empty(), "url is below 2.5.9 (RUSTSEC-2026-0592): {url:?}");
    assert!(dalek.is_empty(), "curve25519-dalek is below 5.1.0 (RUSTSEC-2026-0620): {dalek:?}");
}
