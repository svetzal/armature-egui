//! The switch field, observed through the accessibility tree.

mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::molecules::SwitchField;
use egui::Key;
use egui::accesskit::{Invalid, Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// What the switch harness keeps: the switch, the disabled one, and the
/// changes reported.
type Settings = (bool, bool, usize);

/// "Before", the switch "Email me updates", a disabled "Locked setting" and
/// "After".
fn switches(error: Option<&'static str>) -> Harness<'static, Settings> {
    harness().build_ui_state(
        move |ui, (updates, locked, changes): &mut Settings| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let field = SwitchField::new("Email me updates", updates)
                .hint("Applies at once.")
                .error(error);
            if ui.add(field).changed() {
                *changes += 1;
            }
            ui.add_enabled_ui(false, |ui| ui.add(SwitchField::new("Locked setting", locked)));
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        (false, true, 0),
    )
}

#[test]
fn the_switch_is_named_by_its_label_and_described_by_its_hint() {
    let harness = switches(None);
    let switch = harness.get_by_role_and_label(Role::Switch, "Email me updates");
    let node = switch.accesskit_node();
    assert_eq!(node.toggled(), Some(Toggled::False));
    assert_eq!(node.description().as_deref(), Some("Applies at once."));
    assert_eq!(node.data().invalid(), None);
    assert!(switch.rect().height() >= 24.0, "the row meets the target size");
}

#[test]
fn an_error_describes_the_switch_and_makes_it_invalid() {
    let harness = switches(Some("Choose whether to get updates."));
    let node = harness.get_by_role_and_label(Role::Switch, "Email me updates").accesskit_node();
    assert_eq!(
        node.description().as_deref(),
        Some("Applies at once. Choose whether to get updates.")
    );
    assert_eq!(node.data().invalid(), Some(Invalid::True));
}

#[test]
fn a_click_on_the_label_turns_the_switch_on_and_off_and_its_name_stays() {
    let mut harness = switches(None);
    harness.get_by_label("Email me updates").click();
    harness.run();
    let switch = harness.get_by_role_and_label(Role::Switch, "Email me updates");
    assert_eq!(switch.accesskit_node().toggled(), Some(Toggled::True));
    harness.get_by_label("Email me updates").click();
    harness.run();
    assert!(!harness.state().0);
    assert_eq!(harness.state().2, 2, "each turn is a change the application applies");
}

#[test]
fn space_turns_the_switch_and_enter_does_not() {
    let mut harness = switches(None);
    harness.get_by_label("Email me updates").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(!harness.state().0, "Enter does nothing, as on the native checkbox");
    harness.key_press(Key::Space);
    harness.run();
    assert!(harness.state().0);
    harness.key_press(Key::Space);
    harness.run();
    assert!(!harness.state().0);
}

#[test]
fn the_switch_is_one_tab_stop_and_a_disabled_one_is_none() {
    let mut harness = switches(None);
    harness.get_by_label("Before").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_role_and_label(Role::Switch, "Email me updates").is_focused());
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("After").is_focused(), "Tab passes the disabled switch");
}

#[test]
fn a_disabled_switch_is_reported_disabled_and_ignores_clicks() {
    let mut harness = switches(None);
    let locked = harness.get_by_role_and_label(Role::Switch, "Locked setting");
    assert!(locked.accesskit_node().is_disabled());
    assert_eq!(locked.accesskit_node().toggled(), Some(Toggled::True));
    locked.click();
    harness.run();
    assert!(harness.state().1, "the disabled switch stays on");
}
