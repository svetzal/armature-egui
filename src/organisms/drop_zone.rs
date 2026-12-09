//! Armature's drop zone: where a person drops files, with a "Choose files"
//! control for everyone who does not drag.

use crate::a11y::BoundedScope as _;
use crate::atoms::{self, Button, ButtonVariant};
use crate::foundations;
use crate::icons::{self, Icon};
use crate::molecules;
use egui::{AsIdSalt, FontId, IdSalt, Response, RichText, Role, Stroke, Ui, UiBuilder};

/// What a [`DropZone`] reports.
#[derive(Debug)]
#[must_use = "open the file chooser on `choose` and add the `dropped` files"]
pub struct DropZoneOutput {
    /// The person activated "Choose files": open the platform's file
    /// chooser and add what they choose, as a drop adds files.
    pub choose: bool,
    /// The files dropped on the zone this frame, as egui's integration
    /// gives them.
    pub dropped: Vec<egui::DroppedFileHandle>,
    /// The zone's response.
    pub response: Response,
}

/// Where a person drops files to upload: Armature's `drop_zone` organism.
///
/// A named group, on the canvas in a dashed border, that holds the upload
/// icon, the title ("Drop files here"), "or" and the "Choose files" control,
/// centred in a column, then the hint and error. While files are dragged
/// over it, it is the selected surface in a solid selected-cue border, so
/// the state is a shape as well as a colour. Files dropped anywhere on it
/// come back in [`DropZoneOutput::dropped`].
///
/// "Choose files" is the zone's one Tab stop, a secondary button: Enter,
/// Space or a click report [`DropZoneOutput::choose`], and the application
/// opens the platform's file chooser, such as with the `rfd` crate. egui
/// has no file chooser of its own. The zone itself takes no focus.
///
/// Which files are accepted, how many and how large is the application's:
/// say so in the hint, and report a refusal in the error, which makes the
/// control invalid. The zone does not list files; pair it with
/// [`crate::organisms::Attachments`]. Nothing in it is a live region.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::DropZone;
///
/// let output = DropZone::new("documents").hint("PDF or image, up to 10 MB").show(ui);
/// if output.choose {
///     // Open the platform's file chooser.
/// }
/// for file in output.dropped {
///     let _ = file.path();
/// }
/// # });
/// ```
#[must_use = "show the drop zone with `DropZone::show`"]
pub struct DropZone<'a> {
    id_salt: IdSalt,
    title: &'a str,
    or: &'a str,
    choose: &'a str,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> DropZone<'a> {
    /// A drop zone. `id_salt` tells drop zones apart.
    pub fn new(id_salt: impl AsIdSalt) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            title: "Drop files here",
            or: "or",
            choose: "Choose files",
            hint: None,
            error: None,
        }
    }

    /// The title that names the zone. Default "Drop files here".
    pub const fn title(mut self, words: &'a str) -> Self {
        self.title = words;
        self
    }

    /// The word between the title and the control. Default "or".
    pub const fn or_label(mut self, words: &'a str) -> Self {
        self.or = words;
        self
    }

    /// The control's words. Default "Choose files".
    pub const fn choose_label(mut self, words: &'a str) -> Self {
        self.choose = words;
        self
    }

    /// What the zone accepts, such as "PDF or image, up to 10 MB".
    pub const fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Why files were refused, or `None`.
    pub const fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    /// Draw the zone.
    pub fn show(self, ui: &mut Ui) -> DropZoneOutput {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        // The surface is drawn behind the contents once their size is known.
        let background = ui.painter().add(egui::Shape::Noop);
        let pad = foundations::SPACE_6 + foundations::BORDER_WIDTH;
        let group = UiBuilder::new()
            .scope_id(id)
            .layout(egui::Layout::top_down(egui::Align::Center))
            .accessibility_role(Role::Group);
        let mut choose = None;
        let shown = ui.scope_with_bounds(group, |ui| {
            let group_id = ui.unique_id();
            egui::Frame::new().inner_margin(foundations::margin(pad)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                let size = egui::Vec2::splat(foundations::TEXT_LARGE);
                let (_, mark) = ui.allocate_space(size);
                icons::paint(ui.painter(), mark, Icon::Upload, p.muted);
                let title = ui.add(centred(
                    RichText::new(self.title)
                        .font(foundations::emphasis(ui, foundations::TEXT_BASE)),
                    p.ink,
                ));
                ui.ctx().accesskit_node_builder(group_id, |node| {
                    node.push_labelled_by(title.id.accesskit_id());
                });
                let base = FontId::proportional(foundations::TEXT_BASE);
                ui.add(centred(RichText::new(self.or).font(base), p.muted));
                let button = ui.add(Button::new(self.choose).variant(ButtonVariant::Secondary));
                choose = Some(button.clicked());
                messages(ui, &[group_id, button.id], self.hint, self.error);
            });
        });
        let response = shown.response;
        let rect = response.rect;
        let (hovered, dropped) = ui.input(|input| {
            let here = input.pointer.latest_pos().is_none_or(|at| rect.contains(at));
            let hovered = here && !input.raw.hovered_files.is_empty();
            let dropped = if here {
                input.raw.dropped_files.clone()
            } else {
                Vec::new()
            };
            (hovered, dropped)
        });
        let surface = if hovered {
            egui::Shape::Rect(egui::epaint::RectShape::new(
                rect,
                foundations::RADIUS_PANEL,
                p.selected,
                Stroke::new(foundations::BORDER_WIDTH, p.selected_cue),
                egui::StrokeKind::Inside,
            ))
        } else {
            let mut shapes = vec![egui::Shape::rect_filled(
                rect,
                foundations::RADIUS_PANEL,
                p.canvas,
            )];
            shapes.extend(atoms::dashed_rounded_shapes(rect, foundations::RADIUS_PANEL, p.line));
            egui::Shape::Vec(shapes)
        };
        ui.painter().set(background, surface);
        if hovered {
            ui.ctx().request_repaint();
        }
        DropZoneOutput {
            choose: choose.unwrap_or(false),
            dropped,
            response,
        }
    }
}

/// `words` in `colour`, centred and wrapping where they must.
fn centred(words: RichText, colour: egui::Color32) -> egui::Label {
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    egui::Label::new(words.color(colour).line_height(Some(line))).wrap()
}

/// The hint and error below the control, describing `described`.
fn messages(ui: &mut Ui, described: &[egui::Id], hint: Option<&str>, error: Option<&str>) {
    let p = foundations::palette(ui);
    molecules::field_messages(ui, described, hint, error, p);
}
