//! A date and time input, a browser's `datetime-local`, as Armature's
//! contract, "Number, date and time fields", sets it: the date's parts in
//! the en-CA order, then the time's, on a 24-hour clock.

mod support;

use armature_egui::atoms::{Input, InputType};
use armature_egui::foundations::Theme;
use egui::accesskit::Invalid;
use egui::epaint::Shape;
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// A date and time input with these bounds and step, and a button after it;
/// the state is its value.
fn input(
    value: &str,
    bounds: Option<(&'static str, &'static str)>,
    step: Option<f64>,
) -> Harness<'static, String> {
    harness().build_ui_state(
        move |ui, value: &mut String| {
            let mut input = Input::new("when", value)
                .accessible_name("When")
                .input_type(InputType::DateTime);
            if let Some((min, max)) = bounds {
                input = input.min(min).max(max);
            }
            if let Some(step) = step {
                input = input.step(step);
            }
            ui.add(input);
            let _ = ui.button("After");
        },
        value.to_owned(),
    )
}

fn focus(harness: &mut Harness<'_, String>, part: &str) {
    harness.get_by_role_and_label(Role::SpinButton, part).focus();
    harness.run();
}

fn press(harness: &mut Harness<'_, String>, keys: &[Key]) {
    for key in keys {
        harness.key_press(*key);
        harness.run();
    }
}

fn type_digits(harness: &mut Harness<'_, String>, digits: &str) {
    for digit in digits.chars() {
        harness.event(egui::Event::Text(digit.to_string()));
        harness.run();
    }
}

fn focused_part(harness: &Harness<'_, String>) -> Option<String> {
    harness
        .query_all_by_role(Role::SpinButton)
        .find(egui_kittest::Node::is_focused)
        .and_then(|part| part.accesskit_node().label())
}

fn part_names(harness: &Harness<'_, String>) -> Vec<String> {
    harness
        .query_all_by_role(Role::SpinButton)
        .filter_map(|part| part.accesskit_node().label())
        .collect()
}

/// The words the input drew, parts and separators, in order.
fn drawn(harness: &Harness<'_, String>) -> Vec<(String, egui::Color32)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) => Some((text.galley.text().to_owned(), text.fallback_color)),
            _ => None,
        })
        .filter(|(words, _)| words != "After")
        .collect()
}

#[test]
fn a_date_and_time_input_reports_its_role_and_value() {
    let harness = input("2028-03-15T10:30", None, None);
    let node = harness.get_by_role_and_label(Role::DateTimeInput, "When");
    assert_eq!(node.accesskit_node().value().as_deref(), Some("2028-03-15T10:30"));
}

#[test]
fn tab_moves_through_the_dates_parts_then_the_times_and_then_leaves() {
    let mut harness = input("2028-03-15T10:30", None, None);
    assert_eq!(part_names(&harness), ["Year", "Month", "Day", "Hours", "Minutes"]);
    focus(&mut harness, "Year");
    for part in ["Month", "Day", "Hours", "Minutes"] {
        press(&mut harness, &[Key::Tab]);
        assert_eq!(focused_part(&harness).as_deref(), Some(part));
    }
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("After").is_focused());
    for part in ["Minutes", "Hours", "Day", "Month", "Year"] {
        harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        harness.run();
        assert_eq!(focused_part(&harness).as_deref(), Some(part));
    }
}

#[test]
fn the_date_and_the_time_are_drawn_with_a_comma_between_them() {
    let harness = input("2028-03-15T10:30", None, None);
    let words: Vec<_> = drawn(&harness).into_iter().map(|(words, _)| words).collect();
    assert_eq!(words, ["2028", "-", "03", "-", "15", ", ", "10", ":", "30"]);
}

#[test]
fn typing_fills_the_date_and_then_the_time() {
    let mut harness = input("", None, None);
    focus(&mut harness, "Year");
    type_digits(&mut harness, "2028");
    press(&mut harness, &[Key::Tab]);
    type_digits(&mut harness, "0315");
    assert_eq!(focused_part(&harness).as_deref(), Some("Hours"), "the day moves on to the hour");
    assert_eq!(harness.state(), "", "no time yet");
    type_digits(&mut harness, "1030");
    assert_eq!(harness.state(), "2028-03-15T10:30");
}

#[test]
fn up_on_the_hour_wraps_without_carrying_into_the_day() {
    let mut harness = input("2028-03-15T23:30", None, None);
    focus(&mut harness, "Hours");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "2028-03-15T00:30");
    focus(&mut harness, "Day");
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(harness.state(), "2028-03-14T00:30");
}

#[test]
fn the_year_wraps_within_the_years_of_its_bounds() {
    let bounds = Some(("2027-01-01T09:00", "2029-12-31T17:00"));
    let mut harness = input("2029-03-15T10:30", bounds, None);
    focus(&mut harness, "Year");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "2027-03-15T10:30");
}

#[test]
fn a_value_outside_its_bounds_is_invalid() {
    let bounds = Some(("2027-01-01T09:00", "2029-12-31T17:00"));
    let mut harness = input("2029-12-31T17:00", bounds, None);
    let invalid = |harness: &Harness<'_, String>| {
        harness
            .get_by_role_and_label(Role::DateTimeInput, "When")
            .accesskit_node()
            .data()
            .invalid()
    };
    assert_eq!(invalid(&harness), None, "max itself is inside");
    focus(&mut harness, "Minutes");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "2029-12-31T17:01");
    assert_eq!(invalid(&harness), Some(Invalid::True));
}

#[test]
fn seconds_show_when_they_are_not_zero_or_the_step_is_not_whole_minutes() {
    assert_eq!(
        input("2028-03-15T10:30:00", None, None)
            .query_all_by_role(Role::SpinButton)
            .count(),
        5
    );
    assert_eq!(
        input("2028-03-15T10:30:05", None, None)
            .query_all_by_role(Role::SpinButton)
            .count(),
        6
    );
    assert_eq!(
        input("2028-03-15T10:30", None, Some(1.0))
            .query_all_by_role(Role::SpinButton)
            .count(),
        6
    );
}

#[test]
fn the_value_drops_zero_seconds() {
    let mut harness = input("2028-03-15T10:30:05", None, Some(1.0));
    focus(&mut harness, "Seconds");
    press(&mut harness, &[Key::Backspace]);
    type_digits(&mut harness, "00");
    assert_eq!(harness.state(), "2028-03-15T10:30");
}

#[test]
fn an_empty_date_and_time_is_muted_until_a_part_has_a_value() {
    let mut harness = input("", None, None);
    let p = Theme::default().palette(harness.ctx.theme());
    let words = drawn(&harness);
    assert_eq!(words.len(), 9, "five parts and four separators: {words:?}");
    assert!(words.iter().all(|(_, colour)| *colour == p.muted));
    focus(&mut harness, "Hours");
    press(&mut harness, &[Key::ArrowUp]);
    assert!(drawn(&harness).iter().all(|(_, colour)| *colour == p.ink));
}
