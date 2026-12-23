//! A tab list and the panel of the selected tab.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::keys;
use egui::{
    Align, AsIdSalt, Id, IdSalt, Key, Layout, Rect, Role, Sense, Stroke, Ui, Vec2, accesskit,
};

/// A tab list with one panel: Armature's `tabs` organism, the WAI-ARIA
/// Tabs pattern with manual activation.
///
/// The application owns the selected tab: [`Tabs::show`] draws the tabs and
/// the selected tab's panel, and reports in [`TabsResponse::chosen`] a tab
/// the person selected with a click, Enter or Space. Only the selected tab's
/// panel is drawn, so a panel that costs work costs nothing until chosen.
///
/// The tab list is one Tab stop, on the selected tab. Left and Right (Up and
/// Down in a vertical list) move the focus to the previous or next tab and
/// wrap; Home and End go to the first and last. Moving the focus does not
/// select. Tab moves on into the panel, which takes the focus itself so the
/// keyboard reaches a panel without a control, and Shift+Tab from the panel
/// returns to the selected tab.
///
/// The tabs sit in a row above the panel on a line that spans the row;
/// [`Tabs::vertical`] stands them at the panel's leading edge instead.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Paragraph;
/// use armature_egui::organisms::Tabs;
///
/// let mut selected = 0;
/// let words = ["Refreshed 0 times.", "No notes yet."];
/// let shown = Tabs::new("record", "Example record", &["Overview", "Notes"], selected)
///     .show(ui, |ui, index| ui.add(Paragraph::new(words[index])));
/// if let Some(chosen) = shown.chosen {
///     selected = chosen;
/// }
/// # });
/// ```
#[must_use = "show the tabs with `Tabs::show`"]
pub struct Tabs<'a> {
    id_salt: IdSalt,
    label: &'a str,
    labels: &'a [&'a str],
    selected: usize,
    vertical: bool,
}

/// What [`Tabs`] reports in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabsResponse<R> {
    /// The tab the person selected this frame.
    pub chosen: Option<usize>,
    /// What the panel returned, unless there are no tabs.
    pub inner: Option<R>,
}

impl<'a> Tabs<'a> {
    /// A tab list named `label` with `tabs`, of which `selected` is the
    /// selected one. A `selected` past the end selects the last tab.
    pub fn new(
        id_salt: impl AsIdSalt,
        label: &'a str,
        tabs: &'a [&'a str],
        selected: usize,
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            labels: tabs,
            selected,
            vertical: false,
        }
    }

    /// Stand the tab list at the panel's leading edge.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Draw the tabs, then `panel` for the selected tab's index.
    pub fn show<R>(self, ui: &mut Ui, panel: impl FnOnce(&mut Ui, usize) -> R) -> TabsResponse<R> {
        let Some(last) = self.labels.len().checked_sub(1) else {
            return TabsResponse {
                chosen: None,
                inner: None,
            };
        };
        let id = ui.make_persistent_id(self.id_salt);
        let tab_id = |index: usize| id.with(("tab", index));
        let selected = self.selected.min(last);
        let focused = (0..=last).find(|index| ui.memory(|memory| memory.has_focus(tab_id(*index))));
        let stop = match focused.and_then(|index| tab_move(ui, index, last, self.vertical)) {
            Some(target) => {
                ui.memory_mut(|memory| memory.request_focus(tab_id(target)));
                target
            }
            None => focused.unwrap_or(selected),
        };
        let panel_scope = id.with(("panel", selected));
        let tab_list = TabList {
            label: self.label,
            panel: panel_scope,
            tabs: self.labels,
            selected,
            stop,
            vertical: self.vertical,
        };
        let p = foundations::palette(ui);
        let line = Stroke::new(foundations::BORDER_WIDTH, p.line);
        let shown = if self.vertical {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (chosen, rect) = tab_list.show(ui, tab_id);
                ui.painter().vline(rect.right(), rect.y_range(), line);
                ui.add_space(foundations::BORDER_WIDTH + foundations::SPACE_4);
                (
                    chosen,
                    tab_panel(ui, p, panel_scope, tab_id(selected), |ui| panel(ui, selected)),
                )
            })
        } else {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let width = ui.available_width();
                let (chosen, rect) = tab_list.show(ui, tab_id);
                let row = egui::Rangef::new(rect.left(), rect.left() + width);
                ui.painter().hline(row, rect.bottom(), line);
                ui.add_space(foundations::BORDER_WIDTH + foundations::SPACE_4);
                (
                    chosen,
                    tab_panel(ui, p, panel_scope, tab_id(selected), |ui| panel(ui, selected)),
                )
            })
        };
        let (chosen, inner) = shown.inner;
        TabsResponse {
            chosen,
            inner: Some(inner),
        }
    }
}

