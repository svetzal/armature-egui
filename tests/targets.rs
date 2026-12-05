//! Target sizes on a fine pointer, a coarse pointer and a narrow viewport,
//! as Armature's `(pointer: coarse), (max-width: 40rem)` query sets them.

mod support;

use armature_egui::atoms::{self, ButtonVariant, Input, MenuItem, Select, Tab};
use armature_egui::molecules::{self, CheckboxField, ThemeSwitchLabels};
use egui::{Role, ThemePreference};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

const OPTIONS: [&str; 2] = ["Ten", "Twenty"];

/// One of each control whose target grows, in a window `width` wide.
fn controls(width: f32) -> Harness<'static> {
    harness().with_size(egui::vec2(width, 600.0)).build_ui(|ui| {
        atoms::button(ui, "Save", ButtonVariant::Primary);
        let mut text = String::new();
        let name = atoms::label(ui, "Name").id;
        ui.add(Input::new("name", &mut text).labelled_by(name));
        let size = atoms::label(ui, "Size").id;
        let _ = Select::new("size", &OPTIONS, 0).labelled_by(size).show(ui);
        atoms::link(ui, "Details");
        let mut checked = false;
        ui.add(CheckboxField::new("Remember me", &mut checked));
        let _ = molecules::theme_switch(ui, ThemePreference::System, &ThemeSwitchLabels::default());
        ui.add(MenuItem::new("Archive"));
        ui.add(Tab::new("Summary"));
    })
}

/// Touch the screen once, which makes the pointer coarse from then on.
fn touch(harness: &mut Harness<'_>) {
    let touch = |phase| egui::Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(1),
        phase,
        pos: egui::pos2(790.0, 590.0),
        force: None,
    };
    harness.event(touch(egui::TouchPhase::Start));
    harness.event(touch(egui::TouchPhase::End));
    harness.run();
}

fn height(harness: &Harness<'_>, role: Role, label: &str) -> f32 {
    harness.get_by_role_and_label(role, label).rect().height()
}

fn heights(harness: &Harness<'_>) -> [f32; 7] {
    [
        height(harness, Role::Button, "Save"),
        harness.get_by_role(Role::TextInput).rect().height(),
        harness.get_by_role(Role::ComboBox).rect().height(),
        height(harness, Role::Link, "Details"),
        height(harness, Role::CheckBox, "Remember me"),
        height(harness, Role::RadioButton, "Dark"),
        height(harness, Role::MenuItem, "Archive"),
    ]
}

#[test]
fn a_fine_pointer_in_a_wide_window_keeps_the_fine_targets() {
    let harness = controls(800.0);
    let [button, input, select, link, check, choice, item] = heights(&harness);
    assert!((button - 33.5).abs() < 0.5, "its words and padding: {button}");
    assert!((input - 36.0).abs() < 0.5, "a control: {input}");
    assert!((select - 36.0).abs() < 0.5, "a control: {select}");
    assert!((item - 33.5).abs() < 0.5, "a menu item's words and padding: {item}");
    for (what, size) in [
        ("link", link),
        ("checkbox", check),
        ("theme choice", choice),
    ] {
        assert!((size - 24.0).abs() < 0.5, "{what} is the 24-point target: {size}");
    }
}

#[test]
fn a_coarse_pointer_grows_every_target_to_44_points() {
    let mut harness = controls(800.0);
    touch(&mut harness);
    for size in heights(&harness) {
        assert!((size - 44.0).abs() < 0.5, "{:?}", heights(&harness));
    }
    assert!((height(&harness, Role::Tab, "Summary") - 44.0).abs() < 0.5);
}

#[test]
fn a_viewport_of_640_points_or_less_grows_every_target_to_44_points() {
    let harness = controls(640.0);
    for size in heights(&harness) {
        assert!((size - 44.0).abs() < 0.5, "{:?}", heights(&harness));
    }
    let wider = controls(641.0);
    assert!((height(&wider, Role::Button, "Save") - 33.5).abs() < 0.5);
}

/// A selectable one-row table of trees in a wide window.
fn table() -> Harness<'static> {
    use armature_egui::organisms::{Column, DataTable, Density, cell_text};
    harness().build_ui(|ui| {
        let columns = [
            Column::new("Name").row_label(),
            Column::new("Age").numeric(),
        ];
        let _ = DataTable::new("trees", "Trees", &columns)
            .density(Density::Compact)
            .selectable()
            .show(ui, &[1], None, |ui, _, column| {
                cell_text(ui, if column == 0 { "Alder" } else { "12" })
            });
    })
}

#[test]
fn a_selectable_row_holds_its_row_target_on_either_pointer() {
    let mut harness = table();
    let tallest = |harness: &Harness<'_>| {
        harness
            .query_all_by_role(Role::GridCell)
            .filter_map(|cell| cell.accesskit_node().bounding_box())
            .map(|rect| rect.height())
            .fold(0.0, f64::max)
    };
    let fine = tallest(&harness);
    touch(&mut harness);
    let coarse = tallest(&harness);
    assert!((fine - 37.0).abs() < 0.5, "the 24-point target, padding and rule: {fine}");
    assert!((coarse - 57.0).abs() < 0.5, "the 44-point target, padding and rule: {coarse}");
}
