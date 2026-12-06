//! Help ▸ User guide: a short guide to the main tools, in the interface language.

use craft::ui::contract::{Bind, Show as _};
use craft::ui::dialog::{DialogId, DialogResult, DialogStack, StackDialog, dialog_id};
use craft::ui::display::{Shade, Text};
use craft::ui::patterns::form_dialogs::FormDialog;
use craft::ui::sections::{DialogRole, FooterButton};
use craft::ui::style::TypeRole;
use egui::Ui;

use crate::PdfCraftApp;

/// The guide: each section is a heading and its paragraphs. The English text is the catalog key.
fn sections() -> [(&'static str, Vec<&'static str>); 9] {
    [
        (
            tl!("Getting started"),
            vec![
                tl!("Open a PDF with Open on the top bar, or drop a file onto the window. Each document opens in its own tab."),
                tl!("oPDF works offline. Your files are processed on this device and are never uploaded."),
            ],
        ),
        (
            tl!("Finding a tool"),
            vec![tl!("All tools on the left lists everything oPDF can do. The search box at the top finds a tool or a command by name.")],
        ),
        (
            tl!("Reading a document"),
            vec![
                tl!(
                    "Use the zoom controls, or hold Ctrl (⌘ on a Mac) and scroll, to change the size. Move between pages with the arrow keys, Page Up and Page Down."
                ),
                tl!("Find searches the text of the open document."),
            ],
        ),
        (
            tl!("Working with pages"),
            vec![
                tl!("Organize pages rotates, deletes, reorders and inserts pages."),
                tl!("Combine files merges several PDFs into one, and Split divides one PDF into several."),
            ],
        ),
        (
            tl!("Editing and commenting"),
            vec![
                tl!("Edit a PDF changes the text and images on a page."),
                tl!("Add comments adds highlights, notes and drawings without changing the page itself."),
            ],
        ),
        (
            tl!("Forms and signatures"),
            vec![
                tl!("Prepare a form turns a document into a fillable form and finds the fields, including fields drawn as dotted lines."),
                tl!("Fill & Sign completes a form and adds your signature or initials."),
            ],
        ),
        (
            tl!("Scanned documents"),
            vec![
                tl!("Scan & OCR makes scanned pages searchable. Open Recognize text…, choose the language (English or Thai) and start."),
                tl!("Each language needs its model. oPDF tells you when one is missing."),
            ],
        ),
        (
            tl!("Protecting a document"),
            vec![
                tl!("Protect a PDF sets a password."),
                tl!("Redact a PDF permanently removes sensitive text and images. Check the result before you share the file."),
            ],
        ),
        (
            tl!("Saving and exporting"),
            vec![
                tl!("Save keeps your changes in the file, and Save as writes a copy."),
                tl!("Export a PDF saves pages as images, text or other formats, and Compress a PDF makes the file smaller."),
            ],
        ),
    ]
}

/// The last section, kept apart so the array above stays one size.
fn more_help() -> (&'static str, &'static str) {
    (
        tl!("More help"),
        tl!(
            "Help ▸ Keyboard shortcuts lists every key. Help ▸ oPDF on GitHub opens the project page for questions and bug reports. Help ▸ About shows the version and credits."
        ),
    )
}

/// The User guide window, owned by the dialog host.
pub(crate) struct UserGuideDialog {
    id: DialogId,
}

impl StackDialog for UserGuideDialog {
    type Result = ();

    fn id(&self) -> DialogId {
        self.id
    }

    fn show(&mut self, ui: &mut Ui, _: &DialogStack) -> Option<DialogResult<()>> {
        let close = FooterButton::new(tl!("Close").to_string(), DialogRole::Cancel);
        let mut unit = ();
        let out = FormDialog::new(tl!("User guide").to_string(), Bind::bound(&mut unit)).shaped(|d| d.buttons([close])).show(ui, |ui, _, _| {
            egui::ScrollArea::vertical().max_height(460.0).auto_shrink([false, true]).show(ui, |ui| {
                let (more, more_text) = more_help();
                for (heading, paragraphs) in sections().into_iter().chain([(more, vec![more_text])]) {
                    Text::new(heading.to_string()).role(TypeRole::Heading).show(ui);
                    for paragraph in paragraphs {
                        Text::new(paragraph.to_string()).shade(Shade::Muted).show(ui);
                    }
                    ui.add_space(6.0);
                }
            });
            true
        });
        out.closed.map(|_| DialogResult::Cancel)
    }
}

impl PdfCraftApp {
    /// Opens the User guide (Help ▸ User guide, `help.user_guide`).
    pub(crate) fn open_user_guide(&mut self) {
        crate::dialogs::host::open(self, UserGuideDialog { id: dialog_id("user-guide") });
    }
}
