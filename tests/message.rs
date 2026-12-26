//! Armature's message, as its contract section "Message" sets it.

mod support;
#[path = "support/text.rs"]
mod text;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations::{self, Palette};
use armature_egui::molecules::{Message, message_marker};
use egui::epaint::{Shape, TextShape};
use egui::{Color32, Rect, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

/// The width the messages are drawn in: the window less kittest's margins.
const WIDTH: f32 = 600.0;

/// A harness drawing `add` in a window `WIDTH` wide, keeping the palette.
fn drawn(add: impl FnMut(&mut egui::Ui) + 'static) -> (Harness<'static, Option<Palette>>, Palette) {
    let mut add = add;
    let mut harness = support::harness().with_size(egui::vec2(WIDTH + 16.0, 600.0)).build_ui_state(
        move |ui, palette: &mut Option<Palette>| {
            *palette = Some(foundations::palette(ui));
            add(ui);
        },
        None,
    );
    harness.run();
    let palette = harness.state().expect("drawn");
    (harness, palette)
}

/// The bordered surfaces drawn, leaving out the window's own panel: their
/// rect, fill and border colour.
fn surfaces(harness: &Harness<'_, Option<Palette>>) -> Vec<(Rect, Color32, Color32)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.stroke.width > 0.0 => {
                Some((rect.rect, rect.fill, rect.stroke.color))
            }
            _ => None,
        })
        .collect()
}

/// The nodes inside `node`, in reading order, as their role and words (a
/// label's words are its value), leaving out egui's unnamed containers and
/// the text runs inside labels.
fn read(node: &egui_kittest::kittest::AccessKitNode<'_>) -> Vec<(Role, String)> {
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

fn full() -> Message<'static> {
    Message::start("Ada Lovelace", "Is the March invoice ready?")
        .time("9:41 AM")
        .status("Read")
        .note("Edited")
}

#[test]
fn a_message_is_an_article_that_reads_speaker_time_words_status_and_note() {
    let (harness, _) = drawn(|ui| {
        ui.add(full());
    });
    let article = harness.get_by_role(Role::Article);
    let read = read(&article.accesskit_node());
    let expected = [
        (Role::Label, "Ada Lovelace"),
        (Role::Time, "9:41 AM"),
        (Role::Label, "Is the March invoice ready?"),
        (Role::Label, "Read"),
        (Role::Label, "Edited"),
    ];
    let expected: Vec<(Role, String)> =
        expected.iter().map(|(role, words)| (*role, (*words).to_owned())).collect();
    assert_eq!(read, expected);
    assert!(
        !article.accesskit_node().data().supports_action(egui::accesskit::Action::Focus),
        "not interactive"
    );
    assert_eq!(article.accesskit_node().live(), egui::accesskit::Live::Off);
}

#[test]
fn a_start_message_is_paper_at_the_inline_start_and_an_end_message_recessed_at_the_end() {
    let (harness, p) = drawn(|ui| {
        ui.add(Message::start("Ada Lovelace", "Hello."));
        ui.add(Message::end("You", "Hello, Ada."));
    });
    let articles: Vec<Rect> =
        harness.get_all_by_role(Role::Article).map(|node| node.rect()).collect();
    let area = articles[0];
    let surfaces = surfaces(&harness);
    assert_eq!(surfaces[0], (articles[0], p.paper, p.line));
    assert_eq!(surfaces[1], (articles[1], p.recessed, p.line));
    assert_eq!(area.left(), 8.0, "the start at the inline start");
    assert_eq!(articles[1].right(), 8.0 + WIDTH, "the end at the inline end");
    assert!(articles[0].width() < WIDTH / 2.0, "no wider than its words");
    assert!(articles[1].width() < WIDTH / 2.0, "an end message too");
    let words = text::find(harness.output(), "Hello, Ada.");
    let inside = foundations::SPACE_3 + foundations::BORDER_WIDTH;
    let fitted = words.galley.size().x + 2.0 * inside;
    assert!((articles[1].width() - fitted).abs() < 1.0, "as wide as its words");
}

#[test]
fn a_message_is_at_most_85_percent_of_the_width_and_long_words_wrap_anywhere() {
    let long = "A".repeat(400);
    let (harness, _) = drawn(move |ui| {
        ui.add(Message::start("Ada Lovelace", &long));
        ui.add(Message::end("You", "B".repeat(400).as_str()));
    });
    let both: Vec<Rect> = harness.get_all_by_role(Role::Article).map(|node| node.rect()).collect();
    for article in &both {
        assert!((article.width() - WIDTH * 0.85).abs() < 1.0, "{} wide", article.width());
    }
    assert_eq!(both[1].right(), 8.0 + WIDTH, "the end message stays at the inline end");
    let article = both[0];
    let words = text::find(harness.output(), &"A".repeat(400));
    assert!(words.galley.rows.len() > 1, "the word wraps");
    assert!(words.visual_bounding_rect().right() <= article.right(), "inside the surface");
}

