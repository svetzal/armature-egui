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
fn a_time_has_no_tab_stop_after_its_minutes() {
    let mut harness = input(InputType::Time, "10:30", None, None);
    focus(&mut harness, "Hours");
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_part(&harness).as_deref(), Some("Minutes"));
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_part(&harness), None);
    assert!(harness.get_by_label("After").is_focused(), "no picker button between");
}

#[test]
fn typing_fills_each_part_and_moves_to_the_next() {
    let mut harness = input(InputType::Date, "", None, None);
    focus(&mut harness, "Year");
    type_digits(&mut harness, "2028");
    assert_eq!(focused_part(&harness).as_deref(), Some("Year"), "a year takes six digits");
    press(&mut harness, &[Key::Tab]);
    type_digits(&mut harness, "0315");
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
fn backspace_empties_a_time_part_and_the_value() {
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
            ("Year".to_owned(), Some(2028.0), Some(275_760.0)),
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

// Armature's date-time-parts.spec.js, case by case.

/// The words part `name` shows.
fn part(harness: &Harness<'_, String>, name: &str) -> String {
    harness
        .get_by_role_and_label(Role::SpinButton, name)
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

fn part_names(harness: &Harness<'_, String>) -> Vec<String> {
    harness
        .query_all_by_role(Role::SpinButton)
        .filter_map(|part| part.accesskit_node().label())
        .collect()
}

#[test]
fn a_digit_that_completes_a_month_moves_on_to_the_next_part() {
    let mut harness = input(InputType::Date, "", None, None);
    focus(&mut harness, "Month");
    type_digits(&mut harness, "27");
    assert_eq!((part(&harness, "Month"), part(&harness, "Day")), ("02".into(), "07".into()));
}

#[test]
fn a_1_waits_for_a_second_digit_which_completes_the_month() {
    let mut harness = input(InputType::Date, "", None, None);
    focus(&mut harness, "Month");
    type_digits(&mut harness, "1");
    assert_eq!(part(&harness, "Month"), "01");
    type_digits(&mut harness, "1");
    assert_eq!(part(&harness, "Month"), "11");
}

#[test]
fn the_year_takes_up_to_six_digits_so_four_digits_stay_in_the_year() {
    let mut harness = input(InputType::Date, "", None, None);
    focus(&mut harness, "Year");
    type_digits(&mut harness, "2028");
    assert_eq!(part(&harness, "Year"), "2028");
    type_digits(&mut harness, "1");
    assert_eq!(part(&harness, "Year"), "20281");
    type_digits(&mut harness, "0");
    assert_eq!(part(&harness, "Year"), "202810");
    type_digits(&mut harness, "5");
    assert_eq!(
        (part(&harness, "Year"), part(&harness, "Month")),
        ("202810".into(), "05".into())
    );
}

#[test]
fn a_digit_that_completes_an_hour_moves_on_to_the_minute() {
    let mut harness = input(InputType::Time, "", None, None);
    focus(&mut harness, "Hours");
    type_digits(&mut harness, "945");
    assert_eq!((part(&harness, "Hours"), part(&harness, "Minutes")), ("09".into(), "45".into()));
}

#[test]
fn backspace_and_delete_empty_the_whole_focused_part_and_the_value() {
    for key in [Key::Backspace, Key::Delete] {
        let mut harness = date("2028-03-15");
        focus(&mut harness, "Year");
        press(&mut harness, &[key]);
        assert_eq!(part(&harness, "Year"), "yyyy", "{key:?}");
        assert_eq!(part(&harness, "Month"), "03", "{key:?}");
        assert_eq!(harness.state(), "", "{key:?}");
    }
}

#[test]
fn an_empty_month_day_or_hour_goes_to_its_least_on_up_and_greatest_on_down() {
    for (kind, name, least, greatest) in [
        (InputType::Date, "Month", "01", "12"),
        (InputType::Date, "Day", "01", "31"),
        (InputType::Time, "Hours", "00", "23"),
    ] {
        let mut harness = input(kind, "", None, None);
        focus(&mut harness, name);
        press(&mut harness, &[Key::ArrowUp]);
        assert_eq!(part(&harness, name), least, "{name}");
        press(&mut harness, &[Key::Backspace, Key::ArrowDown]);
        assert_eq!(part(&harness, name), greatest, "{name}");
    }
}

#[test]
fn an_empty_minute_goes_to_00_on_up_and_59_on_down() {
    let mut harness = input(InputType::Time, "09:15", None, None);
    focus(&mut harness, "Minutes");
    press(&mut harness, &[Key::Backspace, Key::ArrowUp]);
    assert_eq!(harness.state(), "09:00");
    press(&mut harness, &[Key::Backspace, Key::ArrowDown]);
    assert_eq!(harness.state(), "09:59");
}

#[test]
fn an_empty_year_goes_to_a_bound_year_or_the_current_year() {
    for (case, min, max, up, down) in [
        ("no bounds", None, None, "2031", "2031"),
        ("both bounds", Some("2027-03-05"), Some("2029-06-20"), "2027", "2029"),
        ("only a min, before now", Some("2027-03-05"), None, "2027", "2031"),
        ("only a min, after now", Some("2035-01-01"), None, "2035", "275760"),
        ("only a max, after now", None, Some("2035-01-01"), "2031", "2035"),
        ("only a max, before now", None, Some("2029-06-20"), "0001", "2029"),
    ] {
        let mut harness = input(InputType::Date, "", min, max);
        armature_egui::dates::set_today(&harness.ctx, armature_egui::dates::Date::new(2031, 6, 1));
        focus(&mut harness, "Year");
        press(&mut harness, &[Key::ArrowUp]);
        assert_eq!(part(&harness, "Year"), up, "{case}");
        press(&mut harness, &[Key::Backspace, Key::ArrowDown]);
        assert_eq!(part(&harness, "Year"), down, "{case}");
    }
}

#[test]
fn the_day_wraps_from_31_to_1_whatever_the_month() {
    let mut harness = input(InputType::Date, "2028-02-28", None, None);
    focus(&mut harness, "Day");
    let mut seen = vec![];
    for key in [
        Key::ArrowUp,
        Key::ArrowUp,
        Key::ArrowUp,
        Key::ArrowUp,
        Key::ArrowDown,
    ] {
        press(&mut harness, &[key]);
        seen.push((part(&harness, "Day"), harness.state().clone()));
    }
    let expected = [
        ("29", "2028-02-29"),
        ("30", ""),
        ("31", ""),
        ("01", "2028-02-01"),
        ("31", ""),
    ];
    let expected: Vec<_> = expected
        .iter()
        .map(|(day, value)| ((*day).to_owned(), (*value).to_owned()))
        .collect();
    assert_eq!(seen, expected);
}

#[test]
fn changing_the_month_never_changes_the_day() {
    let mut harness = input(InputType::Date, "2028-01-31", None, None);
    focus(&mut harness, "Month");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(
        (part(&harness, "Month"), part(&harness, "Day"), harness.state().clone()),
        ("02".into(), "31".into(), String::new())
    );
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "2028-03-31");
}

#[test]
fn a_time_shows_seconds_for_seconds_that_are_not_zero_or_a_step_that_is_not_whole_minutes() {
    for (value, step, shown) in [
        ("10:30:15", None, true),
        ("10:30", None, false),
        ("10:30:00", None, false),
        ("10:30", Some(1.0), true),
        ("10:30", Some(900.0), false),
    ] {
        let harness = harness().build_ui_state(
            move |ui, value: &mut String| {
                let mut input =
                    Input::new("when", value).accessible_name("When").input_type(InputType::Time);
                if let Some(step) = step {
                    input = input.step(step);
                }
                ui.add(input);
            },
            value.to_owned(),
        );
        assert_eq!(part_names(&harness).contains(&"Seconds".to_owned()), shown, "{value} {step:?}");
        assert_eq!(harness.state(), value, "the value stays as given");
    }
}

/// The colour of each piece of text the last frame drew: the parts and the
/// separators between them.
fn text_colours(harness: &Harness<'_, String>) -> Vec<(String, egui::Color32)> {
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
fn an_input_with_every_part_empty_is_muted_like_a_placeholder() {
    let harness = date("");
    let p = Theme::default().palette(harness.ctx.theme());
    let drawn = text_colours(&harness);
    assert_eq!(drawn.len(), 5, "three parts and two separators: {drawn:?}");
    assert!(drawn.iter().all(|(_, colour)| *colour == p.muted), "{drawn:?}");
}

#[test]
fn once_one_part_has_a_value_every_part_is_ink() {
    let mut harness = date("");
    let p = Theme::default().palette(harness.ctx.theme());
    focus(&mut harness, "Month");
    press(&mut harness, &[Key::ArrowUp]);
    let drawn = text_colours(&harness);
    assert!(drawn.iter().any(|(words, _)| words == "yyyy"), "the year is still empty");
    assert!(drawn.iter().all(|(_, colour)| *colour == p.ink), "{drawn:?}");
}

#[test]
fn a_complete_date_is_ink() {
    let harness = date("2028-03-15");
    let p = Theme::default().palette(harness.ctx.theme());
    let drawn = text_colours(&harness);
    assert_eq!(drawn.len(), 5, "{drawn:?}");
    assert!(drawn.iter().all(|(_, colour)| *colour == p.ink), "{drawn:?}");
}

fn all(drawn: &[(String, egui::Color32)], colour: egui::Color32) -> bool {
    !drawn.is_empty() && drawn.iter().all(|(_, drawn)| *drawn == colour)
}

#[test]
fn an_empty_time_input_is_muted() {
    let harness = input(InputType::Time, "", None, None);
    let p = Theme::default().palette(harness.ctx.theme());
    assert!(all(&text_colours(&harness), p.muted));
}

#[test]
fn emptying_the_one_part_with_a_value_mutes_every_part_again() {
    let mut harness = date("");
    let p = Theme::default().palette(harness.ctx.theme());
    focus(&mut harness, "Year");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(harness.state(), "", "one part makes no date");
    assert!(all(&text_colours(&harness), p.ink));
    press(&mut harness, &[Key::Backspace]);
    assert!(all(&text_colours(&harness), p.muted));
}

#[test]
fn a_digit_typed_into_one_time_part_makes_every_part_ink() {
    let mut harness = input(InputType::Time, "", None, None);
    let p = Theme::default().palette(harness.ctx.theme());
    focus(&mut harness, "Hours");
    harness.event(egui::Event::Text("9".to_owned()));
    harness.run();
    assert_eq!(harness.state(), "");
    assert!(all(&text_colours(&harness), p.ink));
}

#[test]
fn complete_dates_and_times_are_ink_inside_or_outside_their_bounds() {
    for (kind, value, min, max) in [
        (InputType::Time, "10:30", None, None),
        (InputType::Date, "2026-06-01", Some("2027-01-01"), Some("2029-12-31")),
        (InputType::Time, "08:30", Some("09:00"), Some("17:00")),
    ] {
        let harness = input(kind, value, min, max);
        let p = Theme::default().palette(harness.ctx.theme());
        assert!(all(&text_colours(&harness), p.ink), "{value}");
    }
}

#[test]
fn clearing_a_complete_date_mutes_it() {
    let mut harness = date("2028-03-15");
    let p = Theme::default().palette(harness.ctx.theme());
    harness.state_mut().clear();
    harness.run();
    assert!(all(&text_colours(&harness), p.muted));
}
