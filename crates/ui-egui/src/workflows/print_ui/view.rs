//! Local Print dialog view (`HostedPrint`, `PrintSection`, `PrintAnswer`) with a balanced
//! two-pane layout, full non-truncated Thai/English section headings, and an interactive PDF
//! preview viewer stage.

use std::sync::mpsc::Receiver;

use craft::print::ui::{
    Destination, DriverControls, Duplex, PrintDialogWords, PrintFinish, PrintLayout, PrintSheet, PrintWords, Printer, Settings, SheetContent,
    SheetPage, State, shown_names,
};
use craft::theme::variant::Tone;
use craft_ui::buttons::Button;
use craft_ui::choice::Checkbox;
use craft_ui::contract::{Bind, Entry, LabelScheme, Props as _, Show as _, ShowContainer as _, clicked};
use craft_ui::dialog::{DialogId, DialogResult, DialogStack, FieldRefusal, HeldAnswer, HeldOk, StackDialog, dialog_id};
use craft_ui::display::{Shade, Text};
use craft_ui::form::{Field, FieldGroup};
use craft_ui::layout::RowAlign;
use craft_ui::layout_components::Row;
use craft_ui::notices::{Notice, NoticeLayout};
use craft_ui::patterns::form_dialogs::{
    DialogFields, FieldValue, FormDialog, HostRequests, PagerStep, PanePager, Param, ParamKind, ParamRows, set_color_field,
};
use craft_ui::pickers::Select;
use craft_ui::runtime::env::{Env, Label};
use craft_ui::runtime::overlay::CloseReason;
use craft_ui::runtime::requests::HostAnswer;
use craft_ui::sections::{HeaderStrength, Section};
use craft_ui::style::TypeRole;
use craft_ui::text::NumberField;
use egui::{Color32, CornerRadius, Mesh, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextureId, Ui, Vec2, vec2};

const MOST_COPIES: u32 = 999;
const PRINTER_LIST_WIDTH: f32 = 430.0;
const GRAYSCALE_TINT: Color32 = Color32::from_gray(235);
const ZOOM_STEPS: [f32; 8] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0];

/// Zoom mode of the PDF print-preview viewer stage.
#[derive(Clone, Copy, Debug, PartialEq)]
enum PreviewZoom {
    Fit,
    Custom(f32),
}

/// Interactive camera state (zoom + pan) for the PDF preview viewer.
#[derive(Clone, Debug)]
struct PreviewCamera {
    zoom: PreviewZoom,
    pan: Vec2,
    last_sheet: Option<usize>,
}

impl Default for PreviewCamera {
    fn default() -> Self {
        Self { zoom: PreviewZoom::Fit, pan: Vec2::ZERO, last_sheet: None }
    }
}

impl PreviewCamera {
    fn factor(&self) -> f32 {
        match self.zoom {
            PreviewZoom::Fit => 1.0,
            PreviewZoom::Custom(f) => f.clamp(0.5, 4.0),
        }
    }

    fn is_zoomed(&self) -> bool {
        matches!(self.zoom, PreviewZoom::Custom(f) if (f - 1.0).abs() > 0.01)
    }

    fn sync_sheet(&mut self, sheet_index: Option<usize>) {
        if self.last_sheet != sheet_index {
            self.last_sheet = sheet_index;
            self.pan = Vec2::ZERO;
        }
    }

    fn reset_fit(&mut self) {
        self.zoom = PreviewZoom::Fit;
        self.pan = Vec2::ZERO;
    }

    fn toggle_inspect(&mut self) {
        if self.is_zoomed() {
            self.reset_fit();
        } else {
            self.zoom = PreviewZoom::Custom(1.5);
        }
    }

    fn zoom_in(&mut self) {
        let cur = self.factor();
        let next = ZOOM_STEPS.iter().copied().find(|&s| s > cur + 0.02).unwrap_or(4.0);
        self.zoom = if (next - 1.0).abs() < 0.01 { PreviewZoom::Fit } else { PreviewZoom::Custom(next) };
    }

    fn zoom_out(&mut self) {
        let cur = self.factor();
        let prev = ZOOM_STEPS.iter().rev().copied().find(|&s| s < cur - 0.02).unwrap_or(0.5);
        if (prev - 1.0).abs() < 0.01 {
            self.reset_fit();
        } else {
            self.zoom = PreviewZoom::Custom(prev);
        }
    }

    fn label(&self) -> String {
        match self.zoom {
            PreviewZoom::Fit => "Fit".to_owned(),
            PreviewZoom::Custom(f) => format!("{}%", (f * 100.0).round() as u32),
        }
    }
}