/// The tabs of a [`Tabs`] as it draws them in a frame.
struct TabList<'a> {
    label: &'a str,
    /// The selected tab's panel, which that tab controls.
    panel: Id,
    tabs: &'a [&'a str],
    selected: usize,
    /// The tab Tab reaches: the focused tab, else the selected one.
    stop: usize,
    vertical: bool,
}

impl TabList<'_> {
    /// Draw the tab list. Returns the tab chosen this frame and the list's
    /// rectangle.
    fn show(&self, ui: &mut Ui, tab_id: impl Fn(usize) -> Id) -> (Option<usize>, Rect) {
        let orientation = if self.vertical {
            accesskit::Orientation::Vertical
        } else {
            accesskit::Orientation::Horizontal
        };
        let width = self
            .tabs
            .iter()
            .map(|words| atoms::Tab::new(words).natural_width(ui))
            .fold(0.0, f32::max);
        let list = egui::UiBuilder::new()
            .accessibility_role(Role::TabList)
            .accessibility_label(self.label)
            .layout(if self.vertical {
                Layout::top_down(Align::Min)
            } else {
                Layout::left_to_right(Align::Min).with_main_wrap(true)
            });
        let shown = ui.scope_with_bounds(list, |ui| {
            ui.ctx()
                .accesskit_node_builder(ui.unique_id(), |node| node.set_orientation(orientation));
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let mut chosen = None;
            for (index, words) in self.tabs.iter().enumerate() {
                let mut tab = atoms::Tab::new(words)
                    .selected(index == self.selected)
                    .tab_stop(index == self.stop)
                    .id(tab_id(index));
                if self.vertical {
                    tab = tab.vertical().width(width);
                }
                if ui.add(tab).clicked() {
                    chosen = Some(index);
                }
                if index == self.selected {
                    let panel = self.panel.accesskit_id();
                    ui.ctx()
                        .accesskit_node_builder(tab_id(index), |node| node.push_controlled(panel));
                }
            }
            chosen
        });
        (shown.inner, shown.response.rect)
    }
}

/// The tab the arrow keys, Home or End move the focus to from the focused
/// tab `index`. Holds egui's own arrow movement while the focus is on a tab.
fn tab_move(ui: &Ui, index: usize, last: usize, vertical: bool) -> Option<usize> {
    let (previous, next) = if vertical {
        (Key::ArrowUp, Key::ArrowDown)
    } else {
        (Key::ArrowLeft, Key::ArrowRight)
    };
    let mut target = None;
    for key in keys::pressed_alone(ui) {
        let from = target.unwrap_or(index);
        let to = match key {
            _ if key == next => Some(if from == last { 0 } else { from + 1 }),
            _ if key == previous => Some(if from == 0 { last } else { from - 1 }),
            Key::Home => Some(0),
            Key::End => Some(last),
            _ => None,
        };
        if matches!(key, Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight) {
            keys::hold_focus(ui);
        }
        target = to.or(target);
    }
    target
}

/// The tab panel `id`, named by its tab `tab`, which takes the focus itself.
fn tab_panel<R>(ui: &mut Ui, p: Palette, id: Id, tab: Id, add: impl FnOnce(&mut Ui) -> R) -> R {
    let panel = egui::UiBuilder::new()
        .scope_id(id)
        .accessibility_role(Role::TabPanel)
        .sense(Sense::focusable_noninteractive())
        .layout(Layout::top_down(Align::Min));
    let shown = ui.scope_with_bounds(panel, |ui| {
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.push_labelled_by(tab.accesskit_id());
        });
        add(ui)
    });
    if shown.response.has_focus() {
        atoms::focus_outline(ui, shown.response.rect, 0.0, p.focus);
    }
    shown.inner
}
