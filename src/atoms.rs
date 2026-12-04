//! Single controls and text treatments that compose nothing else.

use crate::foundations::{self, Palette};
use egui::{Response, RichText, Stroke, Ui};

/// The emphasis of a [`button`], as Armature's `button` atom `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The main action of a region: an accent fill.
    #[default]
    Primary,
    /// A supporting action: a paper surface inside a control boundary.
    Secondary,
}

/// A named action. Its visible words are its accessible name.
///
/// The button is at least one compact control tall and draws Armature's
/// focus ring while it has keyboard focus. Check [`Response::clicked`].
pub fn button(ui: &mut Ui, label: &str, variant: ButtonVariant) -> Response {
    let p = foundations::palette(ui);
    let (fill, ink, border) = match variant {
        ButtonVariant::Primary => (p.accent, p.on_accent, p.accent),
        ButtonVariant::Secondary => (p.paper, p.ink, p.control_border),
    };
    let response = ui.add(
        egui::Button::new(
            RichText::new(label)
                .font(foundations::emphasis(ui, foundations::TEXT_CONTROL))
                .color(ink),
        )
        .fill(fill)
        .stroke(Stroke::new(foundations::BORDER_WIDTH, border))
        .min_size(egui::vec2(foundations::TARGET_SIZE, foundations::CONTROL_HEIGHT_COMPACT)),
    );
    focus_ring(ui, &response, p);
    response
}

/// A contextual label above a heading: small, spaced, upper-case muted text.
///
/// It adds context to the heading it sits above. It is not a heading itself.
pub fn eyebrow(ui: &mut Ui, text: &str) -> Response {
    let p = foundations::palette(ui);
    ui.label(
        RichText::new(text.to_uppercase())
            .font(foundations::emphasis(ui, foundations::TEXT_EYEBROW))
            .extra_letter_spacing(foundations::TRACKING_EYEBROW)
            .color(p.muted),
    )
}

/// Draw Armature's focus ring outside a widget that has keyboard focus.
pub(crate) fn focus_ring(ui: &Ui, response: &Response, p: Palette) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(foundations::FOCUS_OFFSET),
            foundations::RADIUS_BASE + foundations::FOCUS_OFFSET,
            Stroke::new(foundations::FOCUS_WIDTH, p.focus),
            egui::StrokeKind::Outside,
        );
    }
}
