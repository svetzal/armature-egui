//! Armature's composer, as its contract section "Composer" sets it: a
//! labelled text area, where Enter sends, and a send button.

#[path = "support/placeless.rs"]
mod placeless;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations;
use armature_egui::molecules::SwitchField;
use armature_egui::organisms::Composer;
use egui::accesskit::{Invalid, Role};
use egui::{Event, ImeEvent, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

const LABEL: &str = "Message to Ada Lovelace";
const HINT: &str = "Enter sends. Shift+Enter starts a new line.";

/// The application, as the catalogue's example: it takes a message that is
/// not only spaces, refuses one that starts with a slash, and has a switch
/// that says a reply is on its way.
#[derive(Default)]
struct Chat {
    message: String,
    taken: Vec<String>,
    error: Option<&'static str>,
    waiting: bool,
    sends: usize,
}

fn chat() -> Harness<'static, Chat> {
    let mut harness = harness().build_ui_state(
        |ui, chat: &mut Chat| {
            let output = Composer::new("compose", LABEL, &mut chat.message)
                .rows(3)
                .send_disabled(chat.waiting)
                .error(chat.error)
                .show(ui);
            if output.sent {
                chat.sends += 1;
                if chat.message.starts_with('/') {
                    chat.error =
                        Some("Commands are not available here. Write the message as words.");
                } else if !chat.message.trim().is_empty() {
                    chat.taken.push(std::mem::take(&mut chat.message));
                    chat.error = None;
                }
            }
            ui.add(SwitchField::new("A reply is on its way", &mut chat.waiting));
            if atoms::button(ui, "Take it from here", ButtonVariant::Secondary).clicked() {
                chat.taken.push(std::mem::take(&mut chat.message));
            }
        },
        Chat::default(),
    );
    harness.run();
    harness
}

fn focus_box(harness: &mut Harness<'_, Chat>) {
    harness.get_by_role_and_label(Role::MultilineTextInput, LABEL).focus();
    harness.run();
}

fn write(harness: &mut Harness<'_, Chat>, words: &str) {
    focus_box(harness);
    harness.get_by_role_and_label(Role::MultilineTextInput, LABEL).type_text(words);
    harness.run();
}

fn press(harness: &mut Harness<'_, Chat>, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}

fn focused(harness: &Harness<'_, Chat>) -> Option<String> {
    harness
        .query_all(egui_kittest::kittest::by())
        .find(egui_kittest::Node::is_focused)
        .and_then(|node| node.accesskit_node().label())
}

#[test]
fn a_multi_line_text_box_named_by_its_label_and_described_by_the_hint_and_a_send_button() {
    let harness = chat();
    let text_box = harness.get_by_role_and_label(Role::MultilineTextInput, LABEL);
    assert_eq!(text_box.accesskit_node().description().as_deref(), Some(HINT));
    assert!(text_box.accesskit_node().data().invalid().is_none());
    assert!(harness.query_by_role_and_label(Role::Button, "Send").is_some());
}

#[test]
fn a_refused_message_is_described_by_the_hint_then_its_error_and_keeps_its_words_and_focus() {
    let mut harness = chat();
    write(&mut harness, "/help");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    let text_box = harness.get_by_role_and_label(Role::MultilineTextInput, LABEL);
    assert_eq!(
        text_box.accesskit_node().description().as_deref(),
        Some(
            "Enter sends. Shift+Enter starts a new line. \
             Commands are not available here. Write the message as words."
        )
    );
    assert_eq!(text_box.accesskit_node().data().invalid(), Some(Invalid::True));
    assert_eq!(harness.state().message, "/help", "the words stay, with no new line");
    assert_eq!(harness.state().sends, 1, "refused, not taken");
    assert_eq!(harness.state().taken.len(), 0);
    assert_eq!(focused(&harness).as_deref(), Some(LABEL));
}

#[test]
fn enter_sends_and_the_box_empties_and_keeps_the_focus() {
    let mut harness = chat();
    write(&mut harness, "Is the March invoice ready?");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().taken, ["Is the March invoice ready?"]);
    assert_eq!(harness.state().message, "");
    let text_box = harness.get_by_role_and_label(Role::MultilineTextInput, LABEL);
    assert_eq!(text_box.accesskit_node().value().as_deref(), Some(""));
    assert_eq!(focused(&harness).as_deref(), Some(LABEL));
    write(&mut harness, "And April's?");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().taken, ["Is the March invoice ready?", "And April's?"]);
}

#[test]
fn ctrl_enter_and_cmd_enter_send_too() {
    let mut harness = chat();
    write(&mut harness, "By Ctrl");
    press(&mut harness, Modifiers::CTRL, Key::Enter);
    write(&mut harness, "By Cmd");
    press(&mut harness, Modifiers::MAC_CMD | Modifiers::COMMAND, Key::Enter);
    assert_eq!(harness.state().taken, ["By Ctrl", "By Cmd"]);
}

#[test]
fn shift_enter_and_alt_enter_start_a_new_line_and_send_nothing() {
    let mut harness = chat();
    write(&mut harness, "a");
    press(&mut harness, Modifiers::SHIFT, Key::Enter);
    write(&mut harness, "b");
    press(&mut harness, Modifiers::ALT, Key::Enter);
    write(&mut harness, "c");
    assert_eq!(harness.state().message, "a\nb\nc");
    assert_eq!(harness.state().sends, 0);
}

