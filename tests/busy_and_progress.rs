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

/// How long egui is asked to wait before drawing again, after the third
/// pass of a context that draws `draw` alone: by then nothing is settling.
fn repaint_wait(mut draw: impl FnMut(&mut egui::Ui)) -> std::time::Duration {
    let ctx = egui::Context::default();
    let mut wait = std::time::Duration::MAX;
    for _ in 0..3 {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| draw(ui));
        output.textures_delta.clear();
        wait = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
    }
    wait
}

#[test]
fn a_turning_spinner_asks_for_frames_at_the_rate_its_ring_moves() {
    let wait = repaint_wait(|ui| {
        ui.add(Spinner::new());
    });
    let seconds = wait.as_secs_f64();
    assert!(seconds > 1.0 / 30.0, "not every frame the display offers: {seconds}");
    assert!(seconds <= 0.1, "often enough to turn smoothly: {seconds}");
}

#[test]
fn a_sweeping_bar_asks_for_frames_sooner_than_a_spinner() {
    let spinner = repaint_wait(|ui| {
        ui.add(Spinner::new());
    });
    let bar = repaint_wait(|ui| {
        ui.add(Progress::new("Importing"));
    });
    let fastest = std::time::Duration::from_secs_f64(1.0 / 60.0);
    assert!(bar >= fastest, "no more than 60 frames a second: {bar:?}");
    assert!(bar < spinner, "the bar's segment travels faster than the ring");
}

#[test]
fn an_animation_out_of_sight_asks_for_no_frames() {
    let wait = repaint_wait(|ui| {
        let far = egui::Rect::from_min_size(egui::pos2(-500.0, -500.0), egui::vec2(1.0, 1.0));
        ui.set_clip_rect(far);
        ui.add(Spinner::new());
        ui.add(Progress::new("Importing"));
    });
    assert_eq!(wait, std::time::Duration::MAX);
}

#[test]
fn a_still_animation_asks_for_no_frames() {
    let wait = repaint_wait(|ui| {
        ui.style_mut().animation_time = 0.0;
        ui.add(Spinner::new());
        ui.add(Button::new("Export records").busy(true));
        ui.add(Progress::new("Importing"));
    });
    assert_eq!(wait, std::time::Duration::MAX);
}

#[test]
fn a_long_label_wraps_before_the_value_words() {
    let label = "Uploading quarterly-report-with-every-appendix-and-the-signed-agreement.pdf";
    let harness = harness().build_ui(move |ui| {
        ui.set_width(240.0);
        ui.add(Progress::new(label).value(1.0, 4.0));
    });
    let bar = harness.get_by_role_and_label(Role::ProgressIndicator, label);
    assert_eq!(bar.rect().width(), 240.0, "no wider than its container");
    assert!(bar.rect().height() >= 19.5 * 2.0 + 16.0, "the label takes more than a line");
    let text = harness.output().shapes.iter().find_map(|clipped| match &clipped.shape {
        egui::epaint::Shape::Text(text) if text.galley.text() == "25%" => {
            Some(text.visual_bounding_rect())
        }
        _ => None,
    });
    let value = text.expect("the value words are drawn");
    assert!(value.right() <= bar.rect().right() + 0.5, "the value stays at the end");
}
