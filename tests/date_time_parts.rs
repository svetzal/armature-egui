//! A date or time input edited part by part, as Armature's contract,
//! "Number, date and time fields", sets it. The examples are those of
//! Armature's browser tests, in the en-CA part order.

mod support;

use armature_egui::atoms::{Input, InputType};
use armature_egui::foundations::Theme;
use egui::accesskit::Invalid;
use egui::epaint::Shape;
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// A date or time input of `kind` with these bounds, and a button after it;
/// the state is its value.
fn input(
    kind: InputType,
    value: &str,
    min: Option<&'static str>,
    max: Option<&'static str>,
) -> Harness<'static, String> {
    harness().build_ui_state(
        move |ui, value: &mut String| {
            let mut input = Input::new("when", value).accessible_name("When").input_type(kind);
            if let Some(min) = min {
                input = input.min(min);
            }
            if let Some(max) = max {
                input = input.max(max);
            }
            ui.add(input);
            let _ = ui.button("After");
        },
        value.to_owned(),
    )
}

fn date(value: &str) -> Harness<'static, String> {
    input(InputType::Date, value, Some("2027-01-01"), Some("2029-12-31"))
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

fn shift_tab(harness: &mut Harness<'_, String>) {
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
}

fn focused_part(harness: &Harness<'_, String>) -> Option<String> {
    harness
        .query_all_by_role(Role::SpinButton)
        .find(egui_kittest::Node::is_focused)
        .and_then(|part| part.accesskit_node().label())
}

fn invalid(harness: &Harness<'_, String>, role: Role) -> Option<Invalid> {
    harness.get_by_role_and_label(role, "When").accesskit_node().data().invalid()
}

#[test]
fn up_and_down_change_the_focused_part_and_tab_moves_between_parts() {
    let mut harness = date("2028-03-15");
    focus(&mut harness, "Year");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "2029-03-15");
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(harness.state(), "2028-03-15");
    assert_eq!(focused_part(&harness).as_deref(), Some("Year"), "the arrows keep the focus");
    press(&mut harness, &[Key::Tab, Key::ArrowUp]);
    assert_eq!(harness.state(), "2028-04-15", "the month");
    press(&mut harness, &[Key::Tab, Key::ArrowUp]);
    assert_eq!(harness.state(), "2028-04-16", "the day");
    shift_tab(&mut harness);
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(harness.state(), "2028-03-16", "the month again");
}

#[test]
fn the_year_wraps_within_the_years_of_min_and_max() {
    let mut harness = date("2028-03-15");
    focus(&mut harness, "Year");
    let mut years = vec![];
    for key in [Key::ArrowUp, Key::ArrowUp, Key::ArrowDown] {
        press(&mut harness, &[key]);
        years.push(harness.state()[..4].to_owned());
    }
    assert_eq!(years, ["2029", "2027", "2029"]);
}

#[test]
fn from_a_year_outside_them_up_goes_to_the_year_of_min_and_down_to_max() {
    for (from, key, to) in [
        ("2026-12-31", Key::ArrowUp, "2027-12-31"),
        ("2026-12-31", Key::ArrowDown, "2029-12-31"),
        ("2031-12-31", Key::ArrowUp, "2027-12-31"),
        ("2031-12-31", Key::ArrowDown, "2029-12-31"),
    ] {
        let mut harness = date(from);
        focus(&mut harness, "Year");
        press(&mut harness, &[key]);
        assert_eq!(harness.state(), to, "{from} {key:?}");
    }
}

#[test]
fn the_other_parts_are_not_held_within_the_bounds() {
    let mut harness = date("2026-12-31");
    focus(&mut harness, "Month");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "2026-01-31");
    assert_eq!(invalid(&harness, Role::DateInput), Some(Invalid::True), "still under min");
}

