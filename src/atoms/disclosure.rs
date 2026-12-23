//! The button that opens and closes the content below it.

use super::paint::{focus_ring, paint_chevron};
use crate::foundations;
use egui::{Response, Role, Sense, Ui, WidgetInfo};

/// A disclosure button that shows or hides the content it controls:
/// Armature's `disclosure` atom. [`crate::molecules::collapsible`] draws its
/// button with it.
///
/// The button spans its row, at least the target size tall, with emphasised
/// ink words after a chevron that points to the inline end while collapsed
/// and down while `expanded`. It is reported expanded or collapsed, and
/// controls `content`, the id of the content's [`Ui`], while expanded. It is
/// one Tab stop; Enter, Space and a click report a click, and the caller
/// flips `expanded`.
pub fn disclosure(ui: &mut Ui, words: &str, expanded: bool, content: egui::Id) -> Response {
    let font = foundations::emphasis(ui, foundations::TEXT_CONTROL);
    disclosure_in(ui, words, expanded, content, font)
}

/// A [`disclosure`] whose words are in `font`, such as a trace step's at
/// the normal weight.
pub(crate) fn disclosure_in(
    ui: &mut Ui,
    words: &str,
    expanded: bool,
    content: egui::Id,
    font: egui::FontId,
) -> Response {
    let p = foundations::palette(ui);
    let enabled = ui.is_enabled();
    let ink = if enabled { p.ink } else { p.muted };
    let wrap = (ui.available_width() - DISCLOSURE_INDENT - foundations::SPACE_2).max(0.0);
    let foundations::TextBlock {
        galley,
        height: lines,
    } = foundations::text_block(ui, words, font, ink, wrap);
    let height = (lines + foundations::SPACE_CONTROL * 2.0).max(foundations::target_size(ui));
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, words));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_expanded(expanded);
        if expanded {
            node.push_controlled(content.accesskit_id());
        }
    });
    let painter = ui.painter();
    if enabled && response.hovered() {
        painter.rect_filled(rect, foundations::RADIUS_BASE, p.hover);
    }
    let glyph = foundations::TEXT_LARGE;
    let centre = egui::pos2(rect.left() + foundations::SPACE_2 + glyph / 2.0, rect.center().y);
    let toward = if expanded {
        egui::Vec2::DOWN
    } else {
        egui::Vec2::RIGHT
    };
    // The chevron's square turns about the centre of the icon box.
    paint_chevron(painter, centre, toward, ink);
    painter.galley(
        egui::pos2(rect.left() + DISCLOSURE_INDENT, rect.center().y - lines / 2.0),
        galley,
        ink,
    );
    focus_ring(ui, &response, p);
    response
}

/// Where a disclosure's words start, and its content with them: the inline
/// padding, the icon box and the gap after it.
pub(crate) const DISCLOSURE_INDENT: f32 =
    foundations::SPACE_2 + foundations::TEXT_LARGE + foundations::SPACE_CONTROL;
