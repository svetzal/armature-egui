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

/// The dash and gap length of a dashed boundary.
const DASH: f32 = 3.0;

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