/// One titled section of the Print dialog's left settings column.
#[non_exhaustive]
pub struct PrintSection {
    /// The section's title.
    pub title: Label,
    /// Its parameter rows.
    pub params: Vec<Param>,
    folded: Option<bool>,
    buttons: Vec<(String, Label, bool)>,
    untitled: bool,
}

impl PrintSection {
    /// Creates a section titled `title` with `params`.
    pub fn new(title: impl Into<Label>, params: Vec<Param>) -> Self {
        Self { title: title.into(), params, folded: None, buttons: Vec::new(), untitled: false }
    }

    /// Collapses the section when `open` is false.
    #[must_use]
    pub fn folded(mut self, open: bool) -> Self {
        self.folded = Some(open);
        self
    }

    /// Renders the section's rows without a heading of its own.
    #[must_use]
    pub fn untitled(mut self) -> Self {
        self.untitled = true;
        self
    }

    /// Adds a title-row button whose press files `HostRequests::request_action(id)`.
    #[must_use]
    pub fn button(mut self, id: impl Into<String>, label: impl Into<Label>, enabled: bool) -> Self {
        self.buttons.push((id.into(), label.into(), enabled));
        self
    }

    fn is_untitled(&self) -> bool {
        self.untitled && self.buttons.is_empty()
    }

    fn show_rows(&self, ui: &mut Ui, values: &mut DialogFields, requests: &mut HostRequests) {
        let mut rows =
            ParamRows::new(self.title.clone(), &self.params, Bind::bound(values)).heading(self.title.clone()).labels(LabelScheme::Inline).show(ui);
        requests.absorb(&mut rows);
    }

    fn show(&self, ui: &mut Ui, at: usize, values: &mut DialogFields, requests: &mut HostRequests) {
        if self.is_untitled() {
            self.show_rows(ui, values, requests);
            return;
        }
        let mut pressed = None;
        let mut section = match self.folded {
            Some(open) => Section::new(self.title.clone()).initially_open(open),
            None => Section::fixed(self.title.clone()),
        };
        if !self.buttons.is_empty() {
            let buttons = &self.buttons;
            let pressed_ref = &mut pressed;
            section = section.controls(move |ui, _| {
                for (id, label, enabled) in buttons {
                    let button = Button::new(label.clone()).enabled(*enabled).id_salt(id.as_str()).show(ui);
                    if clicked(&button) {
                        *pressed_ref = Some(id.clone());
                    }
                }
            });
        }
        // Use HeaderStrength::Section (never Overline) so Thai and English titles never uppercase-truncate.
        section.strength(HeaderStrength::Section).quiet_header().id_salt(("print_section", at)).show(ui, |ui, _| {
            self.show_rows(ui, values, requests);
        });
        if let Some(id) = pressed {
            requests.request_action(id);
        }
    }
}

/// What a finished [`HostedPrint`] gives the app.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct PrintAnswer {
    /// Print or Done.
    pub finish: PrintFinish,
    /// The job settings.
    pub settings: Settings,
    /// The sections' values.
    pub fields: DialogFields,
}

/// The Print dialog owned by a `DialogHost`, arranged as a two-pane document print workspace.
pub struct HostedPrint {
    id: DialogId,
    state: State,
    fields: DialogFields,
    sections: Vec<PrintSection>,
    sheet: Option<PrintSheet>,
    refresh: bool,
    settings_clicked: bool,
    paper_px: Option<[u32; 2]>,
    last_paper_px: Option<[u32; 2]>,
    requests: HostRequests,
    layout: PrintLayout,
    driver: DriverControls,
    duplex_by_layout: bool,
    preview_pager: Option<PanePager>,
    printer_search: bool,
    printer_chosen: Option<Destination>,
    hold: bool,
    held: HeldAnswer<PrintAnswer>,
    settings_valid: bool,
    camera: PreviewCamera,
}

impl HostedPrint {
    /// Creates the Print dialog over `state`, `fields`, and `sections`.
    pub fn new(state: State, fields: DialogFields, sections: Vec<PrintSection>) -> Self {
        Self {
            id: dialog_id("print"),
            state,
            fields,
            sections,
            sheet: None,
            refresh: true,
            settings_clicked: false,
            paper_px: None,
            last_paper_px: None,
            requests: HostRequests::new(),
            layout: PrintLayout::Document,
            driver: DriverControls::None,
            duplex_by_layout: false,
            preview_pager: None,
            printer_search: false,
            printer_chosen: None,
            hold: false,
            held: HeldAnswer::new(),
            settings_valid: true,
            camera: PreviewCamera::default(),
        }
    }

    /// Tells the dialog whether the app's settings are valid.
    pub fn set_settings_valid(&mut self, valid: bool) {
        self.settings_valid = valid;
    }

