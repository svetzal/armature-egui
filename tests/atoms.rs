//! Atoms that take input, observed through the accessibility tree.

mod support;

use armature_egui::atoms::{self, ButtonVariant, Input, Select, label};
use armature_egui::icons::Icon;
use egui::accesskit::Invalid;
use egui::{Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

fn between(ui: &mut egui::Ui, widget: impl FnOnce(&mut egui::Ui)) {
    atoms::button(ui, "Before", ButtonVariant::Secondary);
    widget(ui);
    atoms::button(ui, "After", ButtonVariant::Secondary);
}

#[test]
fn input_is_named_by_its_visible_label_and_edits_its_value() {
    let mut harness = harness().build_ui_state(
        |ui, name: &mut String| {
            let shown = label(ui, "Name");
            ui.add(Input::new("name", name).labelled_by(shown.id).placeholder("Alder"));
        },
        String::new(),
    );
    let input = harness.get_by_role_and_label(Role::TextInput, "Name");
    assert!(input.rect().height() >= 36.0, "an input is one control tall");
    input.focus();
    harness.run();
    harness.get_by_role_and_label(Role::TextInput, "Name").type_text("Birch");
    harness.run();
    assert_eq!(harness.state(), "Birch");
}

#[test]
fn input_can_be_named_for_assistive_technology_alone_and_marked_invalid() {
    let harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(Input::new("code", value).accessible_name("Postal code").invalid(true));
        },
        String::new(),
    );
    let input = harness.get_by_role_and_label(Role::TextInput, "Postal code");
    assert_eq!(input.accesskit_node().data().invalid(), Some(Invalid::True));
}

#[test]
fn password_input_hides_its_characters() {
    let harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(Input::new("secret", value).accessible_name("Password").password());
        },
        String::from("hunter2"),
    );
    assert!(harness.query_by_label_contains("hunter2").is_none());
}

#[test]
fn disabled_input_is_reported_disabled_and_is_not_a_tab_stop() {
    let mut harness = harness().build_ui_state(
        |ui, value: &mut String| {
            between(ui, |ui| {
                ui.add_enabled_ui(false, |ui| {
                    ui.add(Input::new("locked", value).accessible_name("Locked"));
                });
            });
        },
        String::from("Fixed"),
    );
    let input = harness.get_by_label("Locked");
    assert!(input.accesskit_node().is_disabled());
    assert!(input.rect().height() >= 36.0);
    harness.get_by_label("Before").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("After").is_focused(), "Tab passes over a disabled input");
}

#[test]
fn multiline_input_takes_enter_as_a_new_line() {
    let mut harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(Input::multiline("notes", value, 3).accessible_name("Notes"));
        },
        String::from("First"),
    );
    let notes = harness.get_by_role_and_label(Role::MultilineTextInput, "Notes");
    assert!(notes.rect().height() > 36.0, "three rows are taller than one control");
    notes.focus();
    harness.run();
    harness.key_press(Key::End);
    harness.key_press(Key::Enter);
    harness.get_by_label("Notes").type_text("Second");
    harness.run();
    assert_eq!(harness.state(), "First\nSecond");
}

const GROUPS: [&str; 3] = ["Deciduous", "Evergreen", "Mixed"];

fn group_select(ui: &mut egui::Ui, chosen: &mut usize) {
    between(ui, |ui| {
        let shown = label(ui, "Group");
        if let Some(index) =
            Select::new("group", &GROUPS, *chosen).labelled_by(shown.id).show(ui).inner
        {
            *chosen = index;
        }
    });
}

#[test]
fn select_is_a_combobox_named_by_its_label_showing_the_chosen_option() {
    let harness = harness().build_ui_state(group_select, 1);
    let select = harness.get_by_role_and_label(Role::ComboBox, "Group");
    assert_eq!(select.accesskit_node().data().value(), Some("Evergreen"));
    assert_eq!(select.accesskit_node().data().is_expanded(), Some(false));
    assert!(select.rect().height() >= 36.0, "a select is one control tall");
}

#[test]
fn select_opens_with_down_moves_and_chooses_with_enter() {
    let mut harness = harness().build_ui_state(group_select, 0);
    harness.get_by_label("Before").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_role_and_label(Role::ComboBox, "Group").is_focused());
    harness.key_press(Key::ArrowDown);
    harness.run();
    let select = harness.get_by_role_and_label(Role::ComboBox, "Group");
    assert_eq!(select.accesskit_node().data().is_expanded(), Some(true));
    assert_eq!(harness.query_all_by_role(Role::ListBoxOption).count(), 3);
    harness.key_press(Key::ArrowDown);
    harness.key_press(Key::ArrowDown);
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*harness.state(), 2);
    let select = harness.get_by_role_and_label(Role::ComboBox, "Group");
    assert!(select.is_focused(), "the focus stays on the select");
    assert_eq!(select.accesskit_node().data().is_expanded(), Some(false));
}

#[test]
fn select_escape_closes_without_choosing_and_keeps_the_focus() {
    let mut harness = harness().build_ui_state(group_select, 0);
    harness.get_by_role_and_label(Role::ComboBox, "Group").focus();
    harness.run();
    harness.key_press(Key::End);
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(*harness.state(), 0);
    assert!(harness.get_by_role_and_label(Role::ComboBox, "Group").is_focused());
}

#[test]
fn select_option_click_chooses_it() {
    let mut harness = harness().build_ui_state(group_select, 0);
    harness.get_by_role_and_label(Role::ComboBox, "Group").click();
    harness.run();
    harness.get_by_role_and_label(Role::ListBoxOption, "Mixed").click();
    harness.run();
    assert_eq!(*harness.state(), 2);
}

#[test]
fn select_can_be_named_for_assistive_technology_alone() {
    let harness = harness().build_ui(|ui| {
        let _ = Select::new("sort", &["Name", "Height"], 0).accessible_name("Sort by").show(ui);
    });
    harness.get_by_role_and_label(Role::ComboBox, "Sort by");
}

#[test]
fn select_without_options_shows_no_value() {
    let harness = harness().build_ui(|ui| {
        let _ = Select::new("none", &[], 0).accessible_name("Nothing").show(ui);
    });
    let select = harness.get_by_role_and_label(Role::ComboBox, "Nothing");
    assert_eq!(select.accesskit_node().data().value(), Some(""));
}

#[test]
fn icon_is_a_sixteen_point_glyph_hidden_from_assistive_technology() {
    let plain = harness().build_ui(|_| ());
    let with_icon = harness().build_ui_state(
        |ui, drawn: &mut egui::Rect| *drawn = atoms::icon(ui, Icon::Plus),
        egui::Rect::NOTHING,
    );
    assert_eq!(with_icon.state().size(), egui::vec2(16.0, 16.0));
    assert_eq!(
        with_icon.root().query_all(egui_kittest::kittest::By::new()).count(),
        plain.root().query_all(egui_kittest::kittest::By::new()).count(),
        "an icon adds nothing to the accessibility tree"
    );
}
