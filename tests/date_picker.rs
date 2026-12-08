//! Armature's date picker, as its contract section "Date picker" sets it.
//! The cases mirror Armature's date-picker.spec.js on its catalogue example:
//! a "Due date" field whose changes the application counts, today 18 March
//! 2027, and the days from 5 March to 20 June 2027 enabled.

#[path = "support/placeless.rs"]
mod placeless;
mod support;

use armature_egui::dates::{self, Date};
use armature_egui::organisms::DatePicker;
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// The field's value and how many times the field reported a change.
type Bench = (String, usize);

fn picker() -> Harness<'static, Bench> {
    let mut harness = harness().build_ui_state(
        |ui, (due, changes): &mut Bench| {
            // Above the field, clear of the dialog below it.
            ui.label(format!("Due: {due}."));
            let picker = DatePicker::new("due", "Due date", due)
                .min(Date::new(2027, 3, 5).unwrap())
                .max(Date::new(2027, 6, 20).unwrap());
            if ui.add(picker).changed() {
                *changes += 1;
            }
        },
        (String::new(), 0),
    );
    dates::set_today(&harness.ctx, Date::new(2027, 3, 18));
    harness.run();
    harness
}

fn button<'h>(harness: &'h Harness<'_, Bench>) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::Button, "Choose date")
}

fn is_open(harness: &Harness<'_, Bench>) -> bool {
    harness.query_by_role(Role::Dialog).is_some()
}

fn expanded(harness: &Harness<'_, Bench>) -> Option<bool> {
    button(harness).accesskit_node().data().is_expanded()
}

fn heading(harness: &Harness<'_, Bench>) -> String {
    harness.get_by_role(Role::Heading).accesskit_node().label().unwrap_or_default()
}

/// The label of the focused button: a day's number, a month button's name
/// or "Choose date".
fn focused(harness: &Harness<'_, Bench>) -> Option<String> {
    harness
        .query_all_by_role(Role::Button)
        .find(egui_kittest::Node::is_focused)
        .and_then(|button| button.accesskit_node().label())
}

fn day<'h>(harness: &'h Harness<'_, Bench>, number: u32) -> egui_kittest::Node<'h> {
    let words = number.to_string();
    harness
        .query_all_by_role(Role::Button)
        .find(|button| button.accesskit_node().label().as_deref() == Some(words.as_str()))
        .unwrap_or_else(|| panic!("day {number} is a button"))
}

fn press(harness: &mut Harness<'_, Bench>, key: Key) {
    harness.key_press(key);
    harness.run();
}

fn shift(harness: &mut Harness<'_, Bench>, key: Key) {
    harness.key_press_modifiers(Modifiers::SHIFT, key);
    harness.run();
}

/// Focus the calendar button and open the dialog with `key`.
fn open(harness: &mut Harness<'_, Bench>, key: Key) {
    button(harness).focus();
    harness.run();
    press(harness, key);
    assert!(is_open(harness), "the dialog opens");
}

/// Set the field's value as the application would.
fn fill(harness: &mut Harness<'_, Bench>, value: &str) {
    harness.state_mut().0 = value.to_owned();
    harness.run();
}

// Semantics.

#[test]
fn the_button_and_the_modal_dialog_are_both_named_choose_date() {
    let mut harness = picker();
    let has_popup = button(&harness).accesskit_node().data().has_popup();
    assert_eq!(has_popup, Some(egui::accesskit::HasPopup::Dialog));
    assert_eq!(expanded(&harness), Some(false));
    open(&mut harness, Key::Enter);
    let dialog = harness.get_by_role_and_label(Role::Dialog, "Choose date");
    assert!(dialog.accesskit_node().data().is_modal());
    assert_eq!(expanded(&harness), Some(true));
}

#[test]
fn the_input_is_a_date_input_named_by_the_label_with_its_bounds() {
    let harness = picker();
    let input = harness.get_by_role(Role::DateInput);
    assert_eq!(input.accesskit_node().label().as_deref(), Some("Due date"));
    let years = harness
        .query_all_by_role(Role::SpinButton)
        .find(|part| part.accesskit_node().label().as_deref() == Some("Year"))
        .expect("a year part");
    let data = years.accesskit_node();
    assert_eq!(data.data().min_numeric_value(), Some(1.0));
}

#[test]
fn the_input_sits_at_the_control_height() {
    let harness = picker();
    let height = harness.get_by_role(Role::DateInput).rect().height();
    let control = armature_egui::foundations::CONTROL_HEIGHT;
    assert!((height - control).abs() < 0.01, "{height} against {control}");
}

#[test]
fn the_button_is_the_tab_stop_after_the_input() {
    let mut harness = picker();
    harness.query_all_by_role(Role::SpinButton).next().unwrap().focus();
    harness.run();
    for _ in 0..3 {
        press(&mut harness, Key::Tab);
    }
    assert!(button(&harness).is_focused());
}

// Opening.

#[test]
fn enter_opens_the_dialog_with_focus_on_today() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    assert_eq!(focused(&harness).as_deref(), Some("18"));
    assert_eq!(heading(&harness), "March 2027");
}

