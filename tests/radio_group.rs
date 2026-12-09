//! The radio group, observed through the accessibility tree.

#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::molecules::{RadioGroup, RadioLayout, RadioOption};
use egui::accesskit::{Invalid, Role, Toggled};
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use keys::press;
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
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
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
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(radio(&harness, "Overnight").is_focused());
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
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

const PLANS: [RadioOption<'static>; 3] = [
    RadioOption::new("Starter").description("One site and email support."),
    RadioOption::new("Team").description("Five sites, shared logins and phone support."),
    RadioOption::disabled("Enterprise").description("Talk to us first; it needs a contract."),
];

/// "Before", the cards group "Plan" with Starter checked, and "After", in a
/// window `width` wide.
fn plans(width: f32) -> Harness<'static, Choice> {
    let mut harness = harness().with_size(egui::vec2(width, 600.0)).build_ui_state(
        |ui, (checked, changes): &mut Choice| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let group = RadioGroup::new("Plan", &PLANS, checked).layout(RadioLayout::Cards);
            if ui.add(group).changed() {
                *changes += 1;
            }
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        (Some(0), 0),
    );
    harness.run();
    harness
}

/// The filled, bordered rects drawn, as their rect, fill and border.
fn surfaces(harness: &Harness<'_, Choice>) -> Vec<(egui::Rect, egui::Color32, egui::Color32)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.stroke.width > 0.0 => {
                Some((rect.rect, rect.fill, rect.stroke.color))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn a_description_describes_its_radio_under_its_label() {
    let reminders = [
        RadioOption::new("A day before").description("Sent at 9:00 the day before."),
        RadioOption::new("An hour before"),
    ];
    let mut harness = harness().build_ui_state(
        move |ui, checked: &mut Option<usize>| {
            ui.add(RadioGroup::new("Reminders", &reminders, checked));
        },
        Some(0),
    );
    harness.run();
    let day = harness.get_by_role_and_label(Role::RadioButton, "A day before");
    let node = day.accesskit_node();
    assert_eq!(node.description().as_deref(), Some("Sent at 9:00 the day before."));
    let hour = harness.get_by_role_and_label(Role::RadioButton, "An hour before");
    assert_eq!(hour.accesskit_node().description(), None);
    assert!(day.rect().height() >= 21.0 + 18.0 - 0.5, "the description is under the label");
    let drawn = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == "Sent at 9:00 the day before." => {
                Some(text.clone())
            }
            _ => None,
        })
        .expect("the description is drawn");
    let format = &drawn.galley.job.sections[0].format;
    assert_eq!(format.font_id.size, armature_egui::foundations::TEXT_SMALL);
    let p = armature_egui::foundations::Theme::default().palette(harness.ctx.theme());
    assert_eq!(format.color, p.muted);
}

#[test]
fn cards_fill_the_row_in_equal_columns_and_stack_when_narrow() {
    let wide = plans(800.0);
    let starter = wide.get_by_role_and_label(Role::RadioButton, "Starter").rect();
    let team = wide.get_by_role_and_label(Role::RadioButton, "Team").rect();
    let enterprise = wide.get_by_role_and_label(Role::RadioButton, "Enterprise").rect();
    assert!((starter.width() - team.width()).abs() < 0.5);
    assert!((team.width() - enterprise.width()).abs() < 0.5);
    assert!((starter.top() - enterprise.top()).abs() < 0.5, "one row");
    assert!((team.left() - starter.right() - 8.0).abs() < 0.5, "space-2 apart");
    assert!(
        (starter.height() - team.height()).abs() < 0.01,
        "cards in a row are as tall as the tallest"
    );
    let narrow = plans(300.0);
    let starter = narrow.get_by_role_and_label(Role::RadioButton, "Starter").rect();
    let team = narrow.get_by_role_and_label(Role::RadioButton, "Team").rect();
    assert!((starter.left() - team.left()).abs() < 0.5, "one per row");
    assert!((team.top() - starter.bottom() - 8.0).abs() < 0.5, "space-2 apart");
}

#[test]
fn a_click_anywhere_on_a_card_checks_its_radio() {
    let mut harness = plans(800.0);
    let card = harness.get_by_role_and_label(Role::RadioButton, "Team").rect();
    harness.hover_at(card.right_bottom() - egui::vec2(4.0, 4.0));
    harness.run();
    harness.drag_at(card.right_bottom() - egui::vec2(4.0, 4.0));
    harness.drop_at(card.right_bottom() - egui::vec2(4.0, 4.0));
    harness.run();
    assert_eq!(harness.state().0, Some(1));
    assert_eq!(harness.state().1, 1);
    harness.get_by_role_and_label(Role::RadioButton, "Enterprise").click();
    harness.run();
    assert_eq!(harness.state().0, Some(1), "a disabled card takes no click");
}

#[test]
fn cards_have_the_same_keys() {
    let mut harness = plans(800.0);
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::RadioButton, "Starter").is_focused());
    press(&mut harness, Key::ArrowRight);
    assert_eq!(harness.state().0, Some(1));
    press(&mut harness, Key::ArrowRight);
    assert_eq!(harness.state().0, Some(0), "wraps, skipping the disabled card");
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused());
}

#[test]
fn a_checked_card_is_the_selected_surface_in_the_selected_cue_border() {
    let harness = plans(800.0);
    let p = armature_egui::foundations::Theme::default().palette(harness.ctx.theme());
    let starter = harness.get_by_role_and_label(Role::RadioButton, "Starter").rect();
    let team = harness.get_by_role_and_label(Role::RadioButton, "Team").rect();
    let found = surfaces(&harness);
    assert!(found.contains(&(starter, p.selected, p.selected_cue)), "{found:?}");
    assert!(found.contains(&(team, p.paper, p.line)), "{found:?}");
}

#[test]
fn the_focus_ring_goes_around_the_focused_card() {
    let mut harness = plans(800.0);
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    let p = armature_egui::foundations::Theme::default().palette(harness.ctx.theme());
    let card = harness.get_by_role_and_label(Role::RadioButton, "Starter").rect();
    let ring = card.expand(armature_egui::foundations::FOCUS_OFFSET);
    let found = harness.output().shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Rect(rect)
            if rect.rect == ring && rect.stroke.color == p.focus)
    });
    assert!(found, "a focus ring around {card:?}");
}
