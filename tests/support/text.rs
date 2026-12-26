//! The text the last frame drew, and the colour and font it was painted in.

// Each test binary includes this file and uses only some of its helpers.
#![allow(dead_code)]

use egui::epaint::{Shape, TextShape};
use egui::{Color32, FontId, FullOutput};

/// Each piece of text `output` draws, in painting order.
pub fn texts(output: &FullOutput) -> impl Iterator<Item = &TextShape> {
    output.shapes.iter().filter_map(|clipped| match &clipped.shape {
        Shape::Text(text) => Some(text),
        _ => None,
    })
}

/// The first text `output` draws that reads exactly `words`.
#[track_caller]
pub fn find<'o>(output: &'o FullOutput, words: &str) -> &'o TextShape {
    texts(output)
        .find(|text| text.galley.text() == words)
        .unwrap_or_else(|| panic!("{words:?} is drawn"))
}

/// The colour each section of `text` is painted in, by the rule epaint's
/// tessellator follows: the shape's override, or else the section's own
/// colour, with the shape's fallback in place of a placeholder.
pub fn colours(text: &TextShape) -> impl Iterator<Item = Color32> {
    text.galley.job.sections.iter().map(|section| {
        text.override_text_color.unwrap_or(match section.format.color {
            Color32::PLACEHOLDER => text.fallback_color,
            own => own,
        })
    })
}

/// The colour the first section of `text` is painted in.
#[track_caller]
pub fn colour(text: &TextShape) -> Color32 {
    colours(text).next().expect("egui lays drawn words out in at least one section")
}

/// The font of the first section of `text`.
pub fn font(text: &TextShape) -> &FontId {
    &text.galley.job.sections[0].format.font_id
}