    /// Sets the dialog's layout.
    #[must_use]
    pub fn layout(mut self, layout: PrintLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Holds OK until the app answers with [`answer_ok`](Self::answer_ok).
    #[must_use]
    pub fn held_ok(mut self) -> Self {
        self.hold = true;
        self
    }

    /// Whether the app should send a printer list, taken once.
    pub fn take_refresh(&mut self) -> bool {
        std::mem::take(&mut self.refresh)
    }

    /// Whether Properties… was pressed since the last call, taken once.
    pub fn take_settings_clicked(&mut self) -> bool {
        std::mem::take(&mut self.settings_clicked)
    }

    /// The preview's paper box in physical pixels, taken once.
    pub fn take_paper_px(&mut self) -> Option<[u32; 2]> {
        self.paper_px.take()
    }

    /// The last preview paper box size in physical pixels.
    pub fn preview_size_px(&self) -> Option<[u32; 2]> {
        self.last_paper_px
    }

    /// Takes the printer list receiver; returns `false` while discovery or a job runs.
    pub fn listen(&mut self, printers: Receiver<Vec<Printer>>) -> bool {
        self.state.listen(printers)
    }

    /// Updates the sheet preview for this pass.
    pub fn set_sheet(&mut self, sheet: PrintSheet) {
        self.sheet = Some(sheet);
    }

    /// The sections' values, mutably.
    pub fn fields_mut(&mut self) -> &mut DialogFields {
        &mut self.fields
    }

    /// The host requests queue, mutably.
    pub fn requests_mut(&mut self) -> &mut HostRequests {
        &mut self.requests
    }

    /// Replaces the sections.
    pub fn set_sections(&mut self, sections: Vec<PrintSection>) {
        self.sections = sections;
    }

    /// The printer state.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// The printer state, mutably.
    pub fn state_mut(&mut self) -> &mut State {
        &mut self.state
    }

    /// Sets the printer-driver controls shown in the printer panel.
    pub fn set_driver(&mut self, driver: DriverControls) {
        self.driver = driver;
    }

    /// Whether the layout sets two-sided printing (hides the Two-sided row).
    pub fn set_duplex_by_layout(&mut self, on: bool) {
        self.duplex_by_layout = on;
    }

    /// Sets the preview pager.
    pub fn set_preview_pager(&mut self, pager: Option<PanePager>) {
        self.preview_pager = pager;
    }

    /// Enables searchable printer dropdown for long fleets.
    pub fn set_printer_search(&mut self, on: bool) {
        self.printer_search = on;
    }

    /// Takes the pager step since the last call.
    pub fn take_preview_step(&mut self) -> Option<PagerStep> {
        self.requests.take_preview_step()
    }

    /// Takes the action id pressed since the last call.
    pub fn take_action(&mut self) -> Option<String> {
        self.requests.take_action()
    }

    /// Takes the printer destination picked in the panel, once.
    pub fn take_printer_chosen(&mut self) -> Option<Destination> {
        self.printer_chosen.take()
    }

    /// Withdraws a held OK without a refusal.
    pub fn release_ok(&mut self) {
        self.held.withdraw();
    }

    /// Takes the held OK's answer when OK was pressed, once.
    pub fn take_ok(&mut self) -> Option<PrintAnswer> {
        self.held.take()
    }

    /// Answers the held OK: `Ok(())` closes the dialog, `Err(reason)` keeps it open and shows `reason`.
    pub fn answer_ok(&mut self, answer: Result<(), Label>) {
        self.held.answer(answer);
    }

    fn answer(&self, finish: PrintFinish) -> PrintAnswer {
        PrintAnswer { finish, settings: self.state.settings.clone(), fields: self.fields.clone() }
    }
}

fn duplex_json(duplex: Option<Duplex>) -> serde_json::Value {
    match duplex {
        None => serde_json::Value::Null,
        Some(Duplex::Off) => "off".into(),
        Some(Duplex::LongEdge) => "long_edge".into(),
        Some(Duplex::ShortEdge) | Some(_) => "short_edge".into(),
    }
}

fn duplex_from_json(value: &serde_json::Value) -> Option<Option<Duplex>> {
    match value {
        serde_json::Value::Null => Some(None),
        serde_json::Value::String(name) => match name.as_str() {
            "off" => Some(Some(Duplex::Off)),
            "long_edge" => Some(Some(Duplex::LongEdge)),
            "short_edge" => Some(Some(Duplex::ShortEdge)),
            _ => None,
        },
        _ => None,
    }
}

fn card_frame(ui: &Ui) -> egui::Frame {
    let visuals = ui.visuals();
    let fill = if visuals.dark_mode { Color32::from_rgba_unmultiplied(255, 255, 255, 7) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 5) };
    egui::Frame::new()
        .fill(fill)
        .stroke(visuals.widgets.noninteractive.bg_stroke)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(12, 10))
}

