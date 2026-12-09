//! Armature's layouts: they arrange their children and add no meaning or
//! styling of their own, so moving content between arrangements never
//! changes it.
//!
//! [`ResizableSplit`] adds the one control a layout has: a separator that
//! resizes a split's panes.
//!
//! The gap between children is `--armature-space-4`. [`stack`] and
//! [`cluster`] set it as egui's item spacing, which layouts nested inside a
//! child inherit; set the spacing inside a child to change it there.

use crate::foundations::{self, Palette};

/// The tag of a [`Ui`] whose width its contents set, as a CSS box sized to
/// fit its contents, such as a message's note. Its value is the width, an
/// `f32`, the box takes for its other contents. A child that would fill the
/// width it is given takes only the width its contents need inside one, or
/// that width when it is wider.
pub(crate) const FITS_CONTENT: &str = "armature_egui::fits_content";

/// The width the nearest [`Ui`] tagged [`FITS_CONTENT`] around `ui` takes
/// for its other contents, if `ui` is inside one.
pub(crate) fn fits_content(ui: &Ui) -> Option<f32> {
    ui.stack()
        .iter()
        .find_map(|frame| frame.tags().get_downcast::<f32>(FITS_CONTENT).copied())
}
use crate::keys;
use egui::{Align, AsIdSalt, Id, IdSalt, Key, Layout, Rect, Role, Sense, Stroke, Ui, accesskit};

/// Below this width a [`grid`] has one column, as Armature's container
/// query sets.
const GRID_SINGLE_COLUMN_BELOW: f32 = 520.0;

/// Arrange children vertically, with the gap between them: Armature's
/// `stack`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// armature_egui::layouts::stack(ui, |ui| {
///     ui.label("First");
///     ui.label("Second");
/// });
/// # });
/// ```
pub fn stack<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = foundations::SPACE_4;
        add(ui)
    })
    .inner
}

/// Arrange children in a row, centred across it, that wraps when space runs
/// out: Armature's `cluster`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant};
///
/// armature_egui::layouts::cluster(ui, |ui| {
///     atoms::button(ui, "Save", ButtonVariant::Primary);
///     atoms::button(ui, "Cancel", ButtonVariant::Secondary);
/// });
/// # });
/// ```
pub fn cluster<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::splat(foundations::SPACE_4);
        add(ui)
    })
    .inner
}

/// Arrange `count` items in equal columns at least
/// [`foundations::LAYOUT_MIN_WIDTH`] wide, as many as fit, and one column
/// when the grid is narrower than 520 points: Armature's `grid`. Fewer items
/// than columns share the width. `item` draws the item at an index and the
/// grid returns what each returned.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let names = ["Alder", "Birch", "Cedar"];
/// armature_egui::layouts::grid(ui, names.len(), |ui, index| ui.label(names[index]));
/// # });
/// ```
pub fn grid<R>(ui: &mut Ui, count: usize, mut item: impl FnMut(&mut Ui, usize) -> R) -> Vec<R> {
    let width = ui.available_width();
    let columns = grid_columns(width, count);
    let column = column_width(width, columns);
    let mut drawn = Vec::with_capacity(count);
    stack(ui, |ui| {
        for row in (0..count).collect::<Vec<_>>().chunks(columns) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = foundations::SPACE_4;
                for &index in row {
                    let cell = egui::vec2(column, 0.0);
                    let shown =
                        ui.allocate_ui_with_layout(cell, Layout::top_down(Align::Min), |ui| {
                            ui.set_width(column);
                            item(ui, index)
                        });
                    drawn.push(shown.inner);
                }
            });
        }
    });
    drawn
}

/// Arrange two regions side by side in equal widths, the primary first,
/// and stack them when two of [`foundations::LAYOUT_MIN_WIDTH`] no longer
/// fit: Armature's `split`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// armature_egui::layouts::split(ui, |ui| ui.label("Records"), |ui| ui.label("Details"));
/// # });
/// ```
pub fn split<A, B>(
    ui: &mut Ui,
    primary: impl FnOnce(&mut Ui) -> A,
    secondary: impl FnOnce(&mut Ui) -> B,
) -> (A, B) {
    let width = ui.available_width();
    if !split_side_by_side(width) {
        return stack(ui, |ui| region(ui, width, primary, secondary));
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = foundations::SPACE_4;
        region(ui, column_width(width, 2), primary, secondary)
    })
    .inner
}

