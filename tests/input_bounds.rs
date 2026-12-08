//! An input's `min`, `max` and `step`.

mod support;

use armature_egui::atoms::{Input, InputType};
use armature_egui::molecules::Field;
use egui::accesskit::Invalid;
use egui::{Key, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// A number input with these bounds; the state is its value.
fn number(
    value: &str,
    min: Option<&'static str>,
    max: Option<&'static str>,
    step: Option<f64>,
) -> Harness<'static, String> {
    let mut harness = harness().build_ui_state(
        move |ui, value: &mut String| {
            let mut input = Input::new("count", value)
                .accessible_name("Count")
                .input_type(InputType::Number);
            if let Some(min) = min {
                input = input.min(min);
            }
            if let Some(max) = max {
                input = input.max(max);
            }
            if let Some(step) = step {
                input = input.step(step);
            }
            ui.add(input);
        },
        value.to_owned(),
    );
    harness.get_by_role_and_label(Role::NumberInput, "Count").focus();
    harness.run();
    harness
}

fn press(harness: &mut Harness<'_, String>, keys: &[Key]) {
    for key in keys {
        harness.key_press(*key);
        harness.run();
    }
}

#[test]
fn up_and_down_move_by_the_step_counted_from_the_minimum() {
    let mut harness = number("1", Some("0"), None, Some(0.5));
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "1.5");
    let mut harness = number("2", Some("1"), None, Some(3.0));
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "4", "the next of 1, 4, 7");
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(harness.state(), "1", "and never under the minimum");
}

#[test]
fn a_decimal_step_leaves_no_float_noise() {
    let mut harness = number("0.1", None, None, Some(0.1));
    press(&mut harness, &[Key::ArrowUp, Key::ArrowUp]);
    assert_eq!(harness.state(), "0.3");
}

#[test]
fn up_stops_at_the_maximum_and_down_at_the_minimum() {
    let mut harness = number("9.5", Some("0"), Some("10"), None);
    press(&mut harness, &[Key::ArrowUp, Key::ArrowUp]);
    assert_eq!(harness.state(), "10");
    let mut harness = number("0", Some("0"), Some("10"), None);
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(harness.state(), "0");
}

/// The contract's example: `min` 1, `max` 10, `step` 3, so 1, 4, 7 and 10.
fn one_to_ten_by_three(value: &str) -> Harness<'static, String> {
    number(value, Some("1"), Some("10"), Some(3.0))
}

#[test]
fn above_its_maximum_a_number_steps_down_into_range_and_not_up() {
    let mut harness = one_to_ten_by_three("12");
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(harness.state(), "10");
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(harness.state(), "7");
    let mut harness = one_to_ten_by_three("12");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "12", "a step away does nothing");
}

#[test]
fn below_its_minimum_a_number_steps_up_into_range_and_not_down() {
    let mut harness = one_to_ten_by_three("-2");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "1");
    let mut harness = one_to_ten_by_three("-2");
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(harness.state(), "-2", "a step away does nothing");
}

#[test]
fn a_maximum_off_the_steps_holds_a_number_at_the_last_step_under_it() {
    let mut harness = number("12", Some("0"), Some("10"), Some(4.0));
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(harness.state(), "8");
    let mut harness = number("9.5", None, Some("9.8"), None);
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "9.5", "Up never moves a number down");
}

#[test]
fn a_step_not_above_zero_is_one() {
    let mut harness = number("2", None, None, Some(0.0));
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "3");
}

#[test]
fn a_number_input_reports_its_bounds_and_step() {
    let harness = number("4", Some("1"), Some("9"), Some(2.0));
    let count = harness.get_by_role_and_label(Role::NumberInput, "Count");
    let node = count.accesskit_node();
    assert_eq!(node.min_numeric_value(), Some(1.0));
    assert_eq!(node.max_numeric_value(), Some(9.0));
    assert_eq!(node.numeric_value_step(), Some(2.0));
    assert_eq!(node.data().invalid(), None, "4 is in range");
}