struct PrinterUiResult {
    settings_clicked: bool,
    printer_chosen: Option<Destination>,
}

fn show_printer_card(
    ui: &mut Ui,
    settings: &mut Settings,
    printers: &[Printer],
    props: PrinterCardProps,
    paper_section: Option<&PrintSection>,
    values: &mut DialogFields,
    requests: &mut HostRequests,
) -> PrinterUiResult {
    let env = Env::of(ui);
    let words = env.words::<PrintWords>();
    let mut queues: Vec<Entry<Destination>> = printers
        .iter()
        .zip(shown_names(printers))
        .map(|(printer, shown)| {
            let shown = if printer.default { format!("{shown} {}", words.default_mark.as_str()) } else { shown };
            Entry::new(Destination::Printer(printer.name.clone()), shown)
        })
        .collect();
    queues.push(Entry::separator());
    queues.push(Entry::new(Destination::File, words.save_as_pdf.clone()));

    let placeholder = if props.discovering && printers.is_empty() { &words.finding } else { &words.select_printer };
    let duplexes: [Entry<Option<Duplex>>; 4] = [
        Entry::new(None, words.printer_default.clone()),
        Entry::new(Some(Duplex::Off), words.one_sided.clone()),
        Entry::new(Some(Duplex::LongEdge), words.long_edge.clone()),
        Entry::new(Some(Duplex::ShortEdge), words.short_edge.clone()),
    ];

    let mut result = PrinterUiResult { settings_clicked: false, printer_chosen: None };
    card_frame(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let group = FieldGroup::new(words.title.clone()).enabled(!props.busy).labels(LabelScheme::Inline);
        group.show(ui, |ui, _| {
            Field::new(words.printer.clone()).id_salt("printer").show(ui, |ui, _| {
                Row::new().show(ui, |ui, _| {
                    let select = Select::new(words.printer.clone(), Bind::given(settings.destination.clone()), &queues)
                        .placeholder(placeholder.clone())
                        .id_salt("queue");
                    let select = if props.printer_search {
                        select
                            .searchable()
                            .search_label(words.search_printers.clone())
                            .no_matches(words.no_printers_match.clone())
                            .search_kept(|d: &Destination| *d == Destination::File)
                            .list_width(PRINTER_LIST_WIDTH)
                    } else {
                        select
                    };
                    if let Some(dest) = select.show(ui).value() {
                        if *dest != settings.destination {
                            result.printer_chosen = Some(dest.clone());
                        }
                        settings.destination.clone_from(dest);
                    }
                    if props.driver == DriverControls::Properties {
                        let has_queue = matches!(&settings.destination, Destination::Printer(name) if !name.is_empty());
                        let btn = Button::new(words.properties.clone()).enabled(has_queue).id_salt("properties").show(ui);
                        result.settings_clicked |= clicked(&btn);
                    }
                });
            });

            let own_dialog = match &settings.destination {
                Destination::Printer(name) => printers.iter().find(|p| p.name == *name).and_then(|p| p.own_dialog.clone()),
                Destination::File | _ => None,
            };
            let free = own_dialog.is_none();

            Field::new(words.copies.clone()).id_salt("copies").show(ui, |ui, _| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(10.0, 6.0);
                    let copies_input = NumberField::new(words.copies.clone(), Bind::given(Some(f64::from(settings.copies))))
                        .step(1.0)
                        .range(1.0..=f64::from(MOST_COPIES))
                        .commit_decimals(0)
                        .enabled(free);
                    if let Some(copies) = copies_input.show(ui).value().copied().flatten() {
                        settings.copies = (copies.round() as u32).clamp(1, MOST_COPIES);
                    }
                    let collate = Checkbox::new(Bind::given(settings.collate)).enabled(free).label(words.collate.clone()).show(ui);
                    if let Some(on) = collate.value().copied() {
                        settings.collate = on;
                    }
                    let grayscale = Checkbox::new(Bind::given(settings.grayscale)).enabled(free).label(words.print_in_grayscale.clone()).show(ui);
                    if let Some(on) = grayscale.value().copied() {
                        settings.grayscale = on;
                    }
                });
            });

            if !props.duplex_by_layout {
                Field::new(words.duplex.clone()).id_salt("duplex").show(ui, |ui, _| {
                    let picked = Select::new(words.duplex.clone(), Bind::given(settings.duplex), &duplexes).enabled(free).id_salt("duplex").show(ui);
                    if let Some(duplex) = picked.value().copied() {
                        settings.duplex = duplex;
                    }
                });
            }

            if let Some(note) = own_dialog {
                Text::new(note).shade(Shade::Muted).show(ui);
            }
        });

        if let Some(paper) = paper_section {
            ui.add_space(6.0);
            paper.show_rows(ui, values, requests);
        }
    });
    result
}

