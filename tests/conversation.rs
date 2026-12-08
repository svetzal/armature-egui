//! Armature's conversation, as its contract section "Conversation" sets it.

#[path = "support/placeless.rs"]
mod placeless;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations::{self, Palette};
use armature_egui::molecules::Message;
use armature_egui::organisms::Conversation;
use egui::accesskit::{Action, Live};
use egui::epaint::Shape;
use egui::{Key, Modifiers, Rect, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

/// The window's height; the log is at most 60% of it.
const WINDOW: f32 = 800.0;

/// A window wider than a narrow viewport, where the target size is 24.
const WIDE: f32 = 800.0;

/// The application: messages `1..=count`, the words of each that has
/// grown, whether it sends the log to the newest, and whether a message
/// holds a Retry button.
#[derive(Default)]
struct Chat {
    count: u32,
    grown: Vec<u32>,
    send: bool,
    retry: Option<u32>,
    palette: Option<Palette>,
}

/// "Before", the conversation "Support chat", then "After".
fn chat(count: u32) -> Harness<'static, Chat> {
    let mut harness = support::harness()
        .with_size(egui::vec2(WIDE, WINDOW))
        .with_max_steps(8)
        .build_ui_state(
            |ui, chat: &mut Chat| {
                chat.palette = Some(foundations::palette(ui));
                atoms::button(ui, "Before", ButtonVariant::Secondary);
                let keys: Vec<u32> = (1..=chat.count).collect();
                let send = std::mem::take(&mut chat.send);
                let grown = &chat.grown;
                let retry = chat.retry;
                let _ = Conversation::new("support", "Support chat").to_newest(send).show(
                    ui,
                    &keys,
                    |ui, at| {
                        let n = keys[at];
                        let mut words = format!("Message {n}");
                        if grown.contains(&n) {
                            words.push_str("\nwith a second line\nand a third");
                        }
                        let message = Message::start("Ada Lovelace", &words);
                        if retry == Some(n) {
                            let _ = message.show_with_note(ui, |ui| {
                                atoms::button(ui, "Retry", ButtonVariant::Secondary);
                            });
                        } else {
                            ui.add(message);
                        }
                    },
                );
                atoms::button(ui, "After", ButtonVariant::Secondary);
            },
            Chat::default(),
        );
    harness.state_mut().count = count;
    harness.run();
    harness
}

fn log(harness: &Harness<'_, Chat>) -> Rect {
    harness.get_by_role(Role::Log).rect()
}

/// The label drawing `words`. A label's words are its value, which its
/// text run repeats.
fn words_node<'h>(harness: &'h Harness<'_, Chat>, words: &'h str) -> egui_kittest::Node<'h> {
    harness
        .query_all_by_role(Role::Label)
        .find(|node| {
            node.accesskit_node().role() == Role::Label
                && node.accesskit_node().value().is_some_and(|value| {
                    value == words
                        || value.strip_prefix(words).is_some_and(|rest| rest.starts_with('\n'))
                })
        })
        .unwrap_or_else(|| panic!("{words:?} is drawn"))
}

/// Message `n`'s surface.
fn message(harness: &Harness<'_, Chat>, n: u32) -> Rect {
    let words = format!("Message {n}");
    let label = words_node(harness, &words);
    harness
        .get_all_by_role(Role::Article)
        .map(|article| article.rect())
        .find(|article| article.contains_rect(label.rect()))
        .expect("an article holds the words")
}

/// Whether message `n`'s surface ends at the bottom of the log's content,
/// in view.
fn newest_in_view(harness: &Harness<'_, Chat>, n: u32) -> bool {
    let bottom = log(harness).bottom() - foundations::SPACE_3;
    (message(harness, n).bottom() - bottom).abs() < 1.0
}

/// Asserts `a` is `b`, to within a point: egui rounds each widget to the nearest whole point.
#[track_caller]
fn assert_near(a: f32, b: f32) {
    assert!((a - b).abs() <= 1.0, "{a} is not {b}");
}

fn jump(harness: &Harness<'_, Chat>) -> Option<String> {
    harness
        .query_all_by_role(Role::Button)
        .filter_map(|button| button.accesskit_node().label())
        .find(|words| words.contains("new"))
}

fn focus_log(harness: &mut Harness<'_, Chat>) {
    harness.get_by_role(Role::Log).focus();
    harness.run();
}

fn press(harness: &mut Harness<'_, Chat>, keys: &[Key]) {
    for key in keys {
        harness.key_press(*key);
        harness.run();
    }
}

#[test]
fn the_log_is_a_named_focusable_polite_live_region_and_one_tab_stop() {
    let mut harness = chat(3);
    let node = harness.get_by_role(Role::Log).accesskit_node();
    assert_eq!(node.label().as_deref(), Some("Support chat"));
    assert_eq!(node.live(), Live::Polite);
    assert!(node.data().supports_action(Action::Focus));
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_role(Role::Log).is_focused());
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("After").is_focused(), "messages are not Tab stops");
}

