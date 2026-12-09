//! Armature's trace, as its contract section "Trace" sets it: the APG
//! Disclosure twice over, on an ordered list of steps.

#[path = "support/placeless.rs"]
mod placeless;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations::{self, Palette};
use armature_egui::molecules::{StepState, Trace};
use egui::accesskit::{Live, Role};
use egui::epaint::Shape;
use egui::{Color32, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// The application: whether the trace and each step with details are
/// open, and the second step's state.
struct Bench {
    open: bool,
    steps: [bool; 2],
    second: StepState,
    title: String,
    palette: Option<Palette>,
}

/// "Before", a trace of three steps in a panel 600 wide, then "After":
/// "Searched the invoices" with details, then the second step with
/// details, then "Draft the reply" without.
fn bench(open: bool) -> Harness<'static, Bench> {
    let mut harness = harness().with_size(egui::vec2(616.0, 600.0)).build_ui_state(
        |ui, bench: &mut Bench| {
            bench.palette = Some(foundations::palette(ui));
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let [first, second] = &mut bench.steps;
            let (state, title) = (bench.second, bench.title.as_str());
            let _ =
                Trace::new("trace", "Worked through 3 steps").show(ui, &mut bench.open, |steps| {
                    steps.step_with_details(
                        "Searched the invoices",
                        StepState::Done,
                        first,
                        "Found 14 invoices; 2 are unpaid.",
                    );
                    steps.step_with_details(title, state, second, "The bank feed did not answer.");
                    steps.step("Draft the reply", StepState::Running);
                });
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        Bench {
            open,
            steps: [false, false],
            second: StepState::Error,
            title: "Checked the bank feed".to_owned(),
            palette: None,
        },
    );
    harness.run();
    harness
}

fn expanded(harness: &Harness<'_, Bench>, words: &str) -> bool {
    harness
        .get_by_role_and_label(Role::Button, words)
        .accesskit_node()
        .data()
        .is_expanded()
        == Some(true)
}

fn focused(harness: &Harness<'_, Bench>) -> String {
    harness
        .query_all(egui_kittest::kittest::by())
        .find(egui_kittest::Node::is_focused)
        .and_then(|node| node.accesskit_node().label())
        .unwrap_or_default()
}

fn colour(harness: &Harness<'_, Bench>, words: &str) -> Option<Color32> {
    harness.output().shapes.iter().find_map(|clipped| match &clipped.shape {
        Shape::Text(text) if text.galley.text() == words => {
            Some(text.galley.job.sections[0].format.color)
        }
        _ => None,
    })
}

#[test]
fn the_trace_is_collapsed_and_its_steps_take_no_space() {
    let harness = bench(false);
    let button = harness.get_by_role_and_label(Role::Button, "Worked through 3 steps");
    assert_eq!(button.accesskit_node().data().is_expanded(), Some(false));
    assert!(harness.query_by_role(Role::List).is_none(), "hidden steps need not exist");
    let after = harness.get_by_label("After").rect();
    assert!(after.top() - button.rect().bottom() < foundations::SPACE_3);
}

#[test]
fn enter_and_space_show_and_hide_the_steps_and_the_focus_stays() {
    let mut harness = bench(false);
    harness.get_by_role_and_label(Role::Button, "Worked through 3 steps").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(harness.state().open, "the application's state changes");
    assert!(expanded(&harness, "Worked through 3 steps"));
    let list = harness.get_by_role(Role::List).accesskit_node().id();
    let button = harness.get_by_role_and_label(Role::Button, "Worked through 3 steps");
    let controls: Vec<_> = button.accesskit_node().controls().map(|node| node.id()).collect();
    assert_eq!(controls, [list], "the button controls the steps");
    assert_eq!(focused(&harness), "Worked through 3 steps");
    harness.key_press(Key::Space);
    harness.run();
    assert!(!harness.state().open);
    assert_eq!(focused(&harness), "Worked through 3 steps");
}

#[test]
fn the_steps_are_list_items_in_order_each_reading_its_title_then_its_state() {
    let harness = bench(true);
    let items: Vec<Vec<String>> = harness
        .get_by_role(Role::List)
        .get_all_by_role(Role::ListItem)
        .map(|item| {
            item.query_all(egui_kittest::kittest::by())
                .filter(|node| {
                    matches!(
                        node.accesskit_node().role(),
                        Role::Button | Role::Label | Role::Status
                    )
                })
                .map(|node| {
                    let node = node.accesskit_node();
                    format!(
                        "{:?} {}",
                        node.role(),
                        node.label().or(node.value()).unwrap_or_default()
                    )
                })
                .collect()
        })
        .collect();
    assert_eq!(
        items,
        [
            vec!["Button Searched the invoices", "Label Done"],
            vec!["Button Checked the bank feed", "Label Failed"],
            vec!["Label Draft the reply", "Status Running"],
        ]
    );
}

#[test]
fn a_running_steps_words_are_a_polite_status() {
    let harness = bench(true);
    let running = harness.get_by_role_and_label(Role::Status, "Running");
    assert_eq!(running.accesskit_node().live(), Live::Polite);
    assert_eq!(harness.query_all_by_role(Role::Status).count(), 1, "only the running step");
}

#[test]
fn the_state_words_are_muted_and_a_failed_steps_are_error_emphasis() {
    let harness = bench(true);
    let p = harness.state().palette.expect("drawn");
    assert_eq!(colour(&harness, "Done"), Some(p.muted));
    assert_eq!(colour(&harness, "Running"), Some(p.muted));
    assert_eq!(colour(&harness, "Failed"), Some(p.error_emphasis));
}

#[test]
fn a_step_with_details_is_a_disclosure_and_its_details_are_small_ink_words() {
    let mut harness = bench(true);
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, "Searched the invoices")
            .accesskit_node()
            .data()
            .is_expanded(),
        Some(false)
    );
    assert!(harness.query_by_label("Found 14 invoices; 2 are unpaid.").is_none());
    harness.get_by_role_and_label(Role::Button, "Searched the invoices").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().steps, [true, false], "only that step opens");
    let p = harness.state().palette.expect("drawn");
    assert_eq!(colour(&harness, "Found 14 invoices; 2 are unpaid."), Some(p.ink));
    let details = harness.get_by_label("Found 14 invoices; 2 are unpaid.").rect();
    let title = harness.get_by_role_and_label(Role::Button, "Searched the invoices").rect();
    assert_eq!(details.top(), title.bottom(), "below its row");
    assert_eq!(details.left(), title.left() + 30.0, "indented to the step's words");
    assert_eq!(details.height(), foundations::TEXT_SMALL * foundations::LINE_HEIGHT);
}

