//! The radio group, observed through the accessibility tree.

mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::molecules::{RadioGroup, RadioOption};
use egui::accesskit::{Invalid, Role, Toggled};
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

const DELIVERY: [RadioOption<'static>; 4] = [
    RadioOption::new("Standard"),
    RadioOption::new("Express"),
    RadioOption::disabled("Collect in store"),
    RadioOption::new("Overnight"),
];

/// What the radio harness keeps: the checked radio and the changes reported.
type Choice = (Option<usize>, usize);

/// "Before", the group "Delivery" with `checked`, and "After".
fn delivery(checked: Option<usize>, error: Option<&'static str>) -> Harness<'static, Choice> {
    harness().build_ui_state(
        move |ui, (checked, changes): &mut Choice| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let group = RadioGroup::new("Delivery", &DELIVERY, checked)
                .hint("Express arrives the next working day.")
                .error(error);
            if ui.add(group).changed() {
                *changes += 1;
            }
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        (checked, 0),
    )
}

fn press(harness: &mut Harness<'_, Choice>, key: Key) {
    harness.key_press(key);
    harness.run();
}

fn radio<'h>(harness: &'h Harness<'_, Choice>, label: &'h str) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::RadioButton, label)
}

#[test]
fn the_group_is_named_by_its_legend_and_described_by_its_hint() {
    let harness = delivery(Some(0), None);
    let group = harness.get_by_role(Role::RadioGroup);
    let node = group.accesskit_node();
    assert_eq!(node.label().as_deref(), Some("Delivery"));
    assert_eq!(node.description().as_deref(), Some("Express arrives the next working day."));
    assert_eq!(radio(&harness, "Standard").accesskit_node().toggled(), Some(Toggled::True));
    assert_eq!(radio(&harness, "Express").accesskit_node().toggled(), Some(Toggled::False));
    assert!(radio(&harness, "Collect in store").accesskit_node().is_disabled());
    for label in ["Standard", "Express", "Collect in store", "Overnight"] {
        assert!(radio(&harness, label).rect().height() >= 24.0, "{label} meets the target");
    }
}

#[test]
fn an_error_describes_the_group_and_makes_every_radio_invalid() {
    let harness = delivery(None, Some("Choose a delivery."));
    let group = harness.get_by_role(Role::RadioGroup).accesskit_node();
    assert_eq!(
        group.description().as_deref(),
        Some("Express arrives the next working day. Choose a delivery.")
    );
    for label in ["Standard", "Express", "Overnight"] {
        assert_eq!(radio(&harness, label).accesskit_node().data().invalid(), Some(Invalid::True));
    }
}

#[test]
fn the_group_is_one_tab_stop_on_the_checked_radio() {
    let mut harness = delivery(Some(1), None);
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    assert!(radio(&harness, "Express").is_focused());
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused());
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert!(radio(&harness, "Express").is_focused(), "Shift+Tab comes back to the checked");
}

#[test]
fn with_none_checked_tab_lands_on_the_first_radio_and_shift_tab_on_the_last() {
    let mut harness = delivery(None, None);
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    assert!(radio(&harness, "Standard").is_focused());
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused(), "the group is one Tab stop");
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert!(radio(&harness, "Overnight").is_focused());
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Before").is_focused());
    assert_eq!(harness.state().0, None, "moving the focus checks nothing");
}

#[test]
fn down_and_right_check_the_next_radio_skip_the_disabled_one_and_wrap() {
    let mut harness = delivery(Some(0), None);
    radio(&harness, "Standard").focus();
    harness.run();
    press(&mut harness, Key::ArrowDown);
    assert_eq!(harness.state().0, Some(1));
    assert!(radio(&harness, "Express").is_focused());
    press(&mut harness, Key::ArrowRight);
    assert_eq!(harness.state().0, Some(3), "Collect in store is disabled and skipped");
    assert!(radio(&harness, "Overnight").is_focused());
    press(&mut harness, Key::ArrowDown);
    assert_eq!(harness.state().0, Some(0), "the last wraps to the first");
    assert_eq!(harness.state().1, 3, "each move is a change");
}

#[test]
fn up_and_left_check_the_previous_radio_and_wrap() {
    let mut harness = delivery(Some(0), None);
    radio(&harness, "Standard").focus();
    harness.run();
    press(&mut harness, Key::ArrowUp);
    assert_eq!(harness.state().0, Some(3), "the first wraps to the last");
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(harness.state().0, Some(1), "Collect in store is skipped");
    assert!(radio(&harness, "Express").is_focused());
}

#[test]
fn space_checks_the_focused_radio_when_none_is_checked_and_enter_does_not() {
    let mut harness = delivery(None, None);
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().0, None, "Enter submits a form; it does not check");
    press(&mut harness, Key::Space);
    assert_eq!(harness.state().0, Some(0));
    assert_eq!(radio(&harness, "Standard").accesskit_node().toggled(), Some(Toggled::True));
}

#[test]
fn a_click_on_a_label_checks_its_radio_and_a_disabled_radio_takes_no_click() {
    let mut harness = delivery(Some(0), None);
    harness.get_by_label("Overnight").click();
    harness.run();
    assert_eq!(harness.state().0, Some(3));
    assert!(radio(&harness, "Overnight").is_focused());
    harness.get_by_label("Collect in store").click();
    harness.run();
    assert_eq!(harness.state().0, Some(3));
    harness.get_by_label("Overnight").click();
    harness.run();
    assert_eq!(harness.state().1, 1, "checking the checked radio is no change");
}

#[test]
fn a_disabled_group_disables_every_radio() {
    let harness = harness().build_ui(|ui| {
        let mut checked = Some(0);
        ui.add_enabled_ui(false, |ui| ui.add(RadioGroup::new("Delivery", &DELIVERY, &mut checked)));
    });
    for label in ["Standard", "Express", "Collect in store", "Overnight"] {
        assert!(
            harness
                .get_by_role_and_label(Role::RadioButton, label)
                .accesskit_node()
                .is_disabled()
        );
    }
}
