//! DocCraftTH fork: Download in the update dialogs gets the new release's Windows installer itself.
//!
//! oPDF ships unsigned, so craft-update never installs an update on Windows: it offers
//! Download, which opens the release's page. On Windows this module turns that into the link of
//! the release's own x64 MSI, so the browser downloads the right file and the user runs it.
//! Fork releases name it `opdf-<version>-windows-x64.msi` (`dthframe-` up to 0.23.2), with the tag's `+dth.N` packaged
//! as a fourth number (`0.23.2+dth.1` → `0.23.2.1`, `packaging/windows/package.ps1`). craft-update
//! picks assets by its own `pdfcraft` stem and never links one, so the fork picks it here.
//! The link must pass craft-update's own check: it is this release's download in the fork's
//! repository. Otherwise the release page opens as before.

use craft::update::release::{Asset, Release};

use crate::UPDATE_APP;

/// The MSI versions a fork release's file name may carry for its tag: the packaged four-part
/// version first, then the tag's version as written.
fn asset_versions(release: &Release) -> Vec<String> {
    let Some(version) = &release.version else { return Vec::new() };
    let mut out = vec![version.to_string()];
    if version.pre.is_empty()
        && let Some(n) = version.build.as_str().strip_prefix("dth.")
        && !n.is_empty()
        && n.bytes().all(|b| b.is_ascii_digit())
    {
        out.insert(0, format!("{}.{}.{}.{n}", version.major, version.minor, version.patch));
    }
    out
}

/// The MSI file-name stems, newest first: `opdf` since the app was renamed oPDF, `dthframe` for
/// releases named before that (and a release that publishes its MSI under both names).
const MSI_STEMS: [&str; 2] = ["opdf", "dthframe"];

/// The release's Windows x64 MSI for its own version: the first stem with exactly one match.
fn pick_msi(release: &Release) -> Option<&Asset> {
    let versions = asset_versions(release);
    for stem in MSI_STEMS {
        let names: Vec<String> = versions.iter().map(|v| format!("{stem}-{v}-windows-x64.msi")).collect();
        let mut found = release.assets.iter().filter(|a| names.contains(&a.name));
        match (found.next(), found.next()) {
            (Some(asset), None) => return Some(asset),
            (Some(_), Some(_)) => return None,
            (None, _) => {}
        }
    }
    None
}

/// Where Download goes for `release`: its Windows x64 MSI when it has one whose link is the fork
/// release's own download, else `fallback` (the release page).
pub(crate) fn download_url(release: Option<&Release>, fallback: &str) -> String {
    if !cfg!(windows) {
        return fallback.to_string();
    }
    release.and_then(msi_link).unwrap_or_else(|| fallback.to_string())
}

fn msi_link(release: &Release) -> Option<String> {
    let asset = pick_msi(release)?;
    craft::update::install::check_download_link(&UPDATE_APP, release, asset).ok()?;
    Some(asset.url.clone())
}

/// Parse an administrator policy flag (`OPDF_UPDATE_CHECK` or `HKLM\Software\DTHFrame\UpdateCheck`).
/// Returns `Some(true)` when updates are disabled, `Some(false)` when explicitly enabled.
fn parse_policy_disabled(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "0" | "false" | "off" | "no" => Some(true),
        "1" | "true" | "on" | "yes" => Some(false),
        _ => None,
    }
}

#[cfg(target_os = "windows")]
fn registry_update_check_disabled() -> bool {
    let Ok(key) = winsafe::HKEY::LOCAL_MACHINE.RegOpenKeyEx(Some("Software\\DTHFrame"), winsafe::co::REG_OPTION::NoValue, winsafe::co::KEY::READ)
    else {
        return false;
    };
    match key.RegQueryValueEx(Some("UpdateCheck")) {
        Ok(winsafe::RegistryValue::Dword(0)) => true,
        Ok(winsafe::RegistryValue::Sz(s)) => parse_policy_disabled(&s).unwrap_or(false),
        _ => false,
    }
}