/// A [`split`] with a separator between its panes, which a person drags or
/// moves with the keys to resize them: Armature's split with a separator,
/// the APG Window Splitter.
///
/// The value is the primary pane's share of the split's width, a whole
/// percentage between a minimum and a maximum, 20 and 80 unless
/// [`ResizableSplit::bounds`] sets them, in steps of 5 unless
/// [`ResizableSplit::step`] sets it. The application owns it: draw the split
/// at the value it keeps, and keep [`SplitOutput::settled`] when it comes.
/// The split reports a settled value after each key that moves the
/// separator and when a drag ends, never during a drag.
///
/// The separator is one Tab stop, between the panes' contents. Left and
/// Right move it a step and stop at the bounds; Home and End go to the
/// bounds; no other key moves it. A drag moves it with the pointer, held
/// between the bounds, settles on the nearest whole percentage on release,
/// and does not move the focus. Narrower than two
/// [`foundations::LAYOUT_MIN_WIDTH`] and the gap, the panes stack, primary
/// first, and the separator is hidden and takes no focus.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::layouts::ResizableSplit;
///
/// let mut list_share = 40;
/// let shown = ResizableSplit::new("records", "Resize the list", list_share)
///     .show(ui, |ui| ui.label("List"), |ui| ui.label("Details"));
/// if let Some(settled) = shown.settled {
///     list_share = settled;
/// }
/// # });
/// ```
#[must_use = "draw the split with `show`"]
pub struct ResizableSplit<'a> {
    id_salt: IdSalt,
    label: &'a str,
    value: u8,
    min: u8,
    max: u8,
    step: u8,
}

/// What a [`ResizableSplit`] drew and what the person did with it.
#[derive(Debug)]
pub struct SplitOutput<A, B> {
    /// What the primary pane returned.
    pub primary: A,
    /// What the secondary pane returned.
    pub secondary: B,
    /// The value the separator settled on this frame, if it moved: keep it,
    /// and draw the split at it from now on.
    pub settled: Option<u8>,
}

