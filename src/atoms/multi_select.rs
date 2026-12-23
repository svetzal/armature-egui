//! Armature's select atom with `multiple`: a list box.

use super::accessible_name::AccessibleName;
use super::paint::{dashed_outline, focus_outline, full_opacity, invalid_stroke};
use crate::foundations::{self, Palette};
use crate::keys;
use egui::{AsIdSalt, IdSalt, Key, Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo, accesskit};

/// A list box that chooses any number of options: Armature's `select` with
/// `multiple`, as the WAI-ARIA multi-select Listbox pattern with its
/// recommended selection model, in which no key needs a modifier held.
///
/// The application owns which options are chosen: one flag in `selected`
/// for each option. The list box is one Tab stop. The focus enters on the
/// first chosen option, or on the first option when none is chosen. Up and
/// Down move the focus between the options without wrapping, and Home and End
/// go to the first and last. Space chooses or unchooses the focused option.
/// Shift with Up or Down moves the focus and chooses or unchooses the option
/// it lands on. A click on an option chooses or unchooses it. The response
/// reports a change when a choice changed.
///
/// It shows [`MultiSelect::rows`] options at a time, four unless set, and
/// scrolls the rest. Assistive technology finds a multi-selectable list box
/// whose options say whether they are chosen, with the focused option as its
/// active descendant. In a disabled [`Ui`] it is no Tab stop, ignores clicks
/// and draws Armature's disabled control.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{MultiSelect, label};
///
/// let options = ["Alder", "Birch", "Cedar", "Douglas fir", "Elm"];
/// let mut chosen = [false, true, false, false, false];
/// let shown = label(ui, "Trees");
/// let list = MultiSelect::new("trees", &options, &mut chosen).labelled_by(shown.id);
/// if ui.add(list).changed() {
///     // Act on the new choices.
/// }
/// # });
/// ```
#[must_use = "add the list box with `ui.add(list)`"]
pub struct MultiSelect<'a> {
    id_salt: IdSalt,
    options: &'a [&'a str],
    selected: &'a mut [bool],
    name: AccessibleName<'a>,
    rows: usize,
    invalid: bool,
}

impl<'a> MultiSelect<'a> {
    /// A list box of `options`, where `selected` holds whether each option
    /// is chosen. An option with no flag is not chosen and cannot be.
    pub fn new(id_salt: impl AsIdSalt, options: &'a [&'a str], selected: &'a mut [bool]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            options,
            selected,
            name: AccessibleName::None,
            rows: 4,
            invalid: false,
        }
    }

    /// Name the list box by a visible label, such as one from [`label`](super::label()).
    pub fn labelled_by(mut self, label: egui::Id) -> Self {
        self.name = AccessibleName::LabelledBy(label);
        self
    }

    /// Name the list box for assistive technology only.
    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.name = AccessibleName::Words(name);
        self
    }

    /// How many options show at a time, at least one. Default four, as a
    /// browser's multiple select.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Mark the list box invalid: Armature's error border, and an invalid
    /// state for assistive technology. Pair it with a visible error.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl egui::Widget for MultiSelect<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        let active_id = id.with("active");
        let enabled = ui.is_enabled();
        let focused = enabled && ui.memory(|memory| memory.has_focus(id));
        let mut list = ListState {
            active: None,
            moved: false,
            changed: false,
        };
        if focused {
            let entry = self.selected.iter().position(|chosen| *chosen).unwrap_or(0);
            let at = ui.data(|data| data.get_temp(active_id)).unwrap_or(entry);
            list.active = Some(at);
            list_keys(ui, &mut list, self.selected, self.options.len().saturating_sub(1));
        }

        let row_height = foundations::TARGET_SIZE + foundations::SPACE_1;
        #[allow(clippy::cast_precision_loss)]
        let shown = self.rows.min(self.options.len().max(1)) as f32;
        let height = row_height * shown + foundations::SPACE_1 * 2.0;
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
        paint_list_box(&full_opacity(ui), rect, enabled, self.invalid, p);

        let option_id = |index: usize| id.with(("option", index));
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let builder = egui::UiBuilder::new()
            .scope_id(id)
            .max_rect(rect.shrink(foundations::SPACE_1))
            .accessibility_role(Role::ListBox)
            .sense(sense);
        let selected = &*self.selected;
        let mut clicked = None;
        let mut response = ui
            .scope_builder(builder, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("options")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for (index, words) in self.options.iter().enumerate() {
                            let row = ListRow {
                                id: option_id(index),
                                words,
                                height: row_height,
                                chosen: selected.get(index).copied().unwrap_or(false),
                                active: focused && list.active == Some(index),
                            };
                            let option = list_option(ui, &row, p);
                            if row.active && list.moved {
                                ui.scroll_to_rect(option.rect, None);
                            }
                            if option.clicked() {
                                clicked = Some(index);
                            }
                        }
                    });
            })
            .response;
        if let Some(index) = clicked {
            list.active = Some(index);
            list.changed |= toggle(self.selected, index);
            response.request_focus();
        }
        response = self.name.apply(ui, response);
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_bounds(crate::a11y::bounds(rect));
            node.set_multiselectable();
            if let Some(active) = list.active.filter(|_| focused) {
                node.set_active_descendant(option_id(active).accesskit_id());
            }
            if self.invalid {
                node.set_invalid(accesskit::Invalid::True);
            }
        });
        let keep = list.active.filter(|_| focused || clicked.is_some());
        ui.data_mut(|data| match keep {
            Some(active) => {
                data.insert_temp(active_id, active);
            }
            None => data.remove::<usize>(active_id),
        });
        if response.has_focus() {
            keys::keep_page_keys(ui, response.id);
            focus_outline(ui, rect, foundations::RADIUS_BASE, p.focus);
        }
        if list.changed {
            response.mark_changed();
        }
        response
    }
}

