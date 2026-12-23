//! One tab in a tab list.

use super::paint::focus_outline;
use super::words_row::words_row;
use crate::foundations;
use egui::{Rect, Response, Role, Sense, Ui, WidgetInfo};

/// One tab in a tab list: Armature's `tab` atom.
///
/// The tab's words are muted, or ink when it is selected, with a bar in the
/// selected cue colour along its lower edge. Only the selected tab is a Tab
/// stop; [`crate::organisms::Tabs`] moves between the others with the arrow
/// keys. A click or Enter or Space on a tab reports a click, so the
/// application can select it; a clicked tab takes the focus.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Tab;
///
/// let mut selected = 0;
/// for (index, words) in ["First", "Second"].into_iter().enumerate() {
///     if ui.add(Tab::new(words).selected(index == selected)).clicked() {
///         selected = index;
///     }
/// }
/// # });
/// ```
#[must_use = "add the tab with `ui.add`"]
pub struct Tab<'a> {
    label: &'a str,
    selected: bool,
    stop: Option<bool>,
    vertical: bool,
    id: Option<egui::Id>,
    width: f32,
}

impl<'a> Tab<'a> {
    /// An unselected tab named `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            selected: false,
            stop: None,
            vertical: false,
            id: None,
            width: 0.0,
        }
    }

    /// Whether this tab is the selected one.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Whether Tab reaches this tab, in place of "only when selected": a tab
    /// list keeps the focused tab its Tab stop.
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.stop = Some(tab_stop);
        self
    }

    /// Put the selected bar along the trailing edge, for a vertical list.
    pub(crate) fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Give the tab a known id, so its list can move the focus to it.
    pub(crate) fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Make the tab at least `width` wide, as wide as a vertical list.
    pub(crate) fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// How wide the tab is with its words on one line.
    pub(crate) fn natural_width(&self, ui: &Ui) -> f32 {
        words_row(ui, self.label).1.x
    }
}

impl egui::Widget for Tab<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let (galley, natural) = words_row(ui, self.label);
        let size = egui::vec2(natural.x.max(self.width), natural.y);
        let sense = if self.stop.unwrap_or(self.selected) {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let (rect, response) = match self.id {
            Some(id) => {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                (rect, ui.interact(rect, id, sense))
            }
            None => ui.allocate_exact_size(size, sense),
        };
        if response.clicked() {
            response.request_focus();
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Tab, ui.is_enabled(), self.label));
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_selected(self.selected));
        let painter = ui.painter();
        if response.hovered() {
            painter.rect_filled(rect, 0.0, p.hover);
        }
        let ink = if self.selected { p.ink } else { p.muted };
        let at =
            egui::pos2(rect.left() + foundations::SPACE_3, rect.center().y - galley.size().y / 2.0);
        painter.galley(at, galley, ink);
        if self.selected {
            let bar = if self.vertical {
                Rect::from_min_max(
                    egui::pos2(rect.right() - foundations::CUE_WIDTH, rect.top()),
                    rect.max,
                )
            } else {
                Rect::from_min_max(
                    egui::pos2(rect.left(), rect.bottom() - foundations::CUE_WIDTH),
                    rect.max,
                )
            };
            painter.rect_filled(bar, 0.0, p.selected_cue);
        }
        if response.has_focus() {
            focus_outline(ui, rect, 0.0, p.focus);
        }
        response
    }
}
