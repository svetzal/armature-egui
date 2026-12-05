//! The spinner, the busy button and progress, observed through the
//! accessibility tree.

mod support;

use armature_egui::atoms::{self, Button, ButtonVariant, Progress, Spinner};
use egui::Key;
use egui::accesskit::{Action, Live, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

#[test]
fn a_spinner_is_a_polite_status_named_loading_that_takes_no_focus() {
    let mut harness = harness().build_ui(|ui| {
        atoms::button(ui, "Before", ButtonVariant::Secondary);
        ui.add(Spinner::new());
        ui.add(Spinner::new().label("Loading records").show_label());
        atoms::button(ui, "After", ButtonVariant::Secondary);
    });
    let spinner = harness.get_by_role_and_label(Role::Status, "Loading");
    assert_eq!(spinner.accesskit_node().live(), Live::Polite);
    assert_eq!(spinner.rect().width(), 16.0, "the ring is the icon size");
    let shown = harness.get_by_role_and_label(Role::Status, "Loading records");
    assert!(shown.rect().width() > 16.0 + 6.0, "the words show beside the ring");
    harness.get_by_label("Before").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("After").is_focused(), "Tab passes the spinners");
}

/// What the busy harness keeps: busy, and the clicks reported.
type Export = (bool, usize);

/// "Export records", busy while the state says so, before "After".
fn export(busy: bool) -> Harness<'static, Export> {
    harness().build_ui_state(
        |ui, (busy, clicks): &mut Export| {
            if ui.add(Button::new("Export records").busy(*busy)).clicked() {
                *clicks += 1;
            }
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        (busy, 0),
    )
}

#[test]
fn a_busy_button_keeps_its_name_and_size_and_is_reported_busy_and_disabled() {
    let idle = export(false);
    let size = idle.get_by_label("Export records").rect().size();
    assert!(!idle.get_by_label("Export records").accesskit_node().is_busy());
    let busy = export(true);
    let button = busy.get_by_role_and_label(Role::Button, "Export records");
    assert!(button.accesskit_node().is_busy());
    assert!(button.accesskit_node().is_disabled());
    assert_eq!(button.rect().size(), size, "the button keeps its width and height");
}

#[test]
fn a_busy_button_ignores_clicks_enter_and_space_and_keeps_the_focus() {
    let mut harness = export(false);
    harness.get_by_label("Export records").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().1, 1, "the idle button starts the action");
    harness.state_mut().0 = true;
    harness.run();
    assert!(harness.get_by_label("Export records").is_focused(), "focus stays through busy");
    for key in [Key::Enter, Key::Space] {
        harness.key_press(key);
        harness.run();
    }
    harness.get_by_label("Export records").click();
    harness.run();
    assert_eq!(harness.state().1, 1, "the busy button does nothing");
    harness.state_mut().0 = false;
    harness.run();
    assert!(harness.get_by_label("Export records").is_focused(), "focus stays after busy");
}

#[test]
fn a_busy_button_stays_a_tab_stop() {
    let mut harness = harness().build_ui(|ui| {
        atoms::button(ui, "Before", ButtonVariant::Secondary);
        ui.add(Button::new("Export records").busy(true));
    });
    harness.get_by_label("Before").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Export records").is_focused());
}

#[test]
fn determinate_progress_reports_its_value_range_and_percentage_words() {
    let harness = harness().build_ui(|ui| {
        ui.add(Progress::new("Import").value(1.0, 4.0));
    });
    let bar = harness.get_by_role_and_label(Role::ProgressIndicator, "Import");
    let node = bar.accesskit_node();
    assert_eq!(node.numeric_value(), Some(1.0));
    assert_eq!(node.min_numeric_value(), Some(0.0));
    assert_eq!(node.max_numeric_value(), Some(4.0));
    assert_eq!(node.value().as_deref(), Some("25%"));
    assert!(!node.data().supports_action(Action::Focus), "progress takes no focus");
    assert_eq!(node.live(), Live::Off, "progress is not a live region");
}

#[test]
fn progress_takes_the_applications_value_words() {
    let harness = harness().build_ui(|ui| {
        ui.add(Progress::new("Storage").value(3.2, 8.0).value_label("3.2 of 8 GB"));
    });
    let bar = harness.get_by_role_and_label(Role::ProgressIndicator, "Storage");
    assert_eq!(bar.accesskit_node().value().as_deref(), Some("3.2 of 8 GB"));
}

#[test]
fn indeterminate_progress_reports_no_value() {
    let harness = harness().build_ui(|ui| {
        ui.add(Progress::new("Preparing export"));
    });
    let node = harness
        .get_by_role_and_label(Role::ProgressIndicator, "Preparing export")
        .accesskit_node();
    assert_eq!(node.numeric_value(), None);
    assert_eq!(node.value(), None);
}

#[test]
fn progress_spans_its_container_with_the_label_row_above_an_8_point_bar() {
    let harness = harness().build_ui(|ui| {
        ui.add(Progress::new("Import").value(2.0, 4.0));
    });
    let bar = harness.get_by_role_and_label(Role::ProgressIndicator, "Import");
    assert_eq!(bar.rect().width(), 800.0 - 16.0, "the full width of the panel");
    assert_eq!(bar.rect().height(), 19.5 + 8.0 + 8.0, "label row, gap and bar");
}