/// A [`MultiSelect`]'s box: paper with the input border, the error border
/// while invalid, or Armature's disabled canvas and dashed boundary.
fn paint_list_box(painter: &egui::Painter, rect: Rect, enabled: bool, invalid: bool, p: Palette) {
    if !enabled {
        painter.rect_filled(rect, foundations::RADIUS_BASE, p.canvas);
        dashed_outline(painter, rect, p.control_border);
        return;
    }
    painter.rect_filled(rect, foundations::RADIUS_BASE, p.paper);
    let border = if invalid {
        invalid_stroke(p)
    } else {
        Stroke::new(foundations::BORDER_WIDTH, p.input_border)
    };
    painter.rect_stroke(rect, foundations::RADIUS_BASE, border, egui::StrokeKind::Inside);
}

/// What the keys and clicks did to a [`MultiSelect`] this frame.
struct ListState {
    /// The option with the focus, while the list box has it.
    active: Option<usize>,
    /// Whether the keys moved the focus to another option.
    moved: bool,
    /// Whether a choice changed.
    changed: bool,
}

/// Apply the keys pressed this frame to a focused [`MultiSelect`] whose last
/// option is `last`.
fn list_keys(ui: &Ui, state: &mut ListState, selected: &mut [bool], last: usize) {
    let Some(mut at) = state.active else {
        return;
    };
    for (key, modifiers) in keys::pressed(ui) {
        let to = match key {
            Key::ArrowDown => Some((at + 1).min(last)),
            Key::ArrowUp => Some(at.saturating_sub(1)),
            Key::Home => Some(0),
            Key::End => Some(last),
            _ => None,
        };
        let vertical = matches!(key, Key::ArrowDown | Key::ArrowUp);
        match to {
            Some(to) if modifiers.is_none() => {
                keys::hold_focus(ui);
                state.moved |= to != at;
                at = to;
            }
            Some(to) if vertical && modifiers.shift_only() => {
                keys::hold_focus(ui);
                if to != at {
                    at = to;
                    state.moved = true;
                    state.changed |= toggle(selected, at);
                }
            }
            None if key == Key::Space && modifiers.is_none() => {
                state.changed |= toggle(selected, at);
            }
            _ => {}
        }
    }
    state.active = Some(at);
}

/// Choose the option at `index` if it was not chosen, or unchoose it if it
/// was. Returns whether it has a flag to change.
fn toggle(selected: &mut [bool], index: usize) -> bool {
    selected.get_mut(index).is_some_and(|chosen| {
        *chosen = !*chosen;
        true
    })
}

/// One option of a [`MultiSelect`].
struct ListRow<'a> {
    id: egui::Id,
    words: &'a str,
    height: f32,
    chosen: bool,
    /// Whether the option has the focus.
    active: bool,
}

/// Draw one option of a [`MultiSelect`]: chosen, it has Armature's selected
/// surface and accent cue; with the focus, a focus ring inside its edges.
fn list_option(ui: &mut Ui, row: &ListRow<'_>, p: Palette) -> Response {
    let enabled = ui.is_enabled();
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), row.height), Sense::hover());
    // The focus stays on the list box: an option is clickable but never a
    // Tab stop.
    let sense = if enabled {
        Sense::CLICK
    } else {
        Sense::hover()
    };
    let option = ui.interact(rect, row.id, sense);
    option.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, enabled, row.words));
    ui.ctx().accesskit_node_builder(option.id, |node| node.set_selected(row.chosen));
    let painter = full_opacity(ui);
    if row.chosen {
        painter.rect_filled(rect, foundations::RADIUS_SMALL, p.selected);
        let cue = Rect::from_min_size(rect.min, egui::vec2(foundations::CUE_WIDTH, rect.height()));
        painter.rect_filled(cue, 0.0, if enabled { p.accent } else { p.muted });
    } else if enabled && option.hovered() {
        painter.rect_filled(rect, foundations::RADIUS_SMALL, p.hover);
    }
    if row.active {
        painter.rect_stroke(
            rect,
            foundations::RADIUS_SMALL,
            Stroke::new(foundations::FOCUS_WIDTH, p.focus),
            egui::StrokeKind::Inside,
        );
    }
    painter.text(
        rect.left_center() + egui::vec2(foundations::SPACE_2, 0.0),
        egui::Align2::LEFT_CENTER,
        row.words,
        egui::FontId::proportional(foundations::TEXT_CONTROL),
        if enabled { p.ink } else { p.muted },
    );
    option
}
