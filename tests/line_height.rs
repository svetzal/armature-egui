//! Words a component draws lay out at Armature's line height, 1.5 times
//! their size, as `--armature-line-height` sets in a browser: a wrapped
//! line starts 1.5 sizes below the one before it.

mod support;

use armature_egui::atoms::{Paragraph, Tone};
use armature_egui::foundations;
use armature_egui::molecules::{self, PageHeading};
use armature_egui::organisms::{ToastGroup, ToastKind, top_bar};
use egui::epaint::Shape;

/// Words long enough to wrap in a 300-point window.
const LONG: &str = "Birch grows well in wet ground and takes hard winters, and it seeds \
                    itself into any open ground nearby.";

/// The drawn `LONG` words: their size, the distance from one line's top to
/// the next, and their colour, with the palette they were drawn in.
struct Drawn {
    size: f32,
    pitch: f32,
    colour: egui::Color32,
    palette: foundations::Palette,
}

fn drawn(mut add: impl FnMut(&mut egui::Ui) + 'static) -> Drawn {
    let palette = std::rc::Rc::new(std::cell::Cell::new(None));
    let seen = palette.clone();
    let mut harness = support::harness().with_size(egui::vec2(300.0, 600.0)).build_ui(move |ui| {
        seen.set(Some(foundations::palette(ui)));
        add(ui);
    });
    harness.run();
    let palette = palette.get().expect("drawn");
    harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == LONG => {
                let rows = &text.galley.rows;
                assert!(rows.len() > 1, "the words wrap");
                let format = &text.galley.job.sections[0].format;
                Some(Drawn {
                    size: format.font_id.size,
                    pitch: rows[1].pos.y - rows[0].pos.y,
                    colour: format.color,
                    palette,
                })
            }
            _ => None,
        })
        .expect("the words are drawn")
}

/// The size of the drawn `LONG` words and the distance from one line's top
/// to the next.
fn pitch(add: impl FnMut(&mut egui::Ui) + 'static) -> (f32, f32) {
    let words = drawn(add);
    (words.size, words.pitch)
}

fn assert_line_height(what: &str, (size, pitch): (f32, f32), expected_size: f32) {
    assert!((size - expected_size).abs() < 0.01, "{what}: size {size}");
    // egui puts each line on a whole pixel, and the harness draws a point
    // to a pixel.
    let line = (expected_size * foundations::LINE_HEIGHT).round();
    assert!((pitch - line).abs() < 0.01, "{what}: lines {pitch} apart, not {line}");
}

#[test]
fn a_page_heading_s_description_is_base_text_at_the_line_height() {
    let drawn = pitch(|ui| {
        molecules::page_heading(ui, &PageHeading::new("Trees").description(LONG), |_| ());
    });
    assert_line_height("description", drawn, foundations::TEXT_BASE);
}

#[test]
fn a_result_notice_s_message_is_control_text_at_the_line_height() {
    let drawn = pitch(|ui| {
        molecules::result_notice(ui, Tone::Success, Some("Saved"), LONG, |_| ());
    });
    assert_line_height("result notice", drawn, foundations::TEXT_CONTROL);
}

#[test]
fn a_toast_s_message_is_control_text_at_the_line_height() {
    let drawn = pitch(|ui| {
        let _ = ToastGroup::new("toasts").message(ToastKind::Info, Some(LONG)).show(ui);
    });
    assert_line_height("toast", drawn, foundations::TEXT_CONTROL);
}

#[test]
fn an_empty_state_s_explanation_is_control_text_at_the_line_height() {
    let drawn = pitch(|ui| {
        molecules::empty_state(ui, "No trees", LONG, |_| ());
    });
    assert_line_height("empty state", drawn, foundations::TEXT_CONTROL);
}

#[test]
fn a_fact_s_words_are_base_text_at_the_line_height() {
    let drawn = pitch(|ui| {
        molecules::facts(ui, |facts| facts.text("Habitat", LONG));
    });
    assert_line_height("fact", drawn, foundations::TEXT_BASE);
}

#[test]
fn the_top_bar_s_context_is_micro_text_at_the_line_height() {
    let drawn = pitch(|ui| {
        top_bar(ui, LONG, |_| ());
    });
    assert_line_height("top bar", drawn, foundations::TEXT_MICRO);
}

#[test]
fn a_lost_connection_s_words_are_control_text_at_the_line_height() {
    let drawn = pitch(|ui| {
        let _ = ToastGroup::new("toasts")
            .disconnected(true)
            .connection_words("Offline", LONG)
            .show(ui);
    });
    assert_line_height("connection", drawn, foundations::TEXT_CONTROL);
}

#[test]
fn a_paragraph_is_base_text_in_ink_at_the_line_height() {
    let words = drawn(|ui| {
        ui.add(Paragraph::new(LONG));
    });
    assert_line_height("paragraph", (words.size, words.pitch), foundations::TEXT_BASE);
    assert_eq!(words.colour, words.palette.ink);
}

#[test]
fn a_muted_paragraph_is_in_the_muted_colour() {
    let words = drawn(|ui| {
        ui.add(Paragraph::new(LONG).muted());
    });
    assert_line_height("muted paragraph", (words.size, words.pitch), foundations::TEXT_BASE);
    assert_eq!(words.colour, words.palette.muted);
}

#[test]
fn a_paragraph_in_a_notice_is_control_text_at_the_line_height() {
    let drawn = pitch(|ui| {
        molecules::notice(ui, Tone::Neutral, None, |ui| ui.add(Paragraph::new(LONG)));
    });
    assert_line_height("paragraph in a notice", drawn, foundations::TEXT_CONTROL);
}