/// Whether machine policy (`OPDF_UPDATE_CHECK` env var, or `HKLM\Software\DTHFrame\UpdateCheck` on
/// Windows) disables update checks for this installation.
pub(crate) fn update_check_disabled_by_policy() -> bool {
    if let Ok(val) = std::env::var("OPDF_UPDATE_CHECK")
        && let Some(disabled) = parse_policy_disabled(&val)
    {
        return disabled;
    }
    #[cfg(target_os = "windows")]
    {
        return registry_update_check_disabled();
    }
    #[cfg(not(target_os = "windows"))]
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOWNLOADS: &str = "https://github.com/namkangwaan/DocCraftTH/releases/download";

    fn release(tag: &str, names: &[&str]) -> Release {
        Release {
            tag: tag.into(),
            version: craft::update::parse_version(tag),
            repo: UPDATE_APP.repo.into(),
            assets: names.iter().map(|n| Asset { name: (*n).into(), size: 1, url: format!("{DOWNLOADS}/{tag}/{n}"), sha256: None }).collect(),
            ..Release::default()
        }
    }

    #[test]
    fn picks_the_msi_packaged_for_the_tag_and_nothing_else() {
        let published = ["dthframe-0.23.3.1-windows-x64-portable.zip", "dthframe-0.23.3.1-windows-x64.msi", "SHA256SUMS.txt"];
        assert_eq!(pick_msi(&release("v0.23.3+dth.1", &published)).map(|a| a.name.as_str()), Some("dthframe-0.23.3.1-windows-x64.msi"));
        // The tag's own spelling is accepted too.
        assert!(pick_msi(&release("v0.23.3+dth.1", &["dthframe-0.23.3+dth.1-windows-x64.msi"])).is_some());
        // Another release's MSI, an ARM build or upstream's never are.
        for other in ["dthframe-0.23.2.1-windows-x64.msi", "dthframe-0.23.3.1-windows-arm64.msi", "pdfcraft-0.23.3-windows-x64.msi"] {
            assert!(pick_msi(&release("v0.23.3+dth.1", &[other])).is_none(), "{other}");
        }
    }

    #[test]
    fn the_renamed_msi_is_picked_and_the_old_name_still_is() {
        let tag = "v0.23.3+dth.1";
        let renamed = "opdf-0.23.3+dth.1-windows-x64.msi";
        let old = "dthframe-0.23.3+dth.1-windows-x64.msi";
        assert_eq!(pick_msi(&release(tag, &[renamed])).map(|a| a.name.as_str()), Some(renamed));
        assert_eq!(pick_msi(&release(tag, &[old])).map(|a| a.name.as_str()), Some(old));
        // A release that publishes both names gets the new one.
        assert_eq!(pick_msi(&release(tag, &[old, renamed])).map(|a| a.name.as_str()), Some(renamed));
        assert!(pick_msi(&release(tag, &["opdf-0.23.3+dth.1-windows-arm64.msi"])).is_none());
    }

    #[test]
    fn only_the_fork_releases_own_link_is_followed() {
        let page = "https://github.com/namkangwaan/DocCraftTH/releases/tag/v0.23.3+dth.1";
        let good = release("v0.23.3+dth.1", &["dthframe-0.23.3.1-windows-x64.msi"]);
        assert_eq!(msi_link(&good).as_deref(), Some(good.assets[0].url.as_str()));
        let mut elsewhere = good.clone();
        elsewhere.assets[0].url = "https://example.invalid/dthframe-0.23.3.1-windows-x64.msi".into();
        assert_eq!(msi_link(&elsewhere), None);
        assert_eq!(download_url(Some(&elsewhere), page), page, "a link that fails the check opens the release page");
        assert_eq!(download_url(None, page), page);
    }

    #[test]
    fn policy_value_parses_off_and_on_cases() {
        for off in ["0", "off", "OFF", "false", "no", " off "] {
            assert_eq!(parse_policy_disabled(off), Some(true), "{off:?}");
        }
        for on in ["1", "on", "ON", "true", "yes"] {
            assert_eq!(parse_policy_disabled(on), Some(false), "{on:?}");
        }
        assert_eq!(parse_policy_disabled(""), None);
        assert_eq!(parse_policy_disabled("maybe"), None);
    }
}