#[test]
fn the_controls_inside_messages_follow_the_log_then_the_jump_control() {
    let mut harness = chat(30);
    harness.state_mut().retry = Some(30);
    harness.run();
    focus_log(&mut harness);
    press(&mut harness, &[Key::Home, Key::Tab]);
    assert!(harness.get_by_label("Retry").is_focused());
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("Jump to newest").is_focused());
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("After").is_focused());
}

#[test]
fn it_opens_at_the_newest_and_is_at_most_60_percent_of_the_window() {
    let harness = chat(30);
    assert!(newest_in_view(&harness, 30));
    assert!((log(&harness).height() - WINDOW * 0.6).abs() < 1.0);
    assert!(jump(&harness).is_none() && harness.query_by_label("Jump to newest").is_none());
}

#[test]
fn a_short_log_is_as_tall_as_its_messages() {
    let harness = chat(1);
    let first = message(&harness, 1);
    let space = foundations::SPACE_3;
    assert_near(log(&harness).top(), first.top() - space);
    assert_near(log(&harness).bottom(), first.bottom() + space);
}

#[test]
fn an_empty_log_says_nothing_has_been_said_yet_in_muted_words() {
    let harness = chat(0);
    let words = words_node(&harness, "Nothing has been said yet.");
    assert!(log(&harness).contains_rect(words.rect()));
    let p = harness.state().palette.expect("drawn");
    let colour = harness.output().shapes.iter().find_map(|clipped| match &clipped.shape {
        Shape::Text(text) if text.galley.text() == "Nothing has been said yet." => {
            Some(text.galley.job.sections[0].format.color)
        }
        _ => None,
    });
    assert_eq!(colour, Some(p.muted));
}

#[test]
fn home_and_end_go_to_the_oldest_and_the_newest() {
    let mut harness = chat(30);
    focus_log(&mut harness);
    press(&mut harness, &[Key::Home]);
    assert_near(message(&harness, 1).top(), log(&harness).top() + foundations::SPACE_3);
    press(&mut harness, &[Key::End]);
    assert!(newest_in_view(&harness, 30));
}

#[test]
fn up_and_down_scroll_a_line_and_the_page_keys_and_space_a_page() {
    let mut harness = chat(30);
    focus_log(&mut harness);
    press(&mut harness, &[Key::Home]);
    let start = message(&harness, 1).top();
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    press(&mut harness, &[Key::ArrowDown]);
    assert_near(message(&harness, 1).top(), start - line);
    press(&mut harness, &[Key::ArrowUp]);
    assert_near(message(&harness, 1).top(), start);
    let page = log(&harness).height() - line;
    press(&mut harness, &[Key::PageDown]);
    assert_near(message(&harness, 1).top(), start - page);
    press(&mut harness, &[Key::PageUp]);
    assert_near(message(&harness, 1).top(), start);
    press(&mut harness, &[Key::Space]);
    assert_near(message(&harness, 1).top(), start - page);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Space);
    harness.run();
    assert_near(message(&harness, 1).top(), start);
    assert!(harness.get_by_role(Role::Log).is_focused(), "the arrows keep the focus");
}

#[test]
fn at_the_newest_new_and_growing_messages_and_a_resize_keep_the_newest_in_view() {
    let mut harness = chat(30);
    harness.state_mut().count = 31;
    harness.run();
    assert!(newest_in_view(&harness, 31), "a new message");
    harness.state_mut().grown.push(31);
    harness.run();
    assert!(newest_in_view(&harness, 31), "a message that grows");
    harness.set_size(egui::vec2(600.0, 700.0));
    harness.run();
    assert!(newest_in_view(&harness, 31), "a smaller window");
    assert!(jump(&harness).is_none());
}

#[test]
fn within_the_target_size_of_the_bottom_the_reader_is_still_at_the_newest() {
    let mut harness = chat(30);
    focus_log(&mut harness);
    press(&mut harness, &[Key::ArrowUp]);
    assert!(jump(&harness).is_none(), "21 points up is within 24");
    harness.state_mut().count = 31;
    harness.run();
    assert!(newest_in_view(&harness, 31), "it still follows");
    press(&mut harness, &[Key::ArrowUp, Key::ArrowUp]);
    assert_eq!(jump(&harness).as_deref(), Some("Jump to newest"), "42 points up is not");
}

#[test]
fn in_a_narrow_window_the_target_size_is_44() {
    let mut harness = chat(30);
    harness.set_size(egui::vec2(600.0, WINDOW));
    harness.run();
    focus_log(&mut harness);
    press(&mut harness, &[Key::ArrowUp, Key::ArrowUp]);
    assert!(jump(&harness).is_none(), "42 points up is within 44");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(jump(&harness).as_deref(), Some("Jump to newest"), "63 points up is not");
}