#[test]
fn a_time_steps_its_hours_and_minutes() {
    let mut harness = input(InputType::Time, "10:30", None, None);
    focus(&mut harness, "Hours");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "11:30");
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(harness.state(), "10:30");
    press(&mut harness, &[Key::Tab, Key::ArrowUp]);
    assert_eq!(harness.state(), "10:31");
}

#[test]
fn a_stepped_time_can_leave_its_bounds_and_is_then_invalid() {
    let mut early = input(InputType::Time, "08:30", Some("09:00"), Some("17:00"));
    focus(&mut early, "Hours");
    press(&mut early, &[Key::ArrowDown]);
    assert_eq!(early.state(), "07:30");
    assert_eq!(invalid(&early, Role::TimeInput), Some(Invalid::True));

    let mut late = input(InputType::Time, "16:30", Some("09:00"), Some("17:00"));
    focus(&mut late, "Hours");
    press(&mut late, &[Key::ArrowUp]);
    assert_eq!(late.state(), "17:30");
    press(&mut late, &[Key::ArrowUp]);
    assert_eq!(late.state(), "18:30");
    assert_eq!(invalid(&late, Role::TimeInput), Some(Invalid::True));
}

#[test]
fn tab_leaves_after_the_last_part_and_shift_tab_before_the_first() {
    let mut harness = date("2028-03-15");
    focus(&mut harness, "Year");
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_part(&harness).as_deref(), Some("Month"));
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_part(&harness).as_deref(), Some("Day"));
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_part(&harness), None);
    assert!(harness.get_by_label("After").is_focused());
    for _ in 0..3 {
        shift_tab(&mut harness);
    }
    assert_eq!(focused_part(&harness).as_deref(), Some("Year"));
}

#[test]
fn typing_fills_each_part_and_moves_to_the_next() {
    let mut harness = input(InputType::Date, "", None, None);
    focus(&mut harness, "Year");
    type_digits(&mut harness, "20280315");
    assert_eq!(harness.state(), "2028-03-15");
    assert_eq!(focused_part(&harness).as_deref(), Some("Day"));
}

fn type_digits(harness: &mut Harness<'_, String>, digits: &str) {
    for digit in digits.chars() {
        harness.event(egui::Event::Text(digit.to_string()));
        harness.run();
    }
}

fn month(harness: &Harness<'_, String>) -> Option<String> {
    harness
        .get_by_role_and_label(Role::SpinButton, "Month")
        .accesskit_node()
        .value()
}

#[test]
fn typing_starts_again_after_an_arrow_a_backspace_or_leaving_the_part() {
    let mut harness = date("");
    focus(&mut harness, "Month");
    type_digits(&mut harness, "1");
    press(&mut harness, &[Key::ArrowUp]);
    type_digits(&mut harness, "1");
    assert_eq!(month(&harness).as_deref(), Some("01"), "not 11");

    press(&mut harness, &[Key::Backspace]);
    type_digits(&mut harness, "1");
    assert_eq!(month(&harness).as_deref(), Some("01"), "not 11");

    press(&mut harness, &[Key::Tab]);
    shift_tab(&mut harness);
    type_digits(&mut harness, "2");
    assert_eq!(month(&harness).as_deref(), Some("02"), "not 12");
}

#[test]
fn backspace_empties_the_part_and_the_value() {
    let mut harness = input(InputType::Time, "10:30", None, None);
    focus(&mut harness, "Minutes");
    press(&mut harness, &[Key::Backspace]);
    assert_eq!(harness.state(), "");
    let minutes = harness.get_by_role_and_label(Role::SpinButton, "Minutes");
    assert_eq!(minutes.accesskit_node().value().as_deref(), Some("--"));
}

#[test]
fn an_empty_part_steps_from_its_least_or_greatest_value() {
    let mut harness = input(InputType::Time, "", None, None);
    focus(&mut harness, "Hours");
    press(&mut harness, &[Key::ArrowDown, Key::Tab, Key::ArrowUp]);
    assert_eq!(harness.state(), "23:00");
}

