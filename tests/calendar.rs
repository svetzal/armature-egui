//! Armature's calendar, as its contract section "Calendar" sets it. The
//! cases mirror Armature's calendar.spec.js on its catalogue example:
//! March 2027, today 18 March, the days from 5 March to 20 June 2027 enabled,
//! the week starting on Sunday, nothing chosen yet.

mod support;

use armature_egui::dates::{self, Date, Month, Weekday};
use armature_egui::foundations::Theme;
use armature_egui::organisms::{Calendar, CalendarWords};
use egui::epaint::Shape;
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// The month shown, the chosen day, and how many times a day was chosen.
type Bench = (Month, Option<Date>, usize);

fn date(text: &str) -> Date {
    Date::parse(text).expect("a date")
}

fn calendar_with(week_start: Weekday, words: &CalendarWords<'static>) -> Harness<'static, Bench> {
    let words = *words;
    let mut harness = harness().build_ui_state(
        move |ui, (shown, selected, chosen): &mut Bench| {
            let calendar = Calendar::new("example", shown, selected)
                .min(date("2027-03-05"))
                .max(date("2027-06-20"))
                .week_starts_on(week_start)
                .words(words);
            if ui.add(calendar).changed() {
                *chosen += 1;
            }
            let _ = ui.button("After");
        },
        (Month::new(2027, 3).unwrap(), None, 0),
    );
    dates::set_today(&harness.ctx, Date::new(2027, 3, 18));
    harness.run();
    harness
}

fn calendar() -> Harness<'static, Bench> {
    calendar_with(Weekday::Sunday, &CalendarWords::ENGLISH)
}

fn day<'h>(harness: &'h Harness<'_, Bench>, number: u32) -> egui_kittest::Node<'h> {
    let words = number.to_string();
    harness
        .query_all_by_role(Role::Button)
        .find(|button| button.accesskit_node().label().as_deref() == Some(words.as_str()))
        .unwrap_or_else(|| panic!("day {number} is a button"))
}

fn heading(harness: &Harness<'_, Bench>) -> String {
    harness.get_by_role(Role::Heading).accesskit_node().label().unwrap_or_default()
}

fn focused_day(harness: &Harness<'_, Bench>) -> Option<String> {
    harness
        .query_all_by_role(Role::Button)
        .find(egui_kittest::Node::is_focused)
        .and_then(|button| button.accesskit_node().label())
}

fn focus_day(harness: &mut Harness<'_, Bench>, number: u32, keys: &[Key]) {
    day(harness, number).focus();
    harness.run();
    press(harness, keys);
}

fn press(harness: &mut Harness<'_, Bench>, keys: &[Key]) {
    for key in keys {
        harness.key_press(*key);
        harness.run();
    }
}

fn shift(harness: &mut Harness<'_, Bench>, key: Key) {
    harness.key_press_modifiers(Modifiers::SHIFT, key);
    harness.run();
}

fn chosen(harness: &Harness<'_, Bench>) -> Option<String> {
    harness.state().1.map(|day| day.to_string())
}

// Semantics.

#[test]
fn a_grid_labelled_by_the_month_heading_which_is_a_polite_live_region() {
    let harness = calendar();
    let grid = harness.get_by_role(Role::Grid);
    assert_eq!(grid.accesskit_node().label().as_deref(), Some("March 2027"));
    let heading = harness.get_by_role(Role::Heading);
    assert_eq!(heading.accesskit_node().data().live(), Some(egui::accesskit::Live::Polite));
    assert_eq!(heading.accesskit_node().data().level(), Some(2));
}

#[test]
fn the_week_starts_on_sunday_with_the_full_weekday_names_on_the_columns() {
    let harness = calendar();
    let names: Vec<_> = harness
        .query_all_by_role(Role::ColumnHeader)
        .filter_map(|header| header.accesskit_node().label())
        .collect();
    assert_eq!(
        names,
        [
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday"
        ]
    );
}

#[test]
fn the_week_can_start_on_another_day_and_the_words_can_change() {
    let mut words = CalendarWords::ENGLISH;
    words.weekdays[0] = "Lundi";
    words.months[2] = "Mars";
    words.next_month = "Mois suivant";
    let harness = calendar_with(Weekday::Monday, &words);
    let first = harness.query_all_by_role(Role::ColumnHeader).next().unwrap();
    assert_eq!(first.accesskit_node().label().as_deref(), Some("Lundi"));
    assert_eq!(heading(&harness), "Mars 2027");
    harness.get_by_role_and_label(Role::Button, "Mois suivant");
}