impl<'a> ResizableSplit<'a> {
    /// A split whose separator is named `label`, such as "Resize the list",
    /// with the primary pane taking `value` percent of the width.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str, value: u8) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            value,
            min: 20,
            max: 80,
            step: 5,
        }
    }

    /// The smallest and largest value, each at most 100. Default 20 and 80.
    pub fn bounds(mut self, min: u8, max: u8) -> Self {
        let (min, max) = (min.min(100), max.min(100));
        (self.min, self.max) = (min.min(max), min.max(max));
        self
    }

    /// How far Left and Right move the separator. Default 5.
    pub fn step(mut self, step: u8) -> Self {
        self.step = step;
        self
    }

    /// Draw `primary`, the separator and `secondary`.
    pub fn show<A, B>(
        self,
        ui: &mut Ui,
        primary: impl FnOnce(&mut Ui) -> A,
        secondary: impl FnOnce(&mut Ui) -> B,
    ) -> SplitOutput<A, B> {
        let width = ui.available_width();
        if !split_side_by_side(width) {
            let (primary, secondary) = stack(ui, |ui| region(ui, width, primary, secondary));
            return SplitOutput {
                primary,
                secondary,
                settled: None,
            };
        }
        let id = ui.make_persistent_id(self.id_salt);
        let separator_id = id.with("separator");
        let drag_id = id.with("drag");
        let height_id = id.with("height");
        let value = self.value.clamp(self.min, self.max);
        let mut settled = self.keyed(ui, separator_id, value);
        let dragged: Option<f32> = ui.data(|data| data.get_temp(drag_id));
        let shown = dragged.unwrap_or(f32::from(settled.unwrap_or(value)));
        let (primary_width, secondary_width) = pane_widths(width, shown);
        let top_left = ui.cursor().min;
        let line_x = top_left.x + width * shown / 100.0;
        let (primary_ui, primary) = pane(ui, id.with("primary"), top_left, primary_width, primary);
        let primary_node = primary_ui.unique_id();
        let remembered: f32 = ui.data(|data| data.get_temp(height_id)).unwrap_or_default();
        let height = remembered.max(primary_ui.min_rect().height());
        let hit = Rect::from_min_size(
            egui::pos2(line_x - foundations::TARGET_SIZE / 2.0, top_left.y),
            egui::vec2(foundations::TARGET_SIZE, height),
        );
        let held = ui.memory(egui::Memory::focused);
        let response = ui.interact(hit, separator_id, Sense::DRAG | Sense::FOCUSABLE);
        let dropped = self.drag(ui, &response, drag_id, (top_left.x, width));
        settled = settled.or(dropped.filter(|at| *at != value));
        // A press on the separator leaves the focus where it was.
        let pressed = response.hovered() && ui.input(|input| input.pointer.any_click());
        if let Some(held) = held.filter(|held| pressed && *held != separator_id) {
            ui.memory_mut(|memory| memory.request_focus(held));
        }
        let reported = settled.unwrap_or_else(|| round_percent(shown));
        self.describe(ui, separator_id, reported, primary_node);
        let secondary_at =
            egui::pos2(top_left.x + primary_width + foundations::SPACE_4, top_left.y);
        let (secondary_ui, secondary) =
            pane(ui, id.with("secondary"), secondary_at, secondary_width, secondary);
        let drawn = primary_ui.min_rect().height().max(secondary_ui.min_rect().height());
        if (drawn - remembered).abs() > 0.5 {
            ui.data_mut(|data| data.insert_temp(height_id, drawn));
            ui.ctx().request_repaint();
        }
        let p = foundations::palette(ui);
        let line = Rect::from_min_max(
            egui::pos2(line_x, top_left.y),
            egui::pos2(line_x, top_left.y + drawn),
        );
        paint_separator(ui, &response, line, hit.with_max_y(top_left.y + drawn), p);
        ui.advance_cursor_after_rect(Rect::from_min_size(top_left, egui::vec2(width, drawn)));
        SplitOutput {
            primary,
            secondary,
            settled,
        }
    }

    /// The value the keys pressed on the focused separator settle on, if
    /// they move it from `value`.
    fn keyed(&self, ui: &Ui, separator_id: Id, value: u8) -> Option<u8> {
        if !ui.memory(|memory| memory.has_focus(separator_id)) {
            return None;
        }
        let mut at = value;
        for key in keys::pressed_alone(ui) {
            if let Some(to) = self.moved(at, key) {
                if matches!(key, Key::ArrowLeft | Key::ArrowRight) {
                    keys::hold_focus(ui);
                }
                at = to;
            }
        }
        (at != value).then_some(at)
    }

    /// Follow a drag of the separator across a split starting at `left` and
    /// `width` wide: keep the exact percentage under the pointer while it
    /// moves, and return the whole percentage it settles on when released.
    fn drag(
        &self,
        ui: &Ui,
        response: &egui::Response,
        drag_id: Id,
        (left, width): (f32, f32),
    ) -> Option<u8> {
        if !(response.dragged() || response.drag_stopped()) {
            return None;
        }
        let x = response.interact_pointer_pos()?.x - left;
        let exact = percent_at(x, width, self.min, self.max);
        let before: Option<f32> = ui.data(|data| data.get_temp(drag_id));
        // The separator follows the pointer once it moves, so a press and
        // release in place leaves it where it was.
        let moving = ui.input(|input| input.pointer.delta() != egui::Vec2::ZERO);
        if before.is_none() && !moving {
            return None;
        }
        if response.drag_stopped() {
            ui.data_mut(|data| data.remove::<f32>(drag_id));
            ui.ctx().request_repaint();
            Some(round_percent(exact))
        } else {
            if before != Some(exact) {
                ui.data_mut(|data| data.insert_temp(drag_id, exact));
                ui.ctx().request_repaint();
            }
            None
        }
    }

    /// The separator's node: a vertical splitter named by the label, with
    /// its whole-percentage value and bounds, controlling the primary pane.
    fn describe(&self, ui: &Ui, separator_id: Id, value: u8, primary: Id) {
        ui.ctx().accesskit_node_builder(separator_id, |node| {
            node.set_role(Role::Splitter);
            node.set_label(self.label);
            node.set_orientation(accesskit::Orientation::Vertical);
            node.set_numeric_value(f64::from(value));
            node.set_min_numeric_value(f64::from(self.min));
            node.set_max_numeric_value(f64::from(self.max));
            node.set_numeric_value_step(f64::from(self.step));
            node.set_controls(vec![primary.accesskit_id()]);
        });
    }

    /// Where `key` moves the separator from `value`, or `None` for a key that
    /// does not move it.
    fn moved(&self, value: u8, key: Key) -> Option<u8> {
        let to = match key {
            Key::ArrowLeft => value.saturating_sub(self.step),
            Key::ArrowRight => value.saturating_add(self.step),
            Key::Home => self.min,
            Key::End => self.max,
            _ => return None,
        };
        Some(to.clamp(self.min, self.max))
    }
}

