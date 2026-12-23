//! One action in a menu.

use super::status::Tone;
use super::words_row::words_row;
use crate::foundations;
use egui::{Response, Role, Sense, Stroke, Ui, WidgetInfo};

/// One action in a menu: Armature's `menu_item` atom, with the `menuitem`
/// role. [`crate::organisms::ActionMenu`] draws its items with it.
///
/// Its words are its name. [`Tone::Error`] marks a destructive action with
/// error words. A disabled item stays focusable, as the menu pattern
/// expects: it is reported disabled, draws muted words and never reports a
/// click. Enter and Space activate an enabled item; check
/// [`Response::clicked`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{MenuItem, Tone};
///
/// if ui.add(MenuItem::new("Remove…").tone(Tone::Error)).clicked() {}
/// ui.add(MenuItem::new("Archive").disabled(true));
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the item with `ui.add(menu_item)`"]
pub struct MenuItem<'a> {
    label: &'a str,
    tone: Tone,
    disabled: bool,
    id: Option<egui::Id>,
    width: f32,
}

impl<'a> MenuItem<'a> {
    /// An enabled, neutral item named `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            tone: Tone::Neutral,
            disabled: false,
            id: None,
            width: 0.0,
        }
    }

    /// [`Tone::Error`] marks a destructive action. Other tones look neutral.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A disabled item does nothing but keeps its place in the focus order.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The item's words.
    pub(crate) fn label(&self) -> &'a str {
        self.label
    }

    /// Give the item a known id, so its menu can move the focus to it.
    pub(crate) fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Make the item at least `width` wide, as wide as its menu's widest.
    pub(crate) fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// How wide the item is with its words on one line.
    pub(crate) fn natural_width(&self, ui: &Ui) -> f32 {
        words_row(ui, self.label).1.x
    }
}

impl egui::Widget for MenuItem<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let (galley, natural) = words_row(ui, self.label);
        let size = egui::vec2(natural.x.max(self.width), natural.y);
        let (rect, mut response) = match self.id {
            Some(id) => {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                (rect, ui.interact(rect, id, Sense::click()))
            }
            None => ui.allocate_exact_size(size, Sense::click()),
        };
        let enabled = ui.is_enabled() && !self.disabled;
        response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, enabled, self.label));
        if !enabled {
            response.flags.remove(egui::response::Flags::CLICKED);
            response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
        }
        let painter = ui.painter();
        let focused = response.has_focus();
        if focused || (enabled && response.hovered()) {
            painter.rect_filled(rect, foundations::RADIUS_SMALL, p.hover);
        }
        let ink = match (enabled, self.tone) {
            (false, _) => p.muted,
            (true, Tone::Error) => p.error_emphasis,
            (true, _) => p.ink,
        };
        let at =
            egui::pos2(rect.left() + foundations::SPACE_3, rect.center().y - galley.size().y / 2.0);
        painter.galley(at, galley, ink);
        if focused {
            painter.rect_stroke(
                rect,
                foundations::RADIUS_SMALL,
                Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                egui::StrokeKind::Inside,
            );
        }
        response
    }
}