#[derive(Clone, Copy)]
struct PrinterCardProps {
    discovering: bool,
    busy: bool,
    driver: DriverControls,
    duplex_by_layout: bool,
    printer_search: bool,
}

fn page_quad(texture: TextureId, corners: [Pos2; 4], uv: Rect, tint: Color32) -> Mesh {
    let mut mesh = Mesh::with_texture(texture);
    let uvs = [uv.left_top(), uv.right_top(), uv.right_bottom(), uv.left_bottom()];
    for (pos, uv) in corners.into_iter().zip(uvs) {
        mesh.vertices.push(egui::epaint::Vertex { pos, uv, color: tint });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    mesh
}

fn paint_sheet_page(painter: &egui::Painter, ui: &Ui, origin: Pos2, scale: f32, page: &SheetPage, tint: Color32) {
    let corners = page.corners.map(|c| origin + c.to_vec2() * scale);
    match page.picture {
        Some(texture) => {
            painter.add(Shape::mesh(page_quad(texture, corners, page.uv, tint)));
        }
        None => {
            let mut mesh = Mesh::default();
            let fill = ui.visuals().widgets.noninteractive.bg_fill;
            for pos in corners {
                mesh.vertices.push(egui::epaint::Vertex { pos, uv: Pos2::ZERO, color: fill });
            }
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            painter.add(Shape::mesh(mesh));
            let centre = Pos2::ZERO + corners.iter().fold(Vec2::ZERO, |sum, c| sum + c.to_vec2()) / 4.0;
            painter.text(centre, egui::Align2::CENTER_CENTER, &page.number, egui::FontId::proportional(13.0), ui.visuals().weak_text_color());
        }
    }
}

fn paint_preview_stage(ui: &mut Ui, sheet: &PrintSheet, grayscale: bool, stage_size: Vec2, camera: &mut PreviewCamera) -> Option<[u32; 2]> {
    let dark_mode = ui.visuals().dark_mode;
    let well_fill = if dark_mode { Color32::from_rgb(28, 31, 36) } else { Color32::from_rgb(236, 239, 243) };
    let border_stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    let (rect, response) = ui.allocate_exact_size(stage_size, Sense::click_and_drag());
    let painter = ui.painter_at(rect);
    painter.rect(rect, CornerRadius::same(6), well_fill, border_stroke, StrokeKind::Inside);

    if let SheetContent::Message(message) = &sheet.content {
        let inner = rect.shrink(20.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner));
        child.centered_and_justified(|ui| {
            Text::new(message.clone()).shade(Shade::Muted).show(ui);
        });
        return None;
    }

    let paper = sheet.paper;
    if !(paper.x > 0.0 && paper.y > 0.0) {
        return None;
    }

    if response.double_clicked() {
        camera.toggle_inspect();
    }
    if response.hovered() {
        let zoom_delta = ui.input(|i| i.zoom_delta());
        if (zoom_delta - 1.0).abs() > 0.01 {
            let next = (camera.factor() * zoom_delta).clamp(0.5, 4.0);
            camera.zoom = if (next - 1.0).abs() < 0.01 { PreviewZoom::Fit } else { PreviewZoom::Custom(next) };
        }
    }
    if response.dragged() && camera.is_zoomed() {
        camera.pan += response.drag_delta();
    }

    let pad = 28.0;
    let avail_w = (rect.width() - pad).max(40.0);
    let avail_h = (rect.height() - pad).max(40.0);
    let fit_scale = (avail_w / paper.x).min(avail_h / paper.y);
    let scale = (fit_scale * camera.factor()).max(0.01);
    let scaled_paper = paper * scale;

    if camera.is_zoomed() {
        let max_x = ((scaled_paper.x - avail_w) * 0.5).max(0.0) + 24.0;
        let max_y = ((scaled_paper.y - avail_h) * 0.5).max(0.0) + 24.0;
        camera.pan.x = camera.pan.x.clamp(-max_x, max_x);
        camera.pan.y = camera.pan.y.clamp(-max_y, max_y);
    } else {
        camera.pan = Vec2::ZERO;
    }

    let origin = rect.center() + camera.pan - scaled_paper / 2.0;
    let paper_rect = Rect::from_min_size(origin, scaled_paper);

    // Subtle two-layer paper elevation shadow.
    let shadow_outer = Color32::from_black_alpha(if dark_mode { 55 } else { 18 });
    let shadow_inner = Color32::from_black_alpha(if dark_mode { 80 } else { 28 });
    painter.rect_filled(paper_rect.translate(vec2(0.0, 3.0)).expand(2.0), CornerRadius::same(2), shadow_outer);
    painter.rect_filled(paper_rect.translate(vec2(0.0, 1.0)), CornerRadius::same(1), shadow_inner);

    // Printed paper is always white.
    painter.rect_filled(paper_rect, CornerRadius::ZERO, Color32::WHITE);

    let tint = if grayscale { GRAYSCALE_TINT } else { Color32::WHITE };
    let page_painter = painter.with_clip_rect(paper_rect.intersect(rect));
    if let SheetContent::Pages(pages) = &sheet.content {
        for page in pages {
            paint_sheet_page(&page_painter, ui, origin, scale, page, tint);
        }
    }

    let place_rect = |r: Rect| Rect::from_min_size(origin + r.min.to_vec2() * scale, r.size() * scale);
    let edge_stroke = Stroke::new(1.0, Color32::from_gray(180));
    let grid_stroke = Stroke::new(1.0, Color32::from_gray(205));
    for border in &sheet.borders {
        page_painter.rect_stroke(place_rect(*border), CornerRadius::ZERO, edge_stroke, StrokeKind::Inside);
    }
    for [from, to] in &sheet.cuts {
        page_painter.line_segment([origin + from.to_vec2() * scale, origin + to.to_vec2() * scale], grid_stroke);
    }
    if let Some(area) = sheet.printable {
        page_painter.rect_stroke(place_rect(area), CornerRadius::ZERO, grid_stroke, StrokeKind::Inside);
    }
    painter.rect_stroke(paper_rect, CornerRadius::ZERO, Stroke::new(1.0, Color32::from_gray(160)), StrokeKind::Outside);

    let ppp = ui.ctx().pixels_per_point();
    Some([(paper_rect.width() * ppp).round().max(1.0) as u32, (paper_rect.height() * ppp).round().max(1.0) as u32])
}

