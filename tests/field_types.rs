//! A field's types: text-like inputs, a text area and a select, each named
//! by its label and described by its hint and error.

#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::atoms::{self, ButtonVariant, InputType};
use armature_egui::molecules::{Field, SelectField};
use egui::accesskit::Invalid;
use egui::{Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

#[test]
fn a_field_of_a_type_reports_that_type_and_keeps_its_label_and_hint() {
    let harness = harness().build_ui_state(
        |ui, quantity: &mut String| {
            ui.add(
                Field::new("quantity", "Quantity", quantity)
                    .hint("Whole trees only.")
                    .input_type(InputType::Number),
            );
        },
        String::from("3"),
    );
    let quantity = harness.get_by_role_and_label(Role::NumberInput, "Quantity");
    assert_eq!(quantity.accesskit_node().description().as_deref(), Some("Whole trees only."));
    assert_eq!(quantity.accesskit_node().numeric_value(), Some(3.0));
}

#[test]
fn a_fields_hint_is_one_line_of_armatures_line_height() {
    let harness = harness().build_ui_state(
        |ui, name: &mut String| {
            ui.add(Field::new("name", "Name", name).hint("Use a short name."));
        },
        String::new(),
    );
    let hint = harness.get_by_label("Use a short name.").rect();
    assert!((hint.height() - 18.0).abs() < 0.5, "12 points at 1.5: {}", hint.height());
}

#[test]
fn a_textarea_field_is_a_multiline_input_named_by_its_label() {
    let mut harness = harness().build_ui_state(
        |ui, notes: &mut String| {
            ui.add(Field::new("notes", "Notes", notes).textarea(3).error(Some("Add a note.")));
        },
        String::from("First"),
    );
    let notes = harness.get_by_role_and_label(Role::MultilineTextInput, "Notes");
    assert!(notes.rect().height() > 36.0, "three rows are taller than one control");
    assert_eq!(notes.accesskit_node().data().invalid(), Some(Invalid::True));
    assert_eq!(notes.accesskit_node().description().as_deref(), Some("Add a note."));
    notes.focus();
    harness.run();
    harness.key_press(Key::End);
    harness.key_press(Key::Enter);
    harness.get_by_label("Notes").type_text("Second");
    harness.run();
    assert_eq!(harness.state(), "First\nSecond");
}

const SIZES: [&str; 4] = ["Choose a size", "Small", "Medium", "Large"];

fn size_field(ui: &mut egui::Ui, size: &mut usize) {
    atoms::button(ui, "Before", ButtonVariant::Secondary);
    let error = (*size == 0).then_some("Choose a size.");
    let field = SelectField::new("size", "Size", &SIZES, *size)
        .hint("Measured at the trunk.")
        .error(error);
    if let Some(choice) = field.show(ui).inner {
        *size = choice;
    }
}

#[test]
fn a_select_field_is_a_combobox_named_by_its_label_and_described_by_its_hint_and_error() {
    let harness = harness().build_ui_state(size_field, 0);
    let size = harness.get_by_role_and_label(Role::ComboBox, "Size");
    let node = size.accesskit_node();
    assert_eq!(node.data().value(), Some("Choose a size"));
    assert_eq!(node.description().as_deref(), Some("Measured at the trunk. Choose a size."));
    assert_eq!(node.data().invalid(), Some(Invalid::True));
    harness.get_by_label("Choose a size.");
}

#[test]
fn choosing_in_a_select_field_returns_the_choice_and_clears_the_error() {
    let mut harness = harness().build_ui_state(size_field, 0);
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowDown, Key::Enter] {
        harness.key_press(key);
    }
    harness.run();
    assert_eq!(*harness.state(), 2);
    let size = harness.get_by_role_and_label(Role::ComboBox, "Size");
    assert_eq!(size.accesskit_node().data().value(), Some("Medium"));
    assert_eq!(size.accesskit_node().data().invalid(), None);
    assert!(harness.query_by_label("Choose a size.").is_none());
}

/// The colours of the rectangle strokes drawn in one frame of `add`.
fn stroke_colours(add: impl FnOnce(&mut egui::Ui)) -> Vec<egui::Color32> {
    let ctx = egui::Context::default();
    armature_egui::foundations::install(&ctx, armature_egui::foundations::Theme::default());
    let mut add = Some(add);
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        if let Some(add) = add.take() {
            add(ui);
        }
    });
    output.textures_delta.clear();
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.stroke.width > 0.0 => Some(rect.stroke.color),
            _ => None,
        })
        .collect()
}

#[test]
fn an_invalid_select_draws_the_error_border_and_a_valid_one_does_not() {
    let error = |ui: &egui::Ui| armature_egui::foundations::palette(ui).error_emphasis;
    let mut wanted = None;
    let invalid = stroke_colours(|ui| {
        wanted = Some(error(ui));
        let _ = atoms::Select::new("size", &SIZES, 0)
            .accessible_name("Size")
            .invalid(true)
            .show(ui);
    });
    let wanted = wanted.expect("the palette");
    assert!(invalid.contains(&wanted), "the error border");
    let valid = stroke_colours(|ui| {
        let _ = atoms::Select::new("size", &SIZES, 0).accessible_name("Size").show(ui);
    });
    assert!(!valid.contains(&wanted), "no error border");
}
