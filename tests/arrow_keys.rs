//! The arrow keys move the focus only inside a composite widget that sets
//! them, as in a browser: between plain buttons, collapsibles and trace
//! steps they do nothing, and a text input keeps them for its caret.

mod support;

use armature_egui::atoms::{self, ButtonVariant, Input};
use armature_egui::molecules::{self, StepState, Trace};
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

const ARROWS: [Key; 4] = [
    Key::ArrowDown,
    Key::ArrowRight,
    Key::ArrowUp,
    Key::ArrowLeft,
];

fn focused<State>(harness: &Harness<'_, State>) -> Option<String> {
    harness
        .query_all(egui_kittest::kittest::by())
        .find(egui_kittest::Node::is_focused)
        .and_then(|node| node.accesskit_node().label())
}

/// Focus the button named `words`, then press each arrow and say where the
/// focus is after each.
fn after_arrows<State>(harness: &mut Harness<'_, State>, words: &str) -> Vec<Option<String>> {
    harness.get_by_role_and_label(Role::Button, words).focus();
    harness.run();
    ARROWS
        .iter()
        .map(|key| {
            harness.key_press(*key);
            harness.run();
            focused(harness)
        })
        .collect()
}

#[test]
fn the_arrows_do_not_move_the_focus_between_plain_buttons() {
    let mut harness = harness().build_ui(|ui| {
        atoms::button(ui, "Above", ButtonVariant::Secondary);
        ui.horizontal(|ui| {
            atoms::button(ui, "Left", ButtonVariant::Secondary);
            atoms::button(ui, "Middle", ButtonVariant::Secondary);
            atoms::button(ui, "Right", ButtonVariant::Secondary);
        });
        atoms::button(ui, "Below", ButtonVariant::Secondary);
    });
    harness.run();
    assert_eq!(after_arrows(&mut harness, "Middle"), vec![Some("Middle".to_owned()); 4]);
}

#[test]
fn the_arrows_do_not_move_the_focus_between_collapsibles() {
    let mut harness = harness().build_ui_state(
        |ui, open: &mut [bool; 3]| {
            for (words, open) in ["Shipping", "Returns", "Warranty"].into_iter().zip(open) {
                molecules::collapsible(ui, words, words, open, |ui| {
                    ui.label("Details");
                });
            }
        },
        [false; 3],
    );
    harness.run();
    assert_eq!(after_arrows(&mut harness, "Returns"), vec![Some("Returns".to_owned()); 4]);
}

#[test]
fn the_arrows_do_not_move_the_focus_between_trace_steps() {
    let mut harness = harness().build_ui_state(
        |ui, open: &mut [bool; 3]| {
            let [trace, first, second] = open;
            let _ = Trace::new("trace", "Worked through 2 steps").show(ui, trace, |steps| {
                steps.step_with_details(
                    "Searched the invoices",
                    StepState::Done,
                    first,
                    "Found 14.",
                );
                steps.step_with_details("Checked the bank", StepState::Error, second, "No answer.");
            });
        },
        [true, false, false],
    );
    harness.run();
    assert_eq!(
        after_arrows(&mut harness, "Searched the invoices"),
        vec![Some("Searched the invoices".to_owned()); 4]
    );
}

#[test]
fn a_text_input_keeps_its_arrows_for_the_caret_and_keeps_the_focus() {
    let mut harness = harness().build_ui_state(
        |ui, (name, notes): &mut (String, String)| {
            ui.add(Input::new("name", name).accessible_name("Name"));
            ui.add(Input::multiline("notes", notes, 3).accessible_name("Notes"));
            atoms::button(ui, "Save", ButtonVariant::Primary);
        },
        (String::new(), String::new()),
    );
    harness.run();
    harness.get_by_label("Name").focus();
    harness.run();
    harness.get_by_label("Name").type_text("ab");
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    harness.get_by_label("Name").type_text("X");
    harness.run();
    assert_eq!(harness.state().0, "aXb", "Left moved the caret");
    for key in ARROWS {
        harness.key_press(key);
        harness.run();
    }
    assert_eq!(focused(&harness).as_deref(), Some("Name"), "no arrow leaves a line");
    harness.get_by_label("Notes").focus();
    harness.run();
    for key in ARROWS {
        harness.key_press(key);
        harness.run();
    }
    assert_eq!(focused(&harness).as_deref(), Some("Notes"), "no arrow leaves a text area");
}

#[test]
fn tab_and_shift_tab_still_move_the_focus() {
    let mut harness = harness().build_ui(|ui| {
        atoms::button(ui, "First", ButtonVariant::Secondary);
        atoms::button(ui, "Second", ButtonVariant::Secondary);
    });
    harness.run();
    harness.get_by_role_and_label(Role::Button, "First").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Second"));
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("First"));
}