#[test]
fn enter_while_an_input_method_composes_belongs_to_the_composition() {
    let mut harness = chat();
    focus_box(&mut harness);
    harness.event(Event::Ime(ImeEvent::Preedit {
        text: "´".to_owned(),
        active_range_chars: None,
    }));
    harness.run();
    assert_eq!(harness.state().message, "´", "the composition shows in the box");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    press(&mut harness, Modifiers::SHIFT, Key::Enter);
    assert_eq!(harness.state().sends, 0, "Enter does not send");
    assert_eq!(harness.state().message, "´", "nor does it start a line");
    harness.event(Event::Ime(ImeEvent::Commit("é".to_owned())));
    harness.run();
    assert_eq!(harness.state().message, "é");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().taken, ["é"], "once composed, Enter sends");
}

#[test]
fn an_input_method_that_ends_with_an_empty_composition_gives_enter_back() {
    let mut harness = chat();
    write(&mut harness, "Hello ");
    harness.event(Event::Ime(ImeEvent::Preedit {
        text: "´".to_owned(),
        active_range_chars: None,
    }));
    harness.event(Event::Ime(ImeEvent::Preedit {
        text: String::new(),
        active_range_chars: None,
    }));
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().taken, ["Hello "]);
}

#[test]
fn enter_with_only_spaces_does_nothing_no_message_and_no_new_line() {
    let mut harness = chat();
    write(&mut harness, "   ");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().message, "   ");
    harness.state_mut().message.clear();
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().message, "");
    assert_eq!(harness.state().sends, 0);
}

#[test]
fn while_send_is_disabled_enter_does_nothing_and_the_words_stay_then_it_sends() {
    let mut harness = chat();
    write(&mut harness, "After the reply");
    harness.state_mut().waiting = true;
    harness.run();
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Send")
            .accesskit_node()
            .is_disabled()
    );
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().message, "After the reply");
    assert_eq!(harness.state().sends, 0);
    harness.state_mut().waiting = false;
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().taken, ["After the reply"]);
    assert_eq!(harness.state().message, "");
}

#[test]
fn tab_moves_from_the_text_area_to_send() {
    let mut harness = chat();
    focus_box(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(focused(&harness).as_deref(), Some("Send"));
}

#[test]
fn a_click_on_send_sends_and_the_focus_returns_to_the_emptied_box() {
    let mut harness = chat();
    write(&mut harness, "Sent by click");
    harness.get_by_role_and_label(Role::Button, "Send").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().taken, ["Sent by click"]);
    assert_eq!(harness.state().message, "");
    assert_eq!(focused(&harness).as_deref(), Some(LABEL));
}

#[test]
fn space_on_send_sends_and_the_focus_returns_to_the_box() {
    let mut harness = chat();
    write(&mut harness, "Sent by Space");
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Space);
    harness.run();
    assert_eq!(harness.state().taken, ["Sent by Space"]);
    assert_eq!(focused(&harness).as_deref(), Some(LABEL));
}

#[test]
fn a_message_taken_while_the_focus_is_elsewhere_empties_the_box_and_leaves_the_focus() {
    let mut harness = chat();
    write(&mut harness, "From elsewhere");
    harness.get_by_role_and_label(Role::Button, "Take it from here").focus();
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().taken, ["From elsewhere"]);
    assert_eq!(harness.state().message, "");
    assert_eq!(focused(&harness).as_deref(), Some("Take it from here"));
}

#[test]
fn send_is_a_primary_button_at_the_inline_end_of_a_row_space_2_below_the_field() {
    let harness = chat();
    let hint = harness.get_by_label(HINT).rect();
    let send = harness.get_by_role_and_label(Role::Button, "Send").rect();
    let text_box = harness.get_by_role_and_label(Role::MultilineTextInput, LABEL).rect();
    assert_eq!(send.top() - hint.bottom(), foundations::SPACE_2);
    assert_eq!(send.right(), text_box.right(), "at the inline end");
    assert!(text_box.height() >= 3.0 * foundations::TEXT_CONTROL * foundations::LINE_HEIGHT);
}

#[test]
fn the_words_are_parameters() {
    let mut harness = harness().build_ui(|ui| {
        let mut message = String::new();
        let _ = Composer::new("words", "Message à Ada", &mut message)
            .hint("Entrée envoie. Maj+Entrée commence une ligne.")
            .send_label("Envoyer")
            .show(ui);
    });
    harness.run();
    let text_box = harness.get_by_role_and_label(Role::MultilineTextInput, "Message à Ada");
    assert_eq!(
        text_box.accesskit_node().description().as_deref(),
        Some("Entrée envoie. Maj+Entrée commence une ligne.")
    );
    assert!(harness.query_by_role_and_label(Role::Button, "Envoyer").is_some());
}

#[test]
fn every_node_of_the_composer_has_a_place_on_screen() {
    let mut harness = chat();
    harness.state_mut().error = Some("Commands are not available here.");
    harness.run();
    let found = placeless::placeless(&harness);
    assert!(found.is_empty(), "nodes without a place on screen:\n{}", found.join("\n"));
}