#[test]
fn tab_reaches_the_trace_then_each_step_button() {
    let mut harness = bench(true);
    harness.get_by_label("Before").focus();
    harness.run();
    let mut order = Vec::new();
    for _ in 0..4 {
        harness.key_press(Key::Tab);
        harness.run();
        order.push(focused(&harness));
    }
    assert_eq!(
        order,
        [
            "Worked through 3 steps",
            "Searched the invoices",
            "Checked the bank feed",
            "After"
        ],
        "a step without details is not a Tab stop"
    );
}

#[test]
fn tab_goes_into_an_open_steps_details_and_the_trace_keeps_its_place() {
    let mut harness = bench(true);
    harness.state_mut().steps = [true, false];
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Searched the invoices").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert_eq!(focused(&harness), "Checked the bank feed", "the details hold no control");
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(harness.state().steps, [true, true], "the application's state");
    assert!(harness.state().open, "opening a step leaves the trace open");
}

#[test]
fn steps_are_indented_to_the_traces_words_with_the_state_at_the_inline_end() {
    let harness = bench(true);
    let trace = harness.get_by_role_and_label(Role::Button, "Worked through 3 steps").rect();
    let list = harness.get_by_role(Role::List).rect();
    assert_eq!(list.left(), trace.left() + 30.0, "indented to the trace's words");
    assert_eq!(list.top(), trace.bottom());
    let step = harness.get_by_role_and_label(Role::Button, "Searched the invoices").rect();
    let done = harness.get_by_role_and_label(Role::Label, "Done").rect();
    assert!(step.height() >= foundations::TARGET_SIZE);
    assert_eq!(done.right(), list.right(), "the state at the inline end");
    assert_eq!(done.left() - step.right(), foundations::SPACE_2);
    assert!((done.center().y - step.center().y).abs() < 0.5);
    let plain = harness.get_by_role_and_label(Role::Label, "Draft the reply").rect();
    assert_eq!(plain.left(), step.left(), "lined up with the buttoned titles");
    assert!(plain.height() >= foundations::TARGET_SIZE);
}

#[test]
fn a_step_that_starts_or_finishes_says_so_and_a_long_title_wraps() {
    let mut harness = bench(true);
    harness.state_mut().second = StepState::Running;
    harness.state_mut().title = "x".repeat(300);
    harness.run();
    assert_eq!(harness.query_all_by_role(Role::Status).count(), 2);
    let list = harness.get_by_role(Role::List).rect();
    let long = harness.get_by_role_and_label(Role::Button, &"x".repeat(300)).rect();
    assert!(long.right() <= list.right() && long.height() > 2.0 * 19.5, "it wraps anywhere");
    harness.state_mut().second = StepState::Done;
    harness.run();
    assert_eq!(harness.query_all_by_role(Role::Status).count(), 1);
}

#[test]
fn the_state_words_are_parameters() {
    let mut harness = harness().build_ui(|ui| {
        let mut open = true;
        let _ = Trace::new("words", "Étapes")
            .running_label("En cours")
            .done_label("Fait")
            .failed_label("Échec")
            .show(ui, &mut open, |steps| {
                steps.step("Lire", StepState::Running);
                steps.step("Chercher", StepState::Done);
                steps.step("Vérifier", StepState::Error);
            });
    });
    harness.run();
    assert!(harness.query_by_role_and_label(Role::Status, "En cours").is_some());
    assert!(harness.query_by_label("Fait").is_some());
    assert!(harness.query_by_label("Échec").is_some());
}

#[test]
fn every_node_of_an_open_trace_has_a_place_on_screen() {
    let mut harness = bench(true);
    harness.state_mut().steps = [true, true];
    harness.run();
    let found = placeless::placeless(&harness);
    assert!(found.is_empty(), "nodes without a place on screen:\n{}", found.join("\n"));
}