#[test]
fn scrolled_back_the_view_stays_and_the_jump_control_counts_new_messages() {
    let mut harness = chat(30);
    focus_log(&mut harness);
    press(&mut harness, &[Key::Home]);
    assert!(harness.query_by_label("Jump to newest").is_some());
    let first = message(&harness, 1).top();
    harness.state_mut().count = 31;
    harness.run();
    assert_eq!(message(&harness, 1).top(), first, "the view stays");
    assert_eq!(jump(&harness).as_deref(), Some("1 new message"));
    harness.state_mut().count = 33;
    harness.run();
    assert_eq!(jump(&harness).as_deref(), Some("3 new messages"));
    press(&mut harness, &[Key::End]);
    assert!(jump(&harness).is_none(), "back at the newest");
    press(&mut harness, &[Key::Home]);
    assert!(harness.query_by_label("Jump to newest").is_some(), "the count starts again");
}

#[test]
fn the_jump_control_goes_to_the_newest_hides_and_focuses_the_log() {
    let mut harness = chat(30);
    focus_log(&mut harness);
    press(&mut harness, &[Key::Home]);
    harness.state_mut().count = 32;
    harness.run();
    harness.get_by_label("2 new messages").focus();
    harness.run();
    press(&mut harness, &[Key::Enter]);
    assert!(newest_in_view(&harness, 32));
    assert!(jump(&harness).is_none() && harness.query_by_label("Jump to newest").is_none());
    assert!(harness.get_by_role(Role::Log).is_focused());
}

#[test]
fn the_application_can_send_the_log_to_the_newest() {
    let mut harness = chat(30);
    focus_log(&mut harness);
    press(&mut harness, &[Key::Home]);
    harness.state_mut().count = 31;
    harness.state_mut().send = true;
    harness.run();
    assert!(newest_in_view(&harness, 31));
    harness.state_mut().count = 32;
    harness.run();
    assert!(newest_in_view(&harness, 32), "and it follows again");
}

#[test]
fn the_jump_control_is_centred_above_the_bottom_with_a_shadow_and_the_ring_is_inside() {
    let mut harness = chat(30);
    focus_log(&mut harness);
    press(&mut harness, &[Key::Home]);
    let p = harness.state().palette.expect("drawn");
    let log = log(&harness);
    let button = harness.get_by_label("Jump to newest").rect();
    assert!((button.center().x - log.center().x).abs() < 0.5, "centred");
    assert_eq!(button.bottom(), log.bottom() - foundations::SPACE_3);
    let shapes: Vec<Shape> =
        harness.output().shapes.iter().map(|clipped| clipped.shape.clone()).collect();
    let shadow = shapes.iter().any(|shape| matches!(shape, Shape::Rect(rect) if rect.fill == p.shadow || rect.blur_width > 0.0));
    assert!(shadow, "the overlay shadow");
    let ring = shapes.iter().any(|shape| {
        matches!(shape, Shape::Rect(rect) if rect.stroke.color == p.focus
            && rect.rect == log
            && rect.stroke_kind == egui::StrokeKind::Inside)
    });
    assert!(ring, "the focus ring inside the log");
}

#[test]
fn every_node_of_a_log_scrolled_back_with_its_jump_control_has_a_place_on_screen() {
    let mut harness = chat(30);
    focus_log(&mut harness);
    press(&mut harness, &[Key::Home]);
    assert!(jump(&harness).is_some() || harness.query_by_label("Jump to newest").is_some());
    let found = placeless::placeless(&harness);
    assert!(found.is_empty(), "nodes without a place on screen:\n{}", found.join("\n"));
}

#[test]
fn the_empty_and_jump_words_can_be_changed() {
    let mut harness = support::harness().with_size(egui::vec2(WIDE, WINDOW)).build_ui_state(
        |ui, count: &mut usize| {
            let keys: Vec<usize> = (0..*count).collect();
            let _ = Conversation::new("words", "Chat")
                .empty_label("No messages.")
                .jump_label("Latest")
                .one_new_label("One more")
                .new_label(|count| format!("{count} more"))
                .show(ui, &keys, |ui, at| {
                    ui.add(Message::start("Ada Lovelace", &format!("Message {at}")));
                });
        },
        0,
    );
    harness.run();
    assert!(harness.query_by_label("No messages.").is_some());
    *harness.state_mut() = 30;
    harness.run();
    harness.get_by_role(Role::Log).focus();
    harness.run();
    harness.key_press(Key::Home);
    harness.run();
    assert!(harness.query_by_label("Latest").is_some());
    *harness.state_mut() = 31;
    harness.run();
    assert!(harness.query_by_label("One more").is_some());
    *harness.state_mut() = 1234;
    harness.run();
    assert!(harness.query_by_label("1,204 more").is_some(), "the count's digits are grouped");
}
