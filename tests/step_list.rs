//! Armature's step list, as its contract section "Step list" sets it.

#[path = "support/focus.rs"]
mod focus;
#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::atoms::{self, ButtonVariant, Timestamp};
use armature_egui::foundations::{self, Palette};
use armature_egui::molecules::{StepList, StepListState, StepListWords, StepState, Trace};
use egui::accesskit::{AriaCurrent, Live, Role};
use egui::epaint::{Shape, TextShape};
use egui::{Color32, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{AccessKitNode, NodeT, Queryable};
use std::time::{Duration, SystemTime};

/// The catalogue's numbered launch, at the stage where the third stage
/// failed, and its flow a person moves through, between "Before" and
/// "After".
fn catalogue() -> Harness<'static, Option<Palette>> {
    let mut harness = support::harness().build_ui_state(
        |ui, palette: &mut Option<Palette>| {
            *palette = Some(foundations::palette(ui));
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            StepList::new("launch", "Launch stages").numbered(true).show(ui, |steps| {
                steps.step_with_detail("Copy the system", StepListState::Done, |ui| {
                    let at = SystemTime::UNIX_EPOCH + Duration::from_secs(1_790_431_509);
                    ui.add(Timestamp::new(at).label("Finished"));
                });
                steps.step_with_detail("Start the agent", StepListState::Running, |ui| {
                    ui.label("Waiting for its first report.");
                });
                steps.step_with_detail("Check the address", StepListState::Error, |ui| {
                    ui.label("The address did not answer within 30 seconds.");
                });
                steps.step("Open to visitors", StepListState::Waiting);
            });
            StepList::new("signup", "Getting a number").show(ui, |steps| {
                steps.step("Choose an area", StepListState::Done);
                steps.step("Pick a number", StepListState::Current);
                steps.step("Confirm", StepListState::Waiting);
            });
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        None,
    );
    harness.run();
    harness
}

/// The nodes inside `node`, in reading order, as their role and words.
fn read(node: &AccessKitNode<'_>) -> Vec<(Role, String)> {
    let mut found = Vec::new();
    for child in node.children() {
        if !matches!(child.role(), Role::GenericContainer | Role::TextRun) {
            let words = child.label().or_else(|| child.value()).unwrap_or_default();
            found.push((child.role(), words));
        }
        found.extend(read(&child));
    }
    found
}

fn list<'h>(harness: &'h Harness<'_, Option<Palette>>, label: &str) -> egui_kittest::Node<'h> {
    harness
        .get_all_by_role(Role::List)
        .find(|node| node.accesskit_node().label().as_deref() == Some(label))
        .unwrap_or_else(|| panic!("a list named {label}"))
}

fn items<'h>(harness: &'h Harness<'_, Option<Palette>>, label: &str) -> Vec<AccessKitNode<'h>> {
    let list = list(harness, label);
    list.accesskit_node()
        .children()
        .filter(|child| child.role() == Role::ListItem)
        .collect()
}

fn text(harness: &Harness<'_, Option<Palette>>, words: &str) -> TextShape {
    harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == words => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{words:?} is drawn"))
}

/// The colour `words` are drawn in, a label's words taking the shape's.
fn colour(harness: &Harness<'_, Option<Palette>>, words: &str) -> Color32 {
    let shape = text(harness, words);
    let colour = shape.galley.job.sections[0].format.color;
    if colour == Color32::PLACEHOLDER {
        shape.fallback_color
    } else {
        colour
    }
}

#[test]
fn a_step_list_is_an_ordered_list_whose_steps_read_number_title_state_and_detail() {
    let harness = catalogue();
    let steps = items(&harness, "Launch stages");
    assert_eq!(steps.len(), 4);
    let first: Vec<_> = read(&steps[0]).into_iter().map(|(_, words)| words).collect();
    assert_eq!(
        first,
        [
            "1",
            "Copy the system",
            "Done",
            "Finished September 26, 2026, 14:05 UTC"
        ]
    );
    let third: Vec<_> = read(&steps[2]).into_iter().map(|(_, words)| words).collect();
    assert_eq!(
        third,
        [
            "3",
            "Check the address",
            "Failed",
            "The address did not answer within 30 seconds."
        ]
    );
    let flow: Vec<_> = items(&harness, "Getting a number")
        .iter()
        .flat_map(|step| read(step).into_iter().map(|(_, words)| words))
        .collect();
    assert_eq!(
        flow,
        [
            "Choose an area",
            "Done",
            "Pick a number",
            "Current",
            "Confirm",
            "Not started"
        ],
        "unnumbered steps have no numbers"
    );
}

#[test]
fn the_current_step_is_marked_current() {
    let harness = catalogue();
    let marks = |label: &str| -> Vec<Option<AriaCurrent>> {
        items(&harness, label).iter().map(AccessKitNode::aria_current).collect()
    };
    assert_eq!(marks("Getting a number"), [None, Some(AriaCurrent::Step), None]);
    assert_eq!(
        marks("Launch stages"),
        [None, Some(AriaCurrent::Step), None, None],
        "with no current step, the first running step is current"
    );
}

#[test]
fn a_current_step_after_a_running_one_is_the_current_step() {
    let mut harness = support::harness().build_ui_state(
        |ui, (): &mut ()| {
            StepList::new("steps", "Steps").show(ui, |steps| {
                steps.step("Import", StepListState::Running);
                steps.step("Review", StepListState::Current);
                steps.step("Report", StepListState::Running);
            });
        },
        (),
    );
    harness.run();
    let list = harness.get_by_role(Role::List);
    let marks: Vec<_> = list.accesskit_node().children().map(|step| step.aria_current()).collect();
    assert_eq!(marks, [None, Some(AriaCurrent::Step), None]);
}

#[test]
fn only_a_running_step_s_words_are_a_live_region() {
    let harness = catalogue();
    let running = harness.get_by_label("Running");
    assert_eq!(running.accesskit_node().role(), Role::Status);
    assert_eq!(running.accesskit_node().live(), Live::Polite);
    for words in ["Done", "Failed", "Not started", "Current"] {
        for node in harness.get_all_by_label(words) {
            assert_eq!(node.accesskit_node().role(), Role::Label, "{words}");
            assert_eq!(node.accesskit_node().live(), Live::Off, "{words}");
        }
    }
}

#[test]
fn state_words_are_muted_ink_when_current_and_the_error_emphasis_when_failed() {
    let harness = catalogue();
    let p = harness.state().expect("drawn");
    assert_eq!(colour(&harness, "Done"), p.muted);
    assert_eq!(colour(&harness, "Not started"), p.muted);
    assert_eq!(colour(&harness, "Current"), p.ink);
    assert_eq!(colour(&harness, "Failed"), p.error_emphasis);
    assert_eq!(colour(&harness, "Waiting for its first report."), p.muted, "a detail is muted");
    let detail = text(&harness, "Waiting for its first report.");
    assert_eq!(detail.galley.job.sections[0].format.font_id.size, foundations::TEXT_SMALL);
}

#[test]
fn a_current_step_s_title_is_emphasised() {
    let harness = catalogue();
    let current = text(&harness, "Pick a number").galley.job.sections[0].format.font_id.clone();
    let other = text(&harness, "Confirm").galley.job.sections[0].format.font_id.clone();
    assert_eq!(current.size, foundations::TEXT_CONTROL);
    assert_ne!(current.family, other.family, "the current title is emphasised");
    assert_eq!(other.family, egui::FontFamily::Proportional);
}

#[test]
fn numbers_are_muted_tabular_figures_in_a_column_before_the_titles() {
    let harness = catalogue();
    let p = harness.state().expect("drawn");
    let one = text(&harness, "1");
    assert_eq!(one.galley.job.sections[0].format.color, p.muted);
    let family = &one.galley.job.sections[0].format.font_id.family;
    assert_eq!(family, &egui::FontFamily::Name("armature-tabular".into()));
    let number = harness.get_by_label("1").rect();
    let title = harness.get_by_label("Copy the system").rect();
    assert!(number.right() <= title.left(), "{number:?} {title:?}");
    let detail = harness.get_by_label("Waiting for its first report.").rect();
    assert!(
        (detail.left() - title.left()).abs() < 0.5,
        "the detail is indented to the title"
    );
}

#[test]
fn each_row_is_at_least_one_target_tall() {
    let harness = catalogue();
    for step in items(&harness, "Getting a number") {
        let rect = step.raw_bounds().expect("bounds");
        assert!(rect.y1 - rect.y0 >= f64::from(foundations::TARGET_SIZE) - 0.01);
    }
}

#[test]
fn a_step_list_takes_no_focus() {
    let mut harness = catalogue();
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert_eq!(focus::focused_label(&harness).as_deref(), Some("After"));
}

#[test]
fn the_state_words_are_parameters() {
    let mut harness = support::harness().build_ui_state(
        |ui, (): &mut ()| {
            let words = StepListWords {
                waiting: "Pas commencé",
                current: "En cours",
                ..StepListWords::ENGLISH
            };
            StepList::new("steps", "Étapes").words(words).show(ui, |steps| {
                steps.step("Choisir", StepListState::Current);
                steps.step("Confirmer", StepListState::Waiting);
            });
        },
        (),
    );
    harness.run();
    harness.get_by_label("En cours");
    harness.get_by_label("Pas commencé");
}

#[test]
fn a_trace_marks_no_step_current() {
    let mut harness = support::harness().build_ui_state(
        |ui, (): &mut ()| {
            let mut open = true;
            let _ = Trace::new("trace", "Working").show(ui, &mut open, |steps| {
                steps.step("Read the request", StepState::Done);
                steps.step("Look up the customer", StepState::Running);
            });
        },
        (),
    );
    harness.run();
    let list = harness.get_by_role(Role::List);
    assert!(list.accesskit_node().children().all(|step| step.aria_current().is_none()));
}

/// The catalogue's site checks, in their own words, and its ordered stages
/// with no state.
fn own_words_and_stages() -> Harness<'static, Option<Palette>> {
    let mut harness = support::harness().build_ui_state(
        |ui, palette: &mut Option<Palette>| {
            *palette = Some(foundations::palette(ui));
            StepList::new("checks", "Site checks").show(ui, |steps| {
                steps.step("Point the address", StepListState::Done);
                steps.step("Send a test email", StepListState::Error.in_words("Needs attention"));
                let renew = StepListState::Waiting.in_words("Waiting for attention");
                steps.step("Renew the certificate", renew);
                steps.step("Restart the agent", StepListState::Running.in_words("Restarting"));
            });
            StepList::new("stages", "How a site takes shape")
                .numbered(true)
                .show(ui, |steps| {
                    steps.step_with_detail("Describe the work", None, |ui| {
                        ui.label("What you do and where you do it.");
                    });
                    steps.step("Shape the pages", None);
                    steps.step("Publish", None);
                });
        },
        None,
    );
    harness.run();
    harness
}