#[test]
fn today_is_the_current_date_and_days_outside_the_bounds_are_disabled() {
    let harness = calendar();
    let current = day(&harness, 18).accesskit_node().data().aria_current();
    assert_eq!(current, Some(egui::accesskit::AriaCurrent::Date));
    assert!(day(&harness, 4).accesskit_node().is_disabled());
    assert!(!day(&harness, 5).accesskit_node().is_disabled());
}

#[test]
fn each_day_button_is_in_a_cell_in_a_row_of_the_grid() {
    let harness = calendar();
    let grid = harness.get_by_role(Role::Grid);
    let rows = grid.query_all_by_role(Role::Row).count();
    assert_eq!(rows, 6, "the weekday headings and five weeks");
    let cell = day(&harness, 18).parent().expect("a cell");
    assert_eq!(cell.accesskit_node().role(), Role::Cell);
}

#[test]
fn the_adjacent_months_are_not_buttons() {
    let harness = calendar();
    let buttons = harness
        .query_all_by_role(Role::Button)
        .filter(|button| {
            button
                .accesskit_node()
                .label()
                .is_some_and(|label| label.parse::<u32>().is_ok())
        })
        .count();
    assert_eq!(buttons, 31, "March only: not 28 February or 1 to 3 April");
}

// Tab.

#[test]
fn previous_next_and_the_grid_are_three_tab_stops_the_grid_on_today() {
    let mut harness = calendar();
    harness.get_by_label("Previous month").focus();
    harness.run();
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("Next month").is_focused());
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_day(&harness).as_deref(), Some("18"));
    shift(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Next month").is_focused());
    press(&mut harness, &[Key::Tab, Key::Tab]);
    assert!(harness.get_by_label("After").is_focused(), "one Tab stop in the grid");
}

#[test]
fn the_grid_is_one_tab_stop_on_the_selected_day_once_a_day_is_chosen() {
    let mut harness = calendar();
    focus_day(&mut harness, 18, &[Key::ArrowRight, Key::ArrowRight, Key::Enter]);
    assert_eq!(chosen(&harness).as_deref(), Some("2027-03-20"));
    harness.get_by_label("Next month").focus();
    harness.run();
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_day(&harness).as_deref(), Some("20"));
}

#[test]
fn in_a_month_without_today_or_a_chosen_day_the_tab_stop_is_the_first_enabled_day() {
    let mut harness = calendar();
    harness.get_by_label("Next month").click();
    harness.run();
    assert_eq!(heading(&harness), "April 2027");
    harness.get_by_label("Next month").focus();
    harness.run();
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused_day(&harness).as_deref(), Some("1"));
}

#[test]
fn in_a_month_with_no_enabled_day_the_tab_stop_is_the_first_of_the_month() {
    // Bounds the wrong way round leave no day enabled.
    let mut harness = harness().build_ui_state(
        |ui, (shown, selected): &mut (Month, Option<Date>)| {
            let calendar = Calendar::new("upside-down", shown, selected)
                .min(date("2027-04-20"))
                .max(date("2027-04-10"));
            ui.add(calendar);
        },
        (Month::new(2027, 4).unwrap(), None),
    );
    harness.run();
    harness.get_by_label("Next month").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    let first = harness
        .query_all_by_role(Role::Button)
        .find(egui_kittest::Node::is_focused)
        .and_then(|button| button.accesskit_node().label());
    assert_eq!(first.as_deref(), Some("1"));
}

#[test]
fn the_arrows_move_by_a_day_and_a_week() {
    for (key, to) in [
        (Key::ArrowRight, "19"),
        (Key::ArrowLeft, "17"),
        (Key::ArrowDown, "25"),
        (Key::ArrowUp, "11"),
    ] {
        let mut harness = calendar();
        focus_day(&mut harness, 18, &[key]);
        assert_eq!(focused_day(&harness).as_deref(), Some(to), "{key:?}");
    }
}