/// One pane of a [`ResizableSplit`], `width` wide from `at`, keyed by
/// `scope_id` so its widgets keep their ids as the separator moves.
fn pane<R>(
    ui: &mut Ui,
    scope_id: Id,
    at: egui::Pos2,
    width: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> (Ui, R) {
    let builder = egui::UiBuilder::new()
        .scope_id(scope_id)
        .max_rect(Rect::from_min_size(at, egui::vec2(width, ui.available_height())))
        .layout(Layout::top_down(Align::Min));
    let mut pane = ui.new_child(builder);
    pane.set_width(width);
    let inner = add(&mut pane);
    (pane, inner)
}

/// Paint the separator's line, an accent cue while hovered or dragged, the
/// resize cursor, and the focus ring around the hit area.
fn paint_separator(ui: &Ui, response: &egui::Response, line: Rect, hit: Rect, p: Palette) {
    let active = response.hovered() || response.dragged();
    let stroke = if active {
        Stroke::new(foundations::CUE_WIDTH, p.accent)
    } else {
        Stroke::new(foundations::BORDER_WIDTH, p.line)
    };
    ui.painter().vline(line.center().x, line.y_range(), stroke);
    if active {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeColumn);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            hit,
            0.0,
            Stroke::new(foundations::FOCUS_WIDTH, p.focus),
            egui::StrokeKind::Outside,
        );
    }
}

/// The widths of a resizable split's primary and secondary panes across
/// `width`, with the primary taking `percent` of it, less half the gap that
/// holds the separator.
fn pane_widths(width: f32, percent: f32) -> (f32, f32) {
    let primary = (width * percent / 100.0 - foundations::SPACE_2).max(0.0);
    let secondary = (width - primary - foundations::SPACE_4).max(0.0);
    (primary, secondary)
}

/// The percentage of `width` at `x` from the split's start, held between
/// `min` and `max`.
fn percent_at(x: f32, width: f32, min: u8, max: u8) -> f32 {
    (x / width * 100.0).clamp(f32::from(min), f32::from(max))
}

/// The nearest whole percentage to `percent`, which is between 0 and 100.
fn round_percent(percent: f32) -> u8 {
    // A percentage between 0 and 100 rounds to a whole number in `u8`.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let whole = percent.round().clamp(0.0, 100.0) as u8;
    whole
}

/// Both regions of a [`split`], each `width` wide.
fn region<A, B>(
    ui: &mut Ui,
    width: f32,
    primary: impl FnOnce(&mut Ui) -> A,
    secondary: impl FnOnce(&mut Ui) -> B,
) -> (A, B) {
    let cell = egui::vec2(width, 0.0);
    let top_down = Layout::top_down(Align::Min);
    let first = ui.allocate_ui_with_layout(cell, top_down, |ui| {
        ui.set_width(width);
        primary(ui)
    });
    let second = ui.allocate_ui_with_layout(cell, top_down, |ui| {
        ui.set_width(width);
        secondary(ui)
    });
    (first.inner, second.inner)
}

/// Draw `add` as a nav layout: a region whose width decides whether a
/// [`crate::organisms::GroupedNav`] inside it shows its links or its picker,
/// as Armature's `armature-nav-layout` container does. A grouped navigation
/// cannot tell from its own width whether it sits in a side column or across
/// a narrow page, so the region around it says. The app shell's content area
/// is one; draw a page without the shell inside one too.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{GroupedNav, NavGroup};
///
/// let groups = [NavGroup { label: "Examples", links: &["Overview", "Guidance"] }];
/// armature_egui::layouts::nav_layout(ui, |ui| {
///     let _ = GroupedNav::new("components", "Example components", &groups).show(ui);
/// });
/// # });
/// ```
pub fn nav_layout<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let key = nav_layout_key();
    let width = ui.available_width();
    let outer: Option<f32> = ui.data(|data| data.get_temp(key));
    ui.data_mut(|data| data.insert_temp(key, width));
    let inner = add(ui);
    ui.data_mut(|data| match outer {
        Some(outer) => {
            data.insert_temp(key, outer);
        }
        None => data.remove::<f32>(key),
    });
    inner
}

/// The width of the nav layout being drawn, if one is.
pub(crate) fn nav_layout_width(ui: &Ui) -> Option<f32> {
    ui.data(|data| data.get_temp(nav_layout_key()))
}

/// Where a [`nav_layout`] keeps its width while its contents draw.
fn nav_layout_key() -> egui::Id {
    egui::Id::unique("armature_nav_layout")
}

