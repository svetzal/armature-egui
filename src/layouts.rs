//! Armature's layouts: they arrange their children and add no meaning or
//! styling of their own, so moving content between arrangements never
//! changes it.
//!
//! The gap between children is `--armature-space-4`. [`stack`] and
//! [`cluster`] set it as egui's item spacing, which layouts nested inside a
//! child inherit; set the spacing inside a child to change it there.

use crate::foundations;
use egui::{Align, Layout, Ui};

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
    fn a_split_stacks_when_two_minimum_regions_no_longer_fit() {
        assert!(split_side_by_side(400.0));
        assert!(!split_side_by_side(399.0));
    }
}