#[test]
fn a_value_out_of_range_is_reported_invalid() {
    let harness = number("12", Some("1"), Some("10"), None);
    let count = harness.get_by_role_and_label(Role::NumberInput, "Count");
    assert_eq!(count.accesskit_node().data().invalid(), Some(Invalid::True));
}

#[test]
fn a_date_or_time_out_of_range_is_reported_invalid() {
    let harness = harness().build_ui_state(
        |ui, (date, time): &mut (String, String)| {
            ui.add(
                Input::new("date", date)
                    .accessible_name("Date")
                    .input_type(InputType::Date)
                    .min("2026-01-01")
                    .max("2026-12-31"),
            );
            ui.add(
                Input::new("time", time)
                    .accessible_name("Time")
                    .input_type(InputType::Time)
                    .min("09:00"),
            );
        },
        ("2027-01-04".to_owned(), "10:30".to_owned()),
    );
    let date = harness.get_by_role_and_label(Role::DateInput, "Date");
    assert_eq!(date.accesskit_node().data().invalid(), Some(Invalid::True));
    let time = harness.get_by_role_and_label(Role::TimeInput, "Time");
    assert_eq!(time.accesskit_node().data().invalid(), None);
}

#[test]
fn out_of_range_compares_only_well_formed_values_and_bounds() {
    assert!(InputType::Number.out_of_range(" 0.5 ", Some("1"), None));
    assert!(!InputType::Number.out_of_range("", Some("1"), None), "empty");
    assert!(!InputType::Number.out_of_range("abc", Some("1"), None), "not a number");
    assert!(!InputType::Number.out_of_range("5", Some("one"), None), "not a bound");
    assert!(InputType::Time.out_of_range("18:00:01", None, Some("18:00:00")));
    // A time with no seconds, and a bound with none, count as :00.
    assert!(!InputType::Time.out_of_range("10:30:00", None, Some("10:30")));
    assert!(InputType::Time.out_of_range("10:30:01", None, Some("10:30")));
    assert!(InputType::DateTime.out_of_range(
        "2028-03-15T10:30:01",
        None,
        Some("2028-03-15T10:30")
    ));
    assert!(!InputType::Date.out_of_range("2026-1-5", Some("2026-02-01"), None));
    assert!(!InputType::Date.out_of_range("2026-01-05", Some("Feb 1"), None));
    assert!(!InputType::Text.out_of_range("b", Some("c"), None), "text has no range");
}

/// One frame of `add` in a viewport `width` wide.
fn frame(width: f32, add: impl FnOnce(&mut egui::Ui)) -> egui::FullOutput {
    let ctx = egui::Context::default();
    armature_egui::foundations::install(&ctx, armature_egui::foundations::Theme::default());
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 600.0))),
        ..Default::default()
    };
    let mut add = Some(add);
    let mut output = ctx.run_ui(input, |ui| {
        if let Some(add) = add.take() {
            add(ui);
        }
    });
    output.textures_delta.clear();
    output
}

#[test]
fn an_out_of_range_value_draws_no_error_border() {
    let mut error = None;
    let output = frame(800.0, |ui| {
        error = Some(armature_egui::foundations::palette(ui).error_emphasis);
        let mut value = String::from("12");
        ui.add(
            Input::new("count", &mut value)
                .accessible_name("Count")
                .input_type(InputType::Number)
                .max("10"),
        );
    });
    let error = error.expect("the palette");
    let error_border = output.shapes.iter().any(
        |clipped| matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.stroke.color == error),
    );
    assert!(!error_border, "Armature styles aria-invalid only, not a range");
}

#[test]
fn a_field_passes_its_bounds_and_step_to_its_input() {
    let mut harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(
                Field::new("count", "Count", value)
                    .input_type(InputType::Number)
                    .min("0")
                    .max("6")
                    .step(5.0),
            );
        },
        String::from("5"),
    );
    let count = harness.get_by_role_and_label(Role::NumberInput, "Count");
    assert_eq!(count.accesskit_node().min_numeric_value(), Some(0.0));
    count.focus();
    harness.run();
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert_eq!(harness.state(), "5", "10 is past the maximum, and 5 is the last step under it");
}
