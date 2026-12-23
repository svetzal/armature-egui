//! The tones of the design system and the status badge.

use crate::foundations::{self, Palette};
use egui::{Response, Stroke, Ui};

/// The tone of feedback in a [`status`] or a [`crate::molecules::notice`]. Tone supports words; it never carries meaning alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// Guidance or information.
    #[default]
    Neutral,
    /// Something finished as intended.
    Success,
    /// Something needs attention.
    Warning,
    /// Something failed.
    Error,
}

/// A compact status label: short words in a bordered chip, tinted by tone.
///
/// The words carry the meaning; the tone only supports them, so say
/// "Failed", not just a red chip. It is Armature's `status` atom. It shows
/// state and does nothing else: it is not a Tab stop and cannot be clicked.
pub fn status(ui: &mut Ui, label: &str, tone: Tone) -> Response {
    let p = foundations::palette(ui);
    let (ink, fill) = status_colours(tone, p);
    let font = foundations::emphasis(ui, foundations::TEXT_MICRO);
    let line = font.size * foundations::LINE_HEIGHT;
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, ink);
    let inset = egui::vec2(
        foundations::SPACE_INPUT + foundations::BORDER_WIDTH,
        foundations::SPACE_HALF + foundations::BORDER_WIDTH,
    );
    let size = egui::vec2(galley.size().x, line) + inset * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, label));
    ui.painter().rect(
        rect,
        foundations::RADIUS_SMALL,
        fill,
        Stroke::new(foundations::BORDER_WIDTH, p.line),
        egui::StrokeKind::Inside,
    );
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, ink);
    response
}

/// A badge's text colour and surface for each tone, as Armature's
/// `armature-tone-*` classes pair them.
fn status_colours(tone: Tone, p: Palette) -> (egui::Color32, egui::Color32) {
    match tone {
        Tone::Neutral => (p.ink, p.canvas),
        Tone::Success => (p.success_emphasis, p.success_bg),
        Tone::Warning => (p.warning_emphasis, p.warning_bg),
        Tone::Error => (p.error_emphasis, p.error_bg),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_tones_pair_armature_text_and_surface_colours() {
        let p = Palette::LIGHT;
        assert_eq!(status_colours(Tone::Neutral, p), (p.ink, p.canvas));
        assert_eq!(status_colours(Tone::Success, p), (p.success_emphasis, p.success_bg));
        assert_eq!(status_colours(Tone::Warning, p), (p.warning_emphasis, p.warning_bg));
        assert_eq!(status_colours(Tone::Error, p), (p.error_emphasis, p.error_bg));
    }
}