/// How many columns a grid `width` wide gives `count` items: as many of the
/// minimum width as fit with the gaps, never more than the items, and at
/// least one.
fn grid_columns(width: f32, count: usize) -> usize {
    if width < GRID_SINGLE_COLUMN_BELOW {
        return 1;
    }
    let gap = foundations::SPACE_4;
    let fit = ((width + gap) / (foundations::LAYOUT_MIN_WIDTH + gap)).floor();
    // `fit` is a small whole number of columns; the cast keeps it.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fit = fit as usize;
    fit.min(count).max(1)
}

/// The width of each of `columns` equal columns across `width`, with the
/// gaps between them.
fn column_width(width: f32, columns: usize) -> f32 {
    // A column count is small; the cast is exact.
    #[expect(clippy::cast_precision_loss)]
    let columns = columns as f32;
    (width - foundations::SPACE_4 * (columns - 1.0)) / columns
}

/// Whether two split regions of the minimum width fit side by side.
fn split_side_by_side(width: f32) -> bool {
    width >= foundations::LAYOUT_MIN_WIDTH * 2.0 + foundations::SPACE_4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grid_fits_as_many_minimum_columns_as_the_width_holds() {
        assert_eq!(grid_columns(800.0, 9), 3, "3 * 192 + 2 * 16 = 608 fits; 4 does not");
        assert_eq!(grid_columns(824.0, 9), 4, "4 * 192 + 3 * 16 = 816 fits");
    }

    #[test]
    fn a_grid_has_no_more_columns_than_items_and_one_when_narrow() {
        assert_eq!(grid_columns(800.0, 2), 2);
        assert_eq!(grid_columns(519.0, 9), 1);
        assert_eq!(grid_columns(800.0, 0), 1);
    }

    #[test]
    fn columns_share_the_width_less_the_gaps() {
        assert!((column_width(800.0, 3) - (800.0 - 32.0) / 3.0).abs() < 0.001);
        assert!((column_width(300.0, 1) - 300.0).abs() < 0.001);
    }

    #[test]
    fn the_primary_pane_takes_its_share_less_half_the_gap() {
        let (primary, secondary) = pane_widths(1000.0, 40.0);
        assert!((primary - 392.0).abs() < 0.001, "400 less space-2");
        assert!((secondary - 592.0).abs() < 0.001, "the rest less space-4");
        assert!(pane_widths(1000.0, 0.0).0.abs() < 0.001, "never less than nothing");
    }

    #[test]
    fn the_pointer_gives_a_percentage_held_between_the_bounds() {
        assert!((percent_at(333.0, 1000.0, 20, 80) - 33.3).abs() < 0.001);
        assert!((percent_at(50.0, 1000.0, 20, 80) - 20.0).abs() < 0.001);
        assert!((percent_at(990.0, 1000.0, 20, 80) - 80.0).abs() < 0.001);
        assert_eq!(round_percent(33.5), 34);
        assert_eq!(round_percent(33.4), 33);
    }

    #[test]
    fn keys_step_toward_the_arrow_and_stop_at_the_bounds() {
        let split = ResizableSplit::new("split", "Resize", 50).bounds(20, 80).step(5);
        assert_eq!(split.moved(50, Key::ArrowLeft), Some(45));
        assert_eq!(split.moved(50, Key::ArrowRight), Some(55));
        assert_eq!(split.moved(22, Key::ArrowLeft), Some(20));
        assert_eq!(split.moved(78, Key::ArrowRight), Some(80));
        assert_eq!(split.moved(50, Key::Home), Some(20));
        assert_eq!(split.moved(50, Key::End), Some(80));
        for key in [
            Key::ArrowUp,
            Key::ArrowDown,
            Key::PageUp,
            Key::PageDown,
            Key::Enter,
        ] {
            assert_eq!(split.moved(50, key), None, "{key:?}");
        }
    }

    #[test]
    fn bounds_are_percentages_in_order() {
        let split = ResizableSplit::new("split", "Resize", 50).bounds(90, 120);
        assert_eq!((split.min, split.max), (90, 100));
        let split = ResizableSplit::new("split", "Resize", 50).bounds(70, 30);
        assert_eq!((split.min, split.max), (30, 70));
    }

    #[test]
    fn a_split_stacks_when_two_minimum_regions_no_longer_fit() {
        assert!(split_side_by_side(400.0));
        assert!(!split_side_by_side(399.0));
    }
}
