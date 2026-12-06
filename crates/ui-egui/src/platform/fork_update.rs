//! DocCraftTH fork: Download in the update dialogs gets the new release's Windows installer itself.
//!
//! DTHFrame ships unsigned, so craft-update never installs an update on Windows: it offers
//! Download, which opens the release's page. On Windows this module turns that into the link of
//! the release's own x64 MSI, so the browser downloads the right file and the user runs it.
//! Fork releases name it `dthframe-<version>-windows-x64.msi`, with the tag's `+dth.N` packaged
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

/// The release's Windows x64 MSI for its own version, when there is exactly one.
fn pick_msi(release: &Release) -> Option<&Asset> {
    let names: Vec<String> = asset_versions(release).iter().map(|v| format!("dthframe-{v}-windows-x64.msi")).collect();
    let mut found = release.assets.iter().filter(|a| names.contains(&a.name));
    match (found.next(), found.next()) {
        (Some(asset), None) => Some(asset),
        _ => None,
    }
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
}
