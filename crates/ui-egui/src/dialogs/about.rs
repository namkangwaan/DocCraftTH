//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::{AboutInfo, AboutLink, AboutTab, HostedAbout};

use crate::PdfCraftApp;

/// What the About tab shows: oPDF's name, blurb and version, the plain-text credit to PdfCraft, and the links.
///
/// oPDF fork: docs/brand/LICENSE-brand.txt asks a modified version to remove the ArtCraft marks and allows saying in
/// plain text that it is based on PdfCraft by the ArtCraft team, so no mark or wordmark is drawn here.
fn info() -> AboutInfo {
    let info = AboutInfo::new(
        "oPDF (TH Document Craft)",
        tl!("A clean-room, open-source PDF application written in Rust. MIT OR Apache-2.0."),
        pdfcraft_engine::build_info::version(),
    )
    .built_with(format!(
        "{} · Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)",
        // The upstream name is filled in after translation: the interface shows "oPDF" for every "PdfCraft" it translates.
        tl!("Based on {upstream} by the ArtCraft team").replace("{upstream}", "PdfCraft")
    ));
    // oPDF fork: the links table holds no ArtCraft community links.
    info.links(pdfcraft_engine::links::LINKS.iter().map(|l| AboutLink::new(tl!(l.label).to_string(), l.url).icon(IconId::new(l.icon))))
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        crate::dialogs::host::open(self, HostedAbout::new(info(), crate::credits_data::credits()).tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_community_links_keep_their_icons_and_destinations() {
        let info = super::info();
        assert_eq!(info.links.len(), pdfcraft_engine::links::LINKS.len());
        for (shown, expected) in info.links.iter().zip(pdfcraft_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }

    /// oPDF fork: About names no Discord and links to neither Discord nor getartcraft.com. As docs/brand/LICENSE-brand.txt
    /// asks of a modified version, it draws no ArtCraft mark or wordmark, and credits PdfCraft in plain text instead.
    #[test]
    fn about_has_no_community_links_or_artcraft_marks_but_keeps_the_credit() {
        let info = super::info();
        for link in info.links.iter().chain(&info.community) {
            assert!(!link.url.contains("discord.gg") && !link.url.contains("getartcraft.com"), "About links to {}", link.url);
            assert!(!link.label.as_str().contains("Discord"), "About shows {:?}", link.label);
        }
        assert!(info.mark.is_none(), "About draws no ArtCraft mark");
        assert!(info.part_of.is_none(), "About draws no ArtCraft wordmark");
        assert!(info.built_with.as_str().contains("Based on PdfCraft by the ArtCraft team"), "{:?}", info.built_with);
        assert!(info.built_with.as_str().contains("Rendering: hayro"), "the built-with credit stays: {:?}", info.built_with);
        assert!(info.blurb.as_str().contains("MIT OR Apache-2.0"), "the licence stays: {:?}", info.blurb);
    }
}