#[test]
fn space_opens_the_dialog_with_focus_on_today() {
    let mut harness = picker();
    open(&mut harness, Key::Space);
    assert_eq!(focused(&harness).as_deref(), Some("18"));
}

#[test]
fn a_click_opens_the_dialog_below_the_input_aligned_to_its_start() {
    let mut harness = picker();
    button(&harness).click();
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("18"));
    let input = harness.get_by_role(Role::DateInput).rect();
    let dialog = harness.get_by_role(Role::Dialog).rect();
    assert!(dialog.top() >= input.bottom(), "{dialog:?} below {input:?}");
    assert!((dialog.left() - input.left()).abs() < 0.5, "{dialog:?} at {input:?}");
}

#[test]
fn focus_goes_to_the_inputs_date_in_its_month() {
    let mut harness = picker();
    fill(&mut harness, "2027-05-09");
    open(&mut harness, Key::Enter);
    assert_eq!(heading(&harness), "May 2027");
    assert_eq!(focused(&harness).as_deref(), Some("9"));
}

#[test]
fn the_dialog_stays_open_across_a_redraw() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    press(&mut harness, Key::ArrowRight);
    harness.run();
    harness.run();
    assert!(is_open(&harness));
    assert_eq!(focused(&harness).as_deref(), Some("19"));
}

// Bounds.

#[test]
fn an_input_date_past_max_opens_the_month_of_max_with_focus_on_max() {
    let mut harness = picker();
    fill(&mut harness, "2027-09-09");
    open(&mut harness, Key::Enter);
    assert_eq!(heading(&harness), "June 2027");
    assert_eq!(focused(&harness).as_deref(), Some("20"));
    let next = harness.get_by_role_and_label(Role::Button, "Next month");
    assert!(next.accesskit_node().is_disabled());
}

#[test]
fn an_input_date_before_min_opens_the_month_of_min_with_focus_on_min() {
    let mut harness = picker();
    fill(&mut harness, "2026-12-01");
    open(&mut harness, Key::Enter);
    assert_eq!(heading(&harness), "March 2027");
    assert_eq!(focused(&harness).as_deref(), Some("5"));
}

#[test]
fn shift_page_down_in_the_dialog_stops_at_max() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    shift(&mut harness, Key::PageDown);
    assert_eq!(heading(&harness), "June 2027");
    assert_eq!(focused(&harness).as_deref(), Some("20"));
}

// Choosing.

fn choose_with(key: Key) {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    press(&mut harness, Key::ArrowRight);
    press(&mut harness, key);
    assert!(!is_open(&harness), "the dialog closes");
    assert_eq!(harness.state().0, "2027-03-19");
    assert_eq!(harness.state().1, 1, "the field reports one change");
    assert!(button(&harness).is_focused());
    assert_eq!(expanded(&harness), Some(false));
    let value = harness.get_by_role(Role::DateInput).accesskit_node().value();
    assert_eq!(value.as_deref(), Some("2027-03-19"));
}

#[test]
fn enter_on_a_day_fills_the_input_closes_the_dialog_and_returns_focus_to_the_button() {
    choose_with(Key::Enter);
}

#[test]
fn space_on_a_day_fills_the_input_closes_the_dialog_and_returns_focus_to_the_button() {
    choose_with(Key::Space);
}

#[test]
fn the_empty_input_is_muted_and_a_chosen_date_is_ink() {
    let mut harness = picker();
    let p = armature_egui::foundations::Theme::default().palette(harness.ctx.theme());
    let parts = |harness: &Harness<'_, Bench>| -> Vec<egui::Color32> {
        harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::epaint::Shape::Text(text)
                    if text.galley.text() == "yyyy" || text.galley.text() == "2027" =>
                {
                    Some(text.fallback_color)
                }
                _ => None,
            })
            .collect()
    };
    assert_eq!(parts(&harness), [p.muted]);
    open(&mut harness, Key::Enter);
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().0, "2027-03-18");
    assert_eq!(parts(&harness), [p.ink]);
}

#[test]
fn a_click_on_a_day_fills_the_input() {
    let mut harness = picker();
    button(&harness).click();
    harness.run();
    day(&harness, 24).click();
    harness.run();
    assert!(!is_open(&harness));
    assert_eq!(harness.state().0, "2027-03-24");
    assert_eq!(harness.state().1, 1);
}

#[test]
fn a_disabled_day_does_nothing() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    press(&mut harness, Key::ArrowUp);
    press(&mut harness, Key::ArrowUp);
    assert_eq!(focused(&harness).as_deref(), Some("4"));
    press(&mut harness, Key::Enter);
    assert!(is_open(&harness));
    assert_eq!(harness.state().0, "");
    assert_eq!(harness.state().1, 0);
}

#[test]
fn page_down_inside_the_dialog_shows_the_next_month_and_a_day_there_can_be_chosen() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    press(&mut harness, Key::PageDown);
    assert_eq!(heading(&harness), "April 2027");
    assert_eq!(focused(&harness).as_deref(), Some("18"));
    assert!(is_open(&harness));
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().0, "2027-04-18");
}

// Closing.