fn show_preview_pane(
    ui: &mut Ui,
    sheet: &PrintSheet,
    grayscale: bool,
    pager: Option<&PanePager>,
    camera: &mut PreviewCamera,
) -> (Option<[u32; 2]>, Option<PagerStep>) {
    let pane_size = ui.available_size();
    let top_bar_h = 30.0;
    let extra_notes = sheet.notes.len().saturating_sub(1);
    let bottom_bar_h = if pager.is_some() { 36.0 } else { 0.0 } + (extra_notes as f32 * 22.0);
    let stage_h = (pane_size.y - top_bar_h - bottom_bar_h - 12.0).max(200.0);

    let mut step = None;
    let mut paper_px = None;

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;

        // Top metadata & zoom toolbar.
        ui.horizontal(|ui| {
            ui.set_min_height(24.0);
            Text::new(sheet.readout.clone()).show(ui);
            if let Some(scale_note) = sheet.notes.first() {
                Text::new("·").shade(Shade::Muted).show(ui);
                Text::new(scale_note.clone()).shade(Shade::Muted).show(ui);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if clicked(&Button::new("+").id_salt("preview_zoom_in").show(ui)) {
                    camera.zoom_in();
                }
                if clicked(&Button::new(camera.label()).id_salt("preview_zoom_reset").show(ui)) {
                    camera.reset_fit();
                }
                if clicked(&Button::new("−").id_salt("preview_zoom_out").show(ui)) {
                    camera.zoom_out();
                }
            });
        });

        // Main PDF canvas stage.
        paper_px = paint_preview_stage(ui, sheet, grayscale, vec2(ui.available_width().max(200.0), stage_h), camera);

        // Bottom pager & driver notes.
        if let Some(pager) = pager {
            Row::new().align(RowAlign::Center).fill_width().show(ui, |ui, _| {
                step = pager.clone().show(ui);
            });
        }
        for note in sheet.notes.iter().skip(1) {
            Text::new(note.clone()).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
        }
    });

    (paper_px, step)
}

impl StackDialog for HostedPrint {
    type Result = PrintAnswer;

    fn id(&self) -> DialogId {
        self.id
    }

