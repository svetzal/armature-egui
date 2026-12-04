//! Single controls and text treatments that compose nothing else.

use crate::foundations::{self, Palette};
use egui::{Key, Response, RichText, Stroke, Ui};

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
/// focus ring while it has keyboard focus. Enter and Space activate it, as
/// the WAI-ARIA button pattern defines. Check [`Response::clicked`].
///
/// In a disabled [`Ui`] (see [`Ui::add_enabled_ui`]) it takes Armature's
/// disabled treatment for every variant: the canvas surface, muted words and
/// a dashed boundary. It cannot be focused or clicked.
pub fn button(ui: &mut Ui, label: &str, variant: ButtonVariant) -> Response {
    let p = foundations::palette(ui);
    if !ui.is_enabled() {
        return disabled_button(ui, label, p);
    }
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

/// Armature's disabled button, drawn at full opacity: egui fades a disabled
/// `Ui`, and the treatment is already muted. It is reported as disabled; in
/// an enabled `Ui` it can still hold the focus.
pub(crate) fn disabled_button(ui: &mut Ui, label: &str, p: Palette) -> Response {
    let font = foundations::emphasis(ui, foundations::TEXT_CONTROL);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, p.muted);
    let size = (galley.size() + ui.spacing().button_padding * 2.0)
        .max(egui::vec2(foundations::TARGET_SIZE, foundations::CONTROL_HEIGHT_COMPACT));
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, false, label));
    let mut painter = ui.painter().clone();
    painter.set_opacity(1.0);
    painter.rect_filled(rect, foundations::RADIUS_BASE, p.canvas);
    let edge = rect.shrink(foundations::BORDER_WIDTH / 2.0);
    let outline = [
        edge.left_top(),
        edge.right_top(),
        edge.right_bottom(),
        edge.left_bottom(),
        edge.left_top(),
    ];
    painter.extend(egui::Shape::dashed_line(
        &outline,
        Stroke::new(foundations::BORDER_WIDTH, p.control_border),
        DASH,
        DASH,
    ));
    painter.galley(rect.center() - galley.size() / 2.0, galley, p.muted);
    response
}

/// The tone of feedback in a [`badge`] or a [`crate::molecules::notice`]. Tone supports words; it never carries meaning alone.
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
pub fn badge(ui: &mut Ui, label: &str, tone: Tone) -> Response {
    let p = foundations::palette(ui);
    let (ink, fill) = badge_colours(tone, p);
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
fn badge_colours(tone: Tone, p: Palette) -> (egui::Color32, egui::Color32) {
    match tone {
        Tone::Neutral => (p.ink, p.canvas),
        Tone::Success => (p.success_emphasis, p.success_bg),
        Tone::Warning => (p.warning_emphasis, p.warning_bg),
        Tone::Error => (p.error_emphasis, p.error_bg),
    }
}

/// The dash and gap length of a dashed boundary.
const DASH: f32 = 3.0;

/// A named way to somewhere else: accent words, underlined.
///
/// The words are its accessible name; say where it goes, not "click here".
/// It is a Tab stop at least one target size tall and wide, and draws
/// Armature's focus ring. Enter activates it, as a web link; Space does not.
/// Check [`Response::clicked`] and navigate, or open a URL with
/// [`egui::Context::open_url`].
pub fn link(ui: &mut Ui, label: &str) -> Response {
    let p = foundations::palette(ui);
    let format = egui::TextFormat {
        font_id: egui::FontId::proportional(foundations::TEXT_BASE),
        color: p.accent,
        underline: Stroke::new(foundations::BORDER_WIDTH, p.accent),
        ..Default::default()
    };
    let job = egui::text::LayoutJob::single_section(label.to_owned(), format);
    let galley = ui.painter().layout_job(job);
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    let size = egui::vec2(galley.size().x, line).max(egui::Vec2::splat(foundations::TARGET_SIZE));
    let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, ui.is_enabled(), label));
    if response.has_focus() && ui.input(|i| i.key_pressed(Key::Space) && !i.key_pressed(Key::Enter))
    {
        response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let at = egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, p.accent);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_tones_pair_armature_text_and_surface_colours() {
        let p = Palette::LIGHT;
        assert_eq!(badge_colours(Tone::Neutral, p), (p.ink, p.canvas));
        assert_eq!(badge_colours(Tone::Success, p), (p.success_emphasis, p.success_bg));
        assert_eq!(badge_colours(Tone::Warning, p), (p.warning_emphasis, p.warning_bg));
        assert_eq!(badge_colours(Tone::Error, p), (p.error_emphasis, p.error_bg));
    }
}