#[test]
fn escape_closes_without_a_change_and_returns_focus_to_the_button() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    press(&mut harness, Key::ArrowRight);
    press(&mut harness, Key::Escape);
    assert!(!is_open(&harness));
    assert!(button(&harness).is_focused());
    assert_eq!(expanded(&harness), Some(false));
    assert_eq!(harness.state(), &(String::new(), 0));
}

#[test]
fn a_click_outside_closes_it() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    harness.get_by_label("Due: .").click();
    harness.run();
    assert!(!is_open(&harness));
    assert_eq!(expanded(&harness), Some(false));
    assert_eq!(harness.state(), &(String::new(), 0));
}

#[test]
fn a_second_click_on_the_button_closes_it() {
    let mut harness = picker();
    button(&harness).click();
    harness.run();
    button(&harness).click();
    harness.run();
    assert!(!is_open(&harness));
}

// Tab.

#[test]
fn tab_and_shift_tab_wrap_inside_the_dialog() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    press(&mut harness, Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("Previous month"));
    press(&mut harness, Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("Next month"));
    press(&mut harness, Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("18"));
    shift(&mut harness, Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("Next month"));
    shift(&mut harness, Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("Previous month"));
    shift(&mut harness, Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("18"));
}

#[test]
fn the_month_buttons_keep_focus_and_the_dialog_open() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    shift(&mut harness, Key::Tab);
    press(&mut harness, Key::Enter);
    assert_eq!(heading(&harness), "April 2027");
    assert_eq!(focused(&harness).as_deref(), Some("Next month"));
    assert!(is_open(&harness));
}

#[test]
fn escape_closes_only_the_dialog() {
    let mut harness = harness().build_ui_state(
        |ui, (due, escapes): &mut Bench| {
            ui.add(DatePicker::new("due", "Due date", due));
            if ui.input(|input| input.key_pressed(Key::Escape)) {
                *escapes += 1;
            }
        },
        (String::new(), 0),
    );
    dates::set_today(&harness.ctx, Date::new(2027, 3, 18));
    harness.run();
    open(&mut harness, Key::Enter);
    press(&mut harness, Key::Escape);
    assert!(!is_open(&harness));
    assert_eq!(harness.state().1, 0, "nothing around the dialog sees the Escape");
}

// Words and messages.

#[test]
fn the_words_the_week_start_the_hint_and_the_error_carry_through() {
    let mut words = armature_egui::organisms::CalendarWords::ENGLISH;
    words.months[2] = "Mars";
    let mut harness = harness().build_ui_state(
        move |ui, (due, _): &mut Bench| {
            let picker = DatePicker::new("due", "Échéance", due)
                .choose_label("Choisir une date")
                .words(words)
                .week_starts_on(armature_egui::dates::Weekday::Monday)
                .hint("AAAA-MM-JJ")
                .error(Some("Date requise."));
            ui.add(picker);
        },
        (String::new(), 0),
    );
    dates::set_today(&harness.ctx, Date::new(2027, 3, 18));
    harness.run();
    let input = harness.get_by_role(Role::DateInput);
    let node = input.accesskit_node();
    assert_eq!(node.description().as_deref(), Some("AAAA-MM-JJ Date requise."));
    assert_eq!(node.data().invalid(), Some(egui::accesskit::Invalid::True));
    harness.get_by_role_and_label(Role::Button, "Choisir une date").click();
    harness.run();
    harness.get_by_role_and_label(Role::Dialog, "Choisir une date");
    assert_eq!(heading(&harness), "Mars 2027");
    let first = harness.query_all_by_role(Role::ColumnHeader).next().unwrap();
    assert_eq!(first.accesskit_node().label().as_deref(), Some("Monday"));
}

#[test]
fn the_dialog_sits_space_1_below_the_input_and_casts_the_overlay_shadow() {
    use armature_egui::foundations::{self, Theme};
    use egui::epaint::Shape;
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    let p = Theme::default().palette(harness.ctx.theme());
    let input = harness.get_by_role_and_label(Role::DateInput, "Due date").rect();
    let shadow = harness
        .output()
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            Shape::Vec(shapes) => shapes.clone(),
            shape => vec![shape.clone()],
        })
        .find_map(|shape| match shape {
            Shape::Rect(rect) if rect.blur_width > 0.0 && rect.fill == p.shadow => Some(rect),
            _ => None,
        })
        .expect("a shadow");
    assert!((shadow.blur_width - foundations::SPACE_3).abs() < 0.01, "{shadow:?}");
    // The panel is space-1 below the input, and its shadow space-1 below it.
    let panel_top = input.bottom() + foundations::SPACE_1;
    assert!((shadow.rect.top() - panel_top - foundations::SPACE_1).abs() < 0.5, "{shadow:?}");
    assert!((shadow.rect.left() - input.left()).abs() < 0.5, "none across: {shadow:?}");
}

#[test]
fn every_node_of_an_open_date_picker_has_a_place_on_screen() {
    let mut harness = picker();
    open(&mut harness, Key::Enter);
    let found = placeless::placeless(&harness);
    assert!(found.is_empty(), "nodes without a place on screen:\n{}", found.join("\n"));
}
