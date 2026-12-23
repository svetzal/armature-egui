//! One selectable row in a list.

use crate::foundations;
use egui::{
    AsIdSalt, Color32, FontId, IdSalt, Rect, Response, Role, Sense, Stroke, Ui, Widget, WidgetInfo,
};

/// A selectable row with a label and an optional secondary line: Armature's
/// `list_row`.
///
/// The row is one single-select listbox option named by its label, which
/// reports whether it is selected. Place rows in a [`Ui`] whose
/// accessibility role is a list box, named for what it lists, as
/// [`crate::templates::ListInspector`] does. A selected row has the selected
/// surface and an accent bar along its leading edge, so selection never rests
/// on colour alone. The secondary line describes the row. Each row ends in a
/// one-point divider.
///
/// The row is at least [`foundations::ROW_HEIGHT`] tall, divider included,
/// and grows with its text, which wraps: a row with a secondary line is 61
/// points tall. The label is [`foundations::TEXT_CONTROL`] at the emphasis
/// weight; the secondary line is muted [`foundations::TEXT_MICRO`]. The focus
/// ring sits inside the row and covers the selected bar.
///
/// The caller owns selection: check [`Response::clicked`] and pass the new
/// state back on the next frame. Give each row an `id_salt` drawn from the
/// record it shows, so focus follows the record when the list changes.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::ListRow;
///
/// let listbox = egui::UiBuilder::new()
///     .accessibility_role(egui::accesskit::Role::ListBox)
///     .accessibility_label("Trees");
/// ui.scope_builder(listbox, |ui| {
///     let row = ListRow::new("alder", "Alder").secondary("Wet ground").selected(true);
///     if ui.add(row).clicked() {
///         // Select the alder.
///     }
/// });
/// # });
/// ```
#[must_use = "add the row with `ui.add(row)`"]
pub struct ListRow<'a> {
    id_salt: IdSalt,
    label: &'a str,
    secondary: Option<&'a str>,
    selected: bool,
    tab_stop: bool,
}

impl<'a> ListRow<'a> {
    /// A row named `label`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            secondary: None,
            selected: false,
            tab_stop: true,
        }
    }

    /// Whether Tab can reach the row. A list that is one Tab stop makes
    /// only one row reachable and moves the focus between rows itself.
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// A second, muted line beneath the label.
    pub fn secondary(mut self, secondary: &'a str) -> Self {
        self.secondary = Some(secondary);
        self
    }

    /// Whether the row shows the selected state.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl Widget for ListRow<'_> {
    /// Returns the row's response. Its rectangle includes the divider.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let width = ui.available_width();
        let text_width = (width - foundations::SPACE_4 * 2.0).max(0.0);
        let label_font = foundations::emphasis(ui, foundations::TEXT_CONTROL);
        let lines: Vec<_> =
            std::iter::once(foundations::text_block(ui, self.label, label_font, p.ink, text_width))
                .chain(self.secondary.map(|text| {
                    let font = FontId::proportional(foundations::TEXT_MICRO);
                    foundations::text_block(ui, text, font, p.muted, text_width)
                }))
                .collect();
        let text_height: f32 = lines.iter().map(|line| line.height).sum();
        let height = (text_height + foundations::SPACE_3 * 2.0 + foundations::BORDER_WIDTH)
            .max(foundations::ROW_HEIGHT);
        let (_, rect) = ui.allocate_space(egui::vec2(width, height));
        let sense = if self.tab_stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let response = ui.interact(rect, ui.make_persistent_id(self.id_salt), sense);
        response
            .widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, ui.is_enabled(), self.label));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_selected(self.selected);
            if let Some(secondary) = self.secondary {
                node.set_description(secondary);
            }
        });
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let fill = if self.selected {
                p.selected
            } else if response.hovered() || response.has_focus() {
                p.hover
            } else {
                Color32::TRANSPARENT
            };
            painter.rect_filled(rect, 0.0, fill);
            let divider_top = rect.bottom() - foundations::BORDER_WIDTH;
            if self.selected {
                let cue = Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.left() + foundations::CUE_WIDTH, divider_top),
                );
                painter.rect_filled(cue, 0.0, p.accent);
            }
            let divider = Rect::from_min_max(egui::pos2(rect.left(), divider_top), rect.max);
            painter.rect_filled(divider, 0.0, p.line);
            let mut top = rect.top() + (divider_top - rect.top() - text_height) / 2.0;
            for line in lines {
                painter.galley(
                    egui::pos2(rect.left() + foundations::SPACE_4, top),
                    line.galley,
                    p.ink,
                );
                top += line.height;
            }
            if response.has_focus() {
                painter.rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                    egui::StrokeKind::Inside,
                );
            }
        }
        response
    }
}