#[test]
fn a_move_into_the_next_month_shows_it_and_keeps_focus_on_the_day() {
    let mut harness = calendar();
    focus_day(&mut harness, 25, &[Key::ArrowDown]);
    assert_eq!(heading(&harness), "April 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("1"));
    press(&mut harness, &[Key::ArrowLeft]);
    assert_eq!(heading(&harness), "March 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("31"));
}

#[test]
fn a_disabled_day_is_reachable() {
    let mut harness = calendar();
    focus_day(&mut harness, 11, &[Key::ArrowUp]);
    assert_eq!(focused_day(&harness).as_deref(), Some("4"));
}

// Home and End.

#[test]
fn home_goes_to_the_first_day_of_the_week_and_end_to_the_last() {
    let mut harness = calendar();
    focus_day(&mut harness, 18, &[Key::Home]);
    assert_eq!(focused_day(&harness).as_deref(), Some("14"));
    press(&mut harness, &[Key::End]);
    assert_eq!(focused_day(&harness).as_deref(), Some("20"));
}

#[test]
fn home_and_end_follow_the_week_start() {
    let mut harness = calendar_with(Weekday::Monday, &CalendarWords::ENGLISH);
    focus_day(&mut harness, 18, &[Key::Home]);
    assert_eq!(focused_day(&harness).as_deref(), Some("15"));
    press(&mut harness, &[Key::End]);
    assert_eq!(focused_day(&harness).as_deref(), Some("21"));
}

#[test]
fn end_on_the_last_week_moves_into_the_next_month() {
    let mut harness = calendar();
    focus_day(&mut harness, 31, &[Key::End]);
    assert_eq!(heading(&harness), "April 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("3"));
}

// Page Up and Page Down.

#[test]
fn page_down_and_page_up_move_by_a_month_to_the_same_day() {
    let mut harness = calendar();
    focus_day(&mut harness, 18, &[Key::PageDown]);
    assert_eq!(heading(&harness), "April 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("18"));
    press(&mut harness, &[Key::PageUp]);
    assert_eq!(heading(&harness), "March 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("18"));
}

#[test]
fn shift_page_down_goes_no_later_than_max_in_its_month() {
    let mut harness = calendar();
    focus_day(&mut harness, 18, &[]);
    shift(&mut harness, Key::PageDown);
    assert_eq!(heading(&harness), "June 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("20"));
}

#[test]
fn shift_page_up_goes_no_earlier_than_min_in_its_month() {
    let mut harness = calendar();
    show_june(&mut harness);
    focus_day(&mut harness, 18, &[]);
    shift(&mut harness, Key::PageUp);
    assert_eq!(heading(&harness), "March 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("5"));
}

#[test]
fn a_day_the_target_month_lacks_goes_to_its_last_day() {
    let mut harness = calendar();
    focus_day(&mut harness, 31, &[Key::PageDown]);
    assert_eq!(focused_day(&harness).as_deref(), Some("30"));
    press(&mut harness, &[Key::PageDown, Key::PageDown]);
    assert_eq!(heading(&harness), "June 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("30"));
    assert!(day(&harness, 30).accesskit_node().is_disabled());
}

#[test]
fn two_page_downs_in_one_frame_move_two_months() {
    let mut harness = calendar();
    focus_day(&mut harness, 18, &[]);
    press_twice(&mut harness, Key::PageDown);
    assert_eq!(heading(&harness), "May 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("18"));
}

#[test]
fn enter_or_space_chooses_the_focused_day_and_keeps_focus_on_it() {
    for key in [Key::Enter, Key::Space] {
        let mut harness = calendar();
        focus_day(&mut harness, 18, &[Key::ArrowRight, key]);
        assert_eq!(chosen(&harness).as_deref(), Some("2027-03-19"), "{key:?}");
        assert_eq!(harness.state().2, 1, "the response changed once");
        assert_eq!(focused_day(&harness).as_deref(), Some("19"));
        let cell = day(&harness, 19).parent().unwrap();
        assert!(cell.accesskit_node().is_selected().unwrap_or(false));
    }
}

#[test]
fn enter_or_space_on_a_disabled_day_does_nothing() {
    for key in [Key::Enter, Key::Space] {
        let mut harness = calendar();
        focus_day(&mut harness, 4, &[key]);
        assert_eq!(focused_day(&harness).as_deref(), Some("4"));
        assert_eq!(chosen(&harness), None, "{key:?}");
    }
}

#[test]
fn a_click_chooses_an_enabled_day_and_not_a_disabled_one() {
    let mut harness = calendar();
    day(&harness, 4).click();
    harness.run();
    assert_eq!(chosen(&harness), None);
    day(&harness, 22).click();
    harness.run();
    assert_eq!(chosen(&harness).as_deref(), Some("2027-03-22"));
    assert_eq!(focused_day(&harness).as_deref(), Some("22"));
}

// Month buttons.

#[test]
fn enter_or_space_on_a_month_button_shows_that_month_and_keeps_focus() {
    for key in [Key::Enter, Key::Space] {
        let mut harness = calendar();
        harness.get_by_label("Next month").focus();
        harness.run();
        press(&mut harness, &[key]);
        assert_eq!(heading(&harness), "April 2027");
        assert!(harness.get_by_label("Next month").is_focused());
        harness.get_by_label("Previous month").focus();
        harness.run();
        press(&mut harness, &[key]);
        assert_eq!(heading(&harness), "March 2027");
        assert!(harness.get_by_label("Previous month").is_focused());
    }
}

/// Show June 2027, the month of max, with the next-month button.
fn show_june(harness: &mut Harness<'_, Bench>) {
    for month in ["April 2027", "May 2027", "June 2027"] {
        harness.get_by_label("Next month").click();
        harness.run();
        assert_eq!(heading(harness), month);
    }
}

fn month_button_disabled(harness: &Harness<'_, Bench>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().is_disabled()
}

// Month buttons at the bounds: March 2027 holds min, 5 March; June 2027
// holds max, 20 June.

#[test]
fn in_the_month_of_min_previous_month_is_disabled_and_next_month_is_not() {
    let harness = calendar();
    assert!(month_button_disabled(&harness, "Previous month"));
    assert!(!month_button_disabled(&harness, "Next month"));
}

#[test]
fn in_the_month_of_max_next_month_is_disabled_and_previous_month_is_not() {
    let mut harness = calendar();
    show_june(&mut harness);
    assert!(month_button_disabled(&harness, "Next month"));
    assert!(!month_button_disabled(&harness, "Previous month"));
}

#[test]
fn between_the_bounds_neither_month_button_is_disabled() {
    let mut harness = calendar();
    harness.get_by_label("Next month").click();
    harness.run();
    assert_eq!(heading(&harness), "April 2027");
    assert!(!month_button_disabled(&harness, "Previous month"));
    assert!(!month_button_disabled(&harness, "Next month"));
}

#[test]
fn a_disabled_month_button_is_a_tab_stop() {
    let mut harness = calendar();
    harness.get_by_label("Next month").focus();
    harness.run();
    shift(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Previous month").is_focused());
}

#[test]
fn enter_or_space_on_a_disabled_month_button_does_nothing() {
    for key in [Key::Enter, Key::Space] {
        let mut harness = calendar();
        harness.get_by_label("Previous month").focus();
        harness.run();
        press(&mut harness, &[key]);
        assert_eq!(heading(&harness), "March 2027", "{key:?}");
        assert!(harness.get_by_label("Previous month").is_focused());
        show_june(&mut harness);
        harness.get_by_label("Next month").focus();
        harness.run();
        press(&mut harness, &[key]);
        assert_eq!(heading(&harness), "June 2027", "{key:?}");
        assert!(harness.get_by_label("Next month").is_focused());
    }
}

#[test]
fn a_click_on_a_disabled_month_button_does_nothing() {
    let mut harness = calendar();
    harness.get_by_label("Previous month").click();
    harness.run();
    assert_eq!(heading(&harness), "March 2027");
}

#[test]
fn focus_stays_on_the_month_button_that_becomes_disabled() {
    let mut harness = calendar();
    for _ in 0..2 {
        harness.get_by_label("Next month").click();
        harness.run();
    }
    assert_eq!(heading(&harness), "May 2027");
    harness.get_by_label("Next month").focus();
    harness.run();
    press(&mut harness, &[Key::Enter]);
    assert_eq!(heading(&harness), "June 2027");
    assert!(month_button_disabled(&harness, "Next month"));
    assert!(harness.get_by_label("Next month").is_focused());
    shift(&mut harness, Key::Tab);
    press(&mut harness, &[Key::Enter]);
    assert_eq!(heading(&harness), "May 2027");
    press(&mut harness, &[Key::Enter]);
    assert_eq!(heading(&harness), "April 2027");
    press(&mut harness, &[Key::Enter]);
    assert_eq!(heading(&harness), "March 2027");
    assert!(month_button_disabled(&harness, "Previous month"));
    assert!(harness.get_by_label("Previous month").is_focused());
}

#[test]
fn a_disabled_month_button_shows_the_not_allowed_cursor() {
    let mut harness = calendar();
    harness.get_by_label("Previous month").hover();
    harness.run();
    assert_eq!(harness.output().platform_output.cursor_icon, egui::CursorIcon::NotAllowed);
}

#[test]
fn a_month_outside_the_bounds_shows_as_the_nearer_bounds_month() {
    let mut harness = calendar();
    harness.state_mut().0 = Month::new(2026, 11).unwrap();
    harness.run();
    assert_eq!(heading(&harness), "March 2027");
    harness.state_mut().0 = Month::new(2031, 1).unwrap();
    harness.run();
    assert_eq!(heading(&harness), "June 2027");
}

// Keys at the bounds.

#[test]
fn page_up_in_the_month_of_min_goes_to_min() {
    let mut harness = calendar();
    focus_day(&mut harness, 18, &[Key::PageUp]);
    assert_eq!(heading(&harness), "March 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("5"));
}

#[test]
fn page_down_in_the_month_of_max_goes_to_max() {
    let mut harness = calendar();
    show_june(&mut harness);
    focus_day(&mut harness, 18, &[Key::PageDown]);
    assert_eq!(heading(&harness), "June 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("20"));
}

#[test]
fn page_up_into_the_month_of_min_keeps_the_same_day_disabled_but_reachable() {
    let mut harness = calendar();
    harness.get_by_label("Next month").click();
    harness.run();
    focus_day(&mut harness, 2, &[Key::PageUp]);
    assert_eq!(heading(&harness), "March 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("2"));
    assert!(day(&harness, 2).accesskit_node().is_disabled());
}

// 1 March 2027 is a Monday; 30 June 2027 is a Wednesday.
#[test]
fn a_key_that_would_cross_into_february_does_nothing() {
    for (key, from) in [(Key::ArrowLeft, 1), (Key::ArrowUp, 3), (Key::Home, 1)] {
        let mut harness = calendar();
        focus_day(&mut harness, from, &[key]);
        assert_eq!(heading(&harness), "March 2027", "{key:?}");
        assert_eq!(focused_day(&harness), Some(from.to_string()), "{key:?}");
    }
}

#[test]
fn a_key_that_would_cross_into_july_does_nothing() {
    for (key, from) in [(Key::ArrowRight, 30), (Key::ArrowDown, 28), (Key::End, 30)] {
        let mut harness = calendar();
        show_june(&mut harness);
        focus_day(&mut harness, from, &[key]);
        assert_eq!(heading(&harness), "June 2027", "{key:?}");
        assert_eq!(focused_day(&harness), Some(from.to_string()), "{key:?}");
    }
}

/// Press `key` twice in one frame, as two quick presses.
fn press_twice(harness: &mut Harness<'_, Bench>, key: Key) {
    for _ in 0..2 {
        harness.event(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run();
}

#[test]
fn two_quick_page_ups_that_reach_the_bound_stop_at_min() {
    let mut harness = calendar();
    harness.get_by_label("Next month").click();
    harness.run();
    focus_day(&mut harness, 18, &[]);
    press_twice(&mut harness, Key::PageUp);
    assert_eq!(heading(&harness), "March 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("5"));
}

#[test]
fn two_quick_page_downs_that_reach_the_bound_stop_at_max() {
    let mut harness = calendar();
    for _ in 0..2 {
        harness.get_by_label("Next month").click();
        harness.run();
    }
    focus_day(&mut harness, 18, &[]);
    press_twice(&mut harness, Key::PageDown);
    assert_eq!(heading(&harness), "June 2027");
    assert_eq!(focused_day(&harness).as_deref(), Some("20"));
}

// Appearance.

/// The rectangles the last frame drew, as fill and stroke colours with their
/// rectangle.
fn rectangles(harness: &Harness<'_, Bench>) -> Vec<(egui::Rect, egui::Color32, egui::Color32)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) => Some((rect.rect, rect.fill, rect.stroke.color)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_day_is_a_square_cell_at_least_the_target_size() {
    let harness = calendar();
    let rect = day(&harness, 10).rect();
    assert_eq!(rect.width(), rect.height());
    assert!(rect.width() >= armature_egui::foundations::TARGET_SIZE);
}

#[test]
fn today_has_an_inset_ring_in_the_selected_cue_and_the_selected_day_the_accent_fill() {
    let mut harness = calendar();
    let p = Theme::default().palette(harness.ctx.theme());
    let today = day(&harness, 18).rect();
    assert!(
        rectangles(&harness)
            .iter()
            .any(|(rect, _, stroke)| *rect == today && *stroke == p.selected_cue)
    );
    focus_day(&mut harness, 19, &[Key::Enter]);
    harness.get_by_label("After").focus();
    harness.run();
    let selected = day(&harness, 19).rect();
    assert!(
        rectangles(&harness)
            .iter()
            .any(|(rect, fill, _)| *rect == selected && *fill == p.accent)
    );
}

#[test]
fn the_focus_ring_is_drawn_inside_the_cell() {
    let mut harness = calendar();
    let p = Theme::default().palette(harness.ctx.theme());
    focus_day(&mut harness, 18, &[Key::ArrowRight]);
    let cell = day(&harness, 19).rect();
    let ring = rectangles(&harness)
        .into_iter()
        .find(|(_, _, stroke)| *stroke == p.focus)
        .expect("a focus ring");
    assert!(cell.contains_rect(ring.0));
}

#[test]
fn an_enabled_day_shows_the_hover_surface_and_a_disabled_one_does_not() {
    let mut harness = calendar();
    let p = Theme::default().palette(harness.ctx.theme());
    for (number, hovered) in [(10, true), (4, false)] {
        day(&harness, number).hover();
        harness.run();
        let cell = day(&harness, number).rect();
        let shown = rectangles(&harness)
            .iter()
            .any(|(rect, fill, _)| *rect == cell && *fill == p.hover);
        assert_eq!(shown, hovered, "{number}");
    }
}

#[test]
fn a_disabled_day_shows_the_not_allowed_cursor() {
    let mut harness = calendar();
    day(&harness, 4).hover();
    harness.run();
    let cursor = harness.output().platform_output.cursor_icon;
    assert_eq!(cursor, egui::CursorIcon::NotAllowed);
    day(&harness, 10).hover();
    harness.run();
    assert_ne!(harness.output().platform_output.cursor_icon, egui::CursorIcon::NotAllowed);
}

#[test]
fn the_heading_and_weekday_names_have_bounds_on_screen() {
    let harness = calendar();
    let heading = harness.get_by_role(Role::Heading);
    assert!(heading.accesskit_node().data().bounds().is_some());
    for header in harness.query_all_by_role(Role::ColumnHeader) {
        assert!(header.accesskit_node().data().bounds().is_some());
    }
}

#[test]
fn the_heading_row_sits_a_small_space_above_the_grid_whatever_the_spacing_around() {
    let mut harness = harness().build_ui_state(
        |ui, (shown, selected): &mut (Month, Option<Date>)| {
            ui.spacing_mut().item_spacing.y = 20.0;
            ui.add(Calendar::new("spaced", shown, selected));
        },
        (Month::new(2027, 3).unwrap(), None),
    );
    harness.run();
    let buttons = harness.get_by_label("Previous month").rect();
    let grid = harness.get_by_role(Role::Grid).rect();
    assert_eq!(grid.top() - buttons.bottom(), armature_egui::foundations::SPACE_2);
}

#[test]
fn a_disabled_day_has_a_line_through_its_number() {
    let harness = calendar();
    let lines_in = |number| {
        let cell = day(&harness, number).rect();
        harness
            .output()
            .shapes
            .iter()
            .filter(|clipped| match &clipped.shape {
                Shape::LineSegment { points, .. } => {
                    points.iter().all(|point| cell.contains(*point))
                }
                _ => false,
            })
            .count()
    };
    assert_eq!(lines_in(4), 1);
    assert_eq!(lines_in(10), 0);
}