#[test]
fn a_step_reads_its_own_words_in_place_of_the_state_word() {
    let harness = own_words_and_stages();
    let checks = items(&harness, "Site checks");
    assert_eq!(
        read(&checks[2]),
        [
            (Role::Label, "Renew the certificate".to_owned()),
            (Role::Label, "Waiting for attention".to_owned())
        ]
    );
    assert!(harness.query_by_label("Not started").is_none());
}

#[test]
fn a_step_in_its_own_words_keeps_its_state_s_colour_icon_and_status() {
    let harness = own_words_and_stages();
    let p = harness.state().expect("drawn");
    assert_eq!(colour(&harness, "Needs attention"), p.error_emphasis);
    let restarting = harness.get_by_label("Restarting");
    assert_eq!(restarting.accesskit_node().role(), Role::Status);
    assert_eq!(restarting.accesskit_node().live(), Live::Polite);
    let current = items(&harness, "Site checks")
        .into_iter()
        .filter(|item| item.aria_current() == Some(AriaCurrent::Step))
        .count();
    assert_eq!(current, 1, "the running step is still the current one");
}

#[test]
fn own_words_line_up_with_the_list_s_other_state_words() {
    let harness = own_words_and_stages();
    let own = harness.get_by_label("Waiting for attention").rect();
    let plain = harness.get_by_label("Done").rect();
    assert!((own.right() - plain.right()).abs() < 0.5, "{own:?} {plain:?}");
}

#[test]
fn a_stage_with_no_state_shows_no_state_words_and_reads_number_title_detail() {
    let harness = own_words_and_stages();
    let stages = items(&harness, "How a site takes shape");
    assert_eq!(
        read(&stages[0]),
        [
            (Role::Label, "1".to_owned()),
            (Role::Label, "Describe the work".to_owned()),
            (Role::Label, "What you do and where you do it.".to_owned())
        ]
    );
    for stage in &stages {
        assert!(stage.aria_current().is_none(), "a stage is never current");
    }
}

#[test]
fn a_stage_with_no_state_keeps_no_room_for_one() {
    let harness = own_words_and_stages();
    let list = list(&harness, "How a site takes shape").rect();
    let title = harness.get_by_label("Shape the pages").rect();
    assert!((title.right() - list.right()).abs() < 0.5, "{title:?} runs to {list:?}");
}
