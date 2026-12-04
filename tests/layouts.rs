//! Layouts, observed through where they put their children.

mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::layouts::{cluster, grid, split, stack};
use egui_kittest::kittest::Queryable;
use support::harness;

#[test]
fn stack_puts_the_gap_between_children_stacked_vertically() {
    let harness = harness().build_ui(|ui| {
        stack(ui, |ui| {
            ui.label("First");
            ui.label("Second");
        });
    });
    let first = harness.get_by_label("First").rect();
    let second = harness.get_by_label("Second").rect();
    assert!((second.top() - first.bottom() - 16.0).abs() < 0.5);
    assert!((second.left() - first.left()).abs() < 0.5);
}

#[test]
fn cluster_puts_the_gap_between_children_in_a_row_that_wraps() {
    let names = ["Alpha", "Beta", "Gamma", "Delta"];
    let draw = move |ui: &mut egui::Ui| {
        cluster(ui, |ui| {
            for name in names {
                atoms::button(ui, name, ButtonVariant::Secondary);
            }
        });
    };
    let wide = harness().build_ui(draw);
    let alpha = wide.get_by_label("Alpha").rect();
    assert!(alpha.top() < 16.0, "the row starts at the top, not centred in the window");
    let beta = wide.get_by_label("Beta").rect();
    assert!((beta.left() - alpha.right() - 16.0).abs() < 0.5);
    assert!((beta.center().y - alpha.center().y).abs() < 0.5, "one row");
    let narrow = harness().with_size(egui::vec2(160.0, 300.0)).build_ui(draw);
    let alpha = narrow.get_by_label("Alpha").rect();
    let delta = narrow.get_by_label("Delta").rect();
    assert!(delta.top() >= alpha.bottom() + 16.0 - 0.5, "wraps onto a later row");
}

fn grid_of(width: f32, count: usize) -> egui_kittest::Harness<'static> {
    harness().with_size(egui::vec2(width, 400.0)).build_ui(move |ui| {
        let drawn = grid(ui, count, |ui, index| {
            ui.label(format!("Item {index}"));
            index
        });
        assert_eq!(drawn, (0..count).collect::<Vec<_>>());
    })
}

#[test]
fn grid_fills_rows_of_equal_columns_of_the_minimum_width() {
    // 800 less the 8 point margins leaves 784: three columns of 250.67.
    let harness = grid_of(800.0, 5);
    let item = |index: usize| harness.get_by_label(&format!("Item {index}")).rect();
    assert!((item(1).left() - item(0).left() - (784.0 - 32.0) / 3.0 - 16.0).abs() < 0.5);
    assert!((item(3).left() - item(0).left()).abs() < 0.5, "the fourth item starts a row");
    assert!((item(3).top() - item(0).bottom() - 16.0).abs() < 0.5);
}

#[test]
fn a_narrow_grid_has_one_column_and_few_items_share_the_width() {
    let narrow = grid_of(500.0, 3);
    let first = narrow.get_by_label("Item 0").rect();
    let second = narrow.get_by_label("Item 1").rect();
    assert!((second.left() - first.left()).abs() < 0.5, "one column");
    let few = grid_of(800.0, 2);
    let first = few.get_by_label("Item 0").rect();
    let second = few.get_by_label("Item 1").rect();
    assert!((second.left() - first.left() - (784.0 - 16.0) / 2.0 - 16.0).abs() < 0.5);
}

fn split_at(width: f32) -> egui_kittest::Harness<'static> {
    harness().with_size(egui::vec2(width, 300.0)).build_ui(|ui| {
        let (primary, secondary) =
            split(ui, |ui| ui.label("Records").rect, |ui| ui.label("Details").rect);
        assert!(primary.left() <= secondary.left());
    })
}

#[test]
fn split_puts_two_equal_regions_side_by_side_and_stacks_them_when_narrow() {
    let wide = split_at(800.0);
    let records = wide.get_by_label("Records").rect();
    let details = wide.get_by_label("Details").rect();
    assert!((details.left() - records.left() - (784.0 - 16.0) / 2.0 - 16.0).abs() < 0.5);
    assert!((details.top() - records.top()).abs() < 0.5);
    let narrow = split_at(400.0);
    let records = narrow.get_by_label("Records").rect();
    let details = narrow.get_by_label("Details").rect();
    assert!((details.left() - records.left()).abs() < 0.5, "384 holds no two regions");
    assert!((details.top() - records.bottom() - 16.0).abs() < 0.5);
}
