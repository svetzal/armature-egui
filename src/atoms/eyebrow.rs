//! The small label above a heading or a group.

use crate::foundations;
use egui::{Response, RichText, Ui};

/// A contextual label above a heading: small, spaced, upper-case muted text.
///
/// It adds context to the heading it sits above. It is not a heading itself.
pub fn eyebrow(ui: &mut Ui, text: &str) -> Response {
    let muted = foundations::palette(ui).muted;
    eyebrow_in(ui, text, muted)
}

/// An [`eyebrow`] in `colour`, for a surface other than paper.
pub(crate) fn eyebrow_in(ui: &mut Ui, text: &str, colour: egui::Color32) -> Response {
    ui.label(
        RichText::new(text.to_uppercase())
            .font(foundations::emphasis(ui, foundations::TEXT_EYEBROW))
            .extra_letter_spacing(foundations::TRACKING_EYEBROW)
            .line_height(Some(foundations::TEXT_EYEBROW * foundations::LINE_HEIGHT))
            .color(colour),
    )
}