    fn show(&mut self, ui: &mut Ui, _: &DialogStack) -> Option<DialogResult<PrintAnswer>> {
        self.state.poll(ui.ctx());
        let sheet = self.sheet.as_ref()?.clone();
        let answers = if craft_ui::runtime::measure::active(ui.ctx()) { Vec::new() } else { self.requests.take_answers() };
        let finish_held = self.held.is_accepted();
        let ready = self.state.ready() && self.settings_valid && !self.held.is_waiting();
        let (busy, discovering) = (self.state.busy(), self.state.discovering());
        let refusal = self.held.refusal().map(|(reason, refused)| (reason.clone(), refused.settings.clone(), refused.fields.clone()));

        let env = Env::of(ui);
        let words = env.words::<PrintDialogWords>();
        let print_words = env.words::<PrintWords>();
        let is_rtl = env.direction.is_rtl();
        let grayscale = self.state.settings.grayscale;
        let to_file = self.state.settings.destination == Destination::File;
        let ok_label = if to_file { print_words.save_as_pdf.clone() } else { words.print.clone() };
        let title = words.title_document.clone();

        let screen = ui.ctx().content_rect().size();
        let init_w = (screen.x * 0.86).clamp(760.0, 1220.0).min((screen.x - 24.0).max(560.0));
        let init_h = (screen.y * 0.88).clamp(540.0, 860.0).min((screen.y - 24.0).max(440.0));

        self.camera.sync_sheet(self.preview_pager.as_ref().map(|p| p.shown));

        let printers = &self.state.printers;
        let sections = &self.sections;
        let pager = self.preview_pager.as_ref();
        let card_props =
            PrinterCardProps { discovering, busy, driver: self.driver, duplex_by_layout: self.duplex_by_layout, printer_search: self.printer_search };
        let state_settings = &mut self.state.settings;
        let camera = &mut self.camera;
        let mut answers_in = answers;
        let mut settings_clicked = false;
        let mut paper_px = None;
        let mut preview_step = None;
        let mut printer_chosen = None;

        let form = FormDialog::new(title, Bind::bound(&mut self.fields))
            .ok_label(ok_label)
            .ok_enabled(ready && !busy)
            .accept_stays_open(self.hold)
            .answers(std::mem::take(&mut answers_in))
            .shaped(|d| d.resizable(true).overlay(|o| o.size(vec2(init_w, init_h)).min_size(vec2(680.0, 480.0)).body_scroll(false)));

        let shown = form.show(ui, |ui, form, values| {
            settings_clicked = false;
            paper_px = None;
            preview_step = None;
            printer_chosen = None;

            if finish_held && !craft_ui::runtime::measure::active(ui.ctx()) {
                form.request_close_as(CloseReason::Activated);
            }
            for answer in form.take_answers() {
                match answer {
                    HostAnswer::Color { key, color } | HostAnswer::Eyedropper { key, color } => {
                        for section in sections {
                            set_color_field(&section.params, values, &key, color);
                        }
                    }
                    HostAnswer::Path { key, path } => values.set(&key, FieldValue::Text(path.to_string_lossy().into_owned())),
                    _ => {}
                }
            }

            let avail = ui.available_size();
            let avail_w = if avail.x.is_finite() && avail.x > 100.0 { avail.x } else { init_w - 40.0 };
            let avail_h = if avail.y.is_finite() && avail.y > 100.0 { avail.y } else { init_h - 110.0 };
            let gap = 12.0;
            let left_w = (avail_w * 0.43).clamp(400.0, 480.0).min((avail_w - 280.0).max(300.0));
            let right_w = (avail_w - left_w - gap).max(240.0);
            let pane_h = avail_h.max(360.0);

            let mut show_settings_col = |ui: &mut Ui, values: &mut DialogFields, requests: &mut HostRequests| {
                ui.allocate_ui_with_layout(vec2(left_w, pane_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    egui::ScrollArea::vertical().id_salt("print_settings_scroll").max_height(pane_h).auto_shrink([false, false]).show(ui, |ui| {
                        ui.set_width((left_w - 8.0).max(220.0));
                        ui.spacing_mut().item_spacing.y = 8.0;

                        let paper_inline = sections.first().filter(|s| s.is_untitled());
                        let printer_res = show_printer_card(ui, state_settings, printers, card_props, paper_inline, values, requests);
                        settings_clicked |= printer_res.settings_clicked;
                        if printer_res.printer_chosen.is_some() {
                            printer_chosen = printer_res.printer_chosen;
                        }

                        let skip = usize::from(paper_inline.is_some());
                        for (at, section) in sections.iter().enumerate().skip(skip) {
                            card_frame(ui).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section.show(ui, at, values, requests);
                            });
                        }
                    });
                });
            };

            let mut show_preview_col = |ui: &mut Ui| {
                ui.allocate_ui_with_layout(vec2(right_w, pane_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    let (px, step) = show_preview_pane(ui, &sheet, grayscale, pager, camera);
                    paper_px = px;
                    preview_step = step;
                });
            };

            ui.allocate_ui_with_layout(vec2(avail_w, pane_h), egui::Layout::left_to_right(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if is_rtl {
                    show_preview_col(ui);
                    show_settings_col(ui, values, form.requests());
                } else {
                    show_settings_col(ui, values, form.requests());
                    show_preview_col(ui);
                }
            });

            if let Some(step) = preview_step {
                form.requests().request_preview_step(step);
            }
            let refused = refusal.as_ref().filter(|(_, r_settings, r_fields)| r_fields == values && r_settings == state_settings);
            if let Some((reason, ..)) = refused {
                Notice::new(Tone::Bad, reason.clone()).layout(NoticeLayout::Inline).show(ui);
            }
            ready && !busy
        });

        if paper_px.is_some() {
            self.paper_px = paper_px;
            self.last_paper_px = paper_px;
        }
        self.settings_clicked |= settings_clicked;
        if printer_chosen.is_some() {
            self.printer_chosen = printer_chosen;
        }
        if self.held.refusal().is_some_and(|(_, refused)| refused.settings != self.state.settings || refused.fields != self.fields) {
            self.held.clear_refusal();
        }
        let held = self.hold && shown.picked == Some(0);
        if held {
            self.held.file(self.answer(PrintFinish::Print));
        }
        self.requests.extend(shown.requests);

        let finish = if shown.accepted.is_some() { Some(PrintFinish::Print) } else { None };
        match (finish, shown.closed) {
            (Some(finish), _) => Some(DialogResult::Ok(self.answer(finish))),
            (None, Some(CloseReason::Activated)) if finish_held => Some(self.held.finish().map_or(DialogResult::Cancel, DialogResult::Ok)),
            (None, Some(_)) => Some(DialogResult::Cancel),
            (None, None) => None,
        }
    }

    fn held_state(&self) -> Option<HeldOk> {
        self.held.state()
    }

    fn confirm(&mut self, _: &egui::Context) -> Option<PrintAnswer> {
        if self.held.is_accepted() {
            return self.held.finish();
        }
        if self.held.is_waiting() || !self.settings_valid || !self.state.ready() {
            return None;
        }
        let answer = self.answer(PrintFinish::Print);
        if self.hold {
            self.held.file(answer);
            return None;
        }
        Some(answer)
    }

    fn json_fields(&self) -> Option<serde_json::Value> {
        let mut map = match serde_json::to_value(&self.fields).ok()? {
            serde_json::Value::Object(map) => map,
            _ => serde_json::Map::new(),
        };
        let settings = &self.state.settings;
        let printer = match &settings.destination {
            Destination::Printer(name) => name.clone().into(),
            Destination::File | _ => serde_json::Value::Null,
        };
        map.insert("printer".to_owned(), printer);
        map.insert("copies".to_owned(), settings.copies.into());
        map.insert("duplex".to_owned(), duplex_json(settings.duplex));
        map.insert("grayscale".to_owned(), settings.grayscale.into());
        map.insert("collate".to_owned(), settings.collate.into());
        if let Some(pager) = &self.preview_pager {
            map.insert("sheet".to_owned(), pager.shown.into());
            map.insert("sheets".to_owned(), pager.count.into());
        }
        let notes = self.sections.iter().flat_map(|section| &section.params);
        let notes = notes.filter(|param| matches!(param.kind, ParamKind::ReadOnlyText { .. }) && param.visible(&self.fields));
        map.insert("notes".to_owned(), notes.map(|param| serde_json::Value::from(param.key.clone())).collect());
        Some(serde_json::Value::Object(map))
    }

    fn set_json_field(&mut self, _: &egui::Context, field: &str, value: serde_json::Value) -> Result<(), String> {
        match field {
            "printer" => {
                let destination = match &value {
                    serde_json::Value::Null if self.layout == PrintLayout::Document => Some(Destination::File),
                    serde_json::Value::String(name) if self.state.printers.iter().any(|printer| printer.name == *name) => {
                        Some(Destination::Printer(name.clone()))
                    }
                    _ => None,
                };
                let destination = destination.ok_or_else(|| FieldRefusal::Rejects(&value).message(field))?;
                self.state.settings.destination = destination.clone();
                self.printer_chosen = Some(destination);
            }
            "copies" => {
                let copies = value.as_u64().and_then(|c| u32::try_from(c).ok()).filter(|c| (1..=MOST_COPIES).contains(c));
                self.state.settings.copies = copies.ok_or_else(|| FieldRefusal::Rejects(&value).message(field))?;
            }
            "duplex" => self.state.settings.duplex = duplex_from_json(&value).ok_or_else(|| FieldRefusal::Rejects(&value).message(field))?,
            "grayscale" => self.state.settings.grayscale = value.as_bool().ok_or_else(|| FieldRefusal::Rejects(&value).message(field))?,
            "collate" => self.state.settings.collate = value.as_bool().ok_or_else(|| FieldRefusal::Rejects(&value).message(field))?,
            _ => {
                let section =
                    self.sections.iter().find(|section| section.params.iter().any(|param| param.key == field || param.unit_key() == Some(field)));
                let section = section.ok_or_else(|| FieldRefusal::Unknown.message(field))?;
                return self.requests.set_field(&section.params, &mut self.fields, field, value);
            }
        }
        Ok(())
    }
}