#[test]
fn the_words_keep_their_own_line_breaks() {
    let (harness, _) = drawn(|ui| {
        ui.add(Message::start("Ada Lovelace", "One\nTwo"));
    });
    let shape = text::find(harness.output(), "One\nTwo");
    assert_eq!(shape.galley.rows.len(), 2);
}

#[test]
fn speaker_time_words_status_and_note_take_their_sizes_colours_and_spacing() {
    let (harness, p) = drawn(|ui| {
        ui.add(full());
    });
    let article = harness.get_by_role(Role::Article).rect();
    let speaker = text::find(harness.output(), "Ada Lovelace");
    let time = text::find(harness.output(), "9:41 AM");
    let words = text::find(harness.output(), "Is the March invoice ready?");
    let status = text::find(harness.output(), "Read");
    let note = text::find(harness.output(), "Edited");
    assert_eq!(
        (text::font(speaker).size, text::colour(speaker)),
        (foundations::TEXT_SMALL, p.ink)
    );
    assert_eq!((text::font(time).size, text::colour(time)), (foundations::TEXT_SMALL, p.muted));
    assert_eq!((text::font(words).size, text::colour(words)), (foundations::TEXT_BASE, p.ink));
    assert_eq!(
        (text::font(status).size, text::colour(status)),
        (foundations::TEXT_SMALL, p.muted)
    );
    assert_eq!((text::font(note).size, text::colour(note)), (foundations::TEXT_SMALL, p.muted));
    let gap = time.visual_bounding_rect().left() - speaker.visual_bounding_rect().right();
    assert!((gap - foundations::SPACE_2).abs() < 1.5, "the time {gap} after the speaker");
    let inset = foundations::SPACE_3 + foundations::BORDER_WIDTH;
    let row = |shape: &TextShape| shape.pos.y;
    assert!((speaker.pos.x - (article.left() + inset)).abs() < 1.0);
    assert_eq!(row(speaker), article.top() + inset);
    let small = foundations::TEXT_SMALL * foundations::LINE_HEIGHT;
    let base = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    assert_eq!(row(words), row(speaker) + small + foundations::SPACE_1);
    assert_eq!(row(status), row(words) + base + foundations::SPACE_1);
    assert_eq!(row(note), row(status) + small + foundations::SPACE_1);
    assert_eq!(article.bottom(), row(note) + small + inset);
}

#[test]
fn an_error_status_is_in_the_error_emphasis_colour() {
    let (harness, p) = drawn(|ui| {
        ui.add(
            Message::end("You", "Sending it now.").error_status("Not sent. Check your connection."),
        );
    });
    let status = text::find(harness.output(), "Not sent. Check your connection.");
    assert_eq!(text::colour(status), p.error_emphasis);
}

#[test]
fn a_control_in_the_note_is_an_ordinary_button_after_the_note_inside_the_article() {
    let (harness, _) = drawn(|ui| {
        let _ = Message::end("You", "Sending it now.")
            .error_status("Not sent.")
            .note("Tap to try again.")
            .show_with_note(ui, |ui| {
                atoms::button(ui, "Retry", ButtonVariant::Secondary);
            });
    });
    let article = harness.get_by_role(Role::Article);
    let read = read(&article.accesskit_node());
    assert!(
        harness
            .get_by_label("Retry")
            .accesskit_node()
            .data()
            .supports_action(egui::accesskit::Action::Focus)
    );
    let last = read.last().expect("children");
    assert_eq!(last, &(Role::Button, "Retry".to_owned()), "the note's control comes last");
    assert!(article.rect().contains_rect(harness.get_by_label("Retry").rect()));
}

#[test]
fn a_marker_is_a_centred_muted_paragraph_with_no_surface() {
    let (harness, p) = drawn(|ui| {
        message_marker(ui, "Today");
    });
    let marker = harness.get_by_role(Role::Paragraph);
    assert_eq!(marker.accesskit_node().label().as_deref(), Some("Today"));
    assert!(harness.query_by_role(Role::Article).is_none());
    assert!(surfaces(&harness).is_empty(), "no surface");
    let words = text::find(harness.output(), "Today");
    assert_eq!(
        (text::font(words).size, text::colour(words)),
        (foundations::TEXT_SMALL, p.muted)
    );
    assert!(
        (words.visual_bounding_rect().center().x - (8.0 + WIDTH / 2.0)).abs() < 1.0,
        "centred"
    );
}