#[test]
fn a_click_on_a_part_gives_it_the_focus() {
    let mut harness = date("2028-03-15");
    harness.get_by_role_and_label(Role::SpinButton, "Day").click();
    harness.run();
    assert_eq!(focused_part(&harness).as_deref(), Some("Day"));
}

#[test]
fn each_part_is_a_spin_button_inside_the_date_input() {
    let harness = date("2028-03-15");
    let input = harness.get_by_role_and_label(Role::DateInput, "When");
    assert_eq!(input.accesskit_node().value().as_deref(), Some("2028-03-15"));
    let parts: Vec<_> = input
        .query_all_by_role(Role::SpinButton)
        .map(|part| {
            let node = part.accesskit_node();
            (node.label().unwrap_or_default(), node.numeric_value(), node.max_numeric_value())
        })
        .collect();
    assert_eq!(
        parts,
        [
            ("Year".to_owned(), Some(2028.0), Some(9999.0)),
            ("Month".to_owned(), Some(3.0), Some(12.0)),
            ("Day".to_owned(), Some(15.0), Some(31.0)),
        ]
    );
}

#[test]
fn a_value_the_application_sets_is_read_into_the_parts() {
    let mut harness = date("2028-03-15");
    *harness.state_mut() = "2029-11-02".to_owned();
    harness.run();
    let day = harness.get_by_role_and_label(Role::SpinButton, "Day");
    assert_eq!(day.accesskit_node().value().as_deref(), Some("02"));
}

/// The fill and stroke colours of the rectangles the last frame drew.
fn rectangles(harness: &Harness<'_, String>) -> Vec<(egui::Color32, egui::Color32)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) => Some((rect.fill, rect.stroke.color)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_focused_part_has_the_selected_surface_and_the_input_the_focus_ring() {
    let mut harness = date("2028-03-15");
    let p = Theme::default().palette(harness.ctx.theme());
    let drawn = rectangles(&harness);
    assert!(!drawn.iter().any(|(fill, stroke)| *fill == p.selected || *stroke == p.focus));
    focus(&mut harness, "Month");
    let drawn = rectangles(&harness);
    assert!(drawn.iter().any(|(fill, _)| *fill == p.selected), "the part");
    assert!(drawn.iter().any(|(_, stroke)| *stroke == p.focus), "the ring");
}

#[test]
fn hovering_turns_the_boundary_accent() {
    let mut harness = date("2028-03-15");
    let p = Theme::default().palette(harness.ctx.theme());
    let accent = |harness: &Harness<'_, String>| {
        rectangles(harness).iter().any(|(_, stroke)| *stroke == p.accent)
    };
    assert!(!accent(&harness));
    harness.get_by_role_and_label(Role::SpinButton, "Day").hover();
    harness.run();
    assert!(accent(&harness));
}

#[test]
fn the_input_is_one_control_tall_and_what_follows_sits_below_it() {
    let harness = date("2028-03-15");
    let input = harness.get_by_role_and_label(Role::DateInput, "When").rect();
    assert_eq!(input.height(), armature_egui::foundations::CONTROL_HEIGHT);
    assert!(harness.get_by_label("After").rect().top() >= input.bottom());
    let day = harness.get_by_role_and_label(Role::SpinButton, "Day").rect();
    assert!(input.contains_rect(day));
}

#[test]
fn an_empty_year_with_no_bounds_steps_to_the_current_year() {
    let mut harness = input(InputType::Date, "", None, None);
    let today = armature_egui::dates::Date::new(2031, 6, 1);
    armature_egui::dates::set_today(&harness.ctx, today);
    focus(&mut harness, "Year");
    press(&mut harness, &[Key::ArrowUp]);
    let year = harness.get_by_role_and_label(Role::SpinButton, "Year");
    assert_eq!(year.accesskit_node().value().as_deref(), Some("2031"));
}
