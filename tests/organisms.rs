//! Organisms other than the data table, observed through the accessibility tree.

mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::organisms::panel;
use egui::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

#[test]
fn panel_is_a_region_named_by_its_level_two_heading() {
    let harness = harness().build_ui(|ui| {
        panel(ui, "Usage", |_| (), |ui| ui.label("Nothing used yet."));
    });
    let region = harness.get_by_role_and_label(Role::Region, "Usage");
    let heading = region.get_by_role_and_label(Role::Heading, "Usage");
    assert_eq!(heading.accesskit_node().level(), Some(2));
    let contents = region.get_by_label("Nothing used yet.").rect();
    assert!(
        (contents.top() - heading.rect().bottom() - 16.0).abs() < 0.5,
        "contents start 16 points below the heading row"
    );
}

#[test]
fn panel_returns_what_its_actions_and_contents_return() {
    let mut harness = harness().build_ui_state(
        |ui, refreshed: &mut bool| {
            let (refresh, answer) = panel(
                ui,
                "Usage",
                |ui| atoms::button(ui, "Refresh", ButtonVariant::Secondary).clicked(),
                |_| 42,
            );
            assert_eq!(answer, 42);
            *refreshed |= refresh;
        },
        false,
    );
    let heading = harness.get_by_role_and_label(Role::Heading, "Usage").rect();
    let action = harness.get_by_role_and_label(Role::Button, "Refresh").rect();
    assert!(action.left() > heading.right(), "actions sit at the trailing edge");
    assert!((action.center().y - heading.center().y).abs() < 0.5, "{action:?} {heading:?}");
    harness.get_by_label("Refresh").click();
    harness.run();
    assert!(*harness.state());
}

#[test]
fn panels_side_by_side_settle_with_their_own_heading_rows() {
    let mut harness = harness().build_ui(|ui| {
        ui.columns(2, |columns| {
            panel(
                &mut columns[0],
                "Taller",
                |ui| atoms::button(ui, "Go", ButtonVariant::Primary),
                |ui| ui.label("First"),
            );
            panel(&mut columns[1], "Plain", |_| (), |ui| ui.label("Second"));
        });
    });
    harness.run();
    let plain = harness.get_by_role_and_label(Role::Heading, "Plain").rect();
    let second = harness.get_by_label("Second").rect();
    assert!(
        (second.top() - plain.bottom() - 16.0).abs() < 0.5,
        "each row keeps its own height"
    );
}
