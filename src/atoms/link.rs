//! Armature's link atom, and the parts other components draw links with.

use super::paint::focus_ring;
use crate::foundations;
use egui::{Key, Rect, Response, Stroke, Ui};

/// A named way to somewhere else: accent words, underlined.
///
/// The words are its accessible name; say where it goes, not "click here".
/// It is a Tab stop at least one target size tall and wide, and draws
/// Armature's focus ring. Enter activates it, as a web link; Space does not.
/// Check [`Response::clicked`] and navigate, or open a URL with
/// [`egui::Context::open_url`].
pub fn link(ui: &mut Ui, label: &str) -> Response {
    let galley = link_galley(ui, label, f32::INFINITY);
    let (rect, response) = ui.allocate_exact_size(link_size(ui, &galley), egui::Sense::click());
    finish_link(ui, rect, response, galley, label)
}

/// A link's words laid out, wrapping at `wrap` wide.
pub(crate) fn link_galley(ui: &Ui, label: &str, wrap: f32) -> std::sync::Arc<egui::Galley> {
    let p = foundations::palette(ui);
    let format = egui::TextFormat {
        font_id: egui::FontId::proportional(foundations::TEXT_BASE),
        color: p.accent,
        underline: Stroke::new(foundations::BORDER_WIDTH, p.accent),
        // Wrapped lines are Armature's line height apart.
        line_height: Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT),
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::single_section(label.to_owned(), format.clone());
    job.wrap.max_width = wrap;
    let galley = ui.painter().layout_job(job.clone());
    let breaks = wrap_spaces(&galley);
    if breaks.is_empty() {
        return galley;
    }
    // A browser draws no underline under the space a line wraps at. The
    // same words in the same font wrap at the same places, so lay them out
    // again with those spaces not underlined.
    let bare = egui::TextFormat {
        underline: Stroke::NONE,
        ..format.clone()
    };
    job.text.clear();
    job.sections.clear();
    let mut at = 0;
    for gap in breaks {
        job.append(&label[at..gap.start], 0.0, format.clone());
        job.append(&label[gap.clone()], 0.0, bare.clone());
        at = gap.end;
    }
    job.append(&label[at..], 0.0, format);
    ui.painter().layout_job(job)
}

/// The byte ranges of the spaces that end each wrapped line of `galley` but
/// the last.
fn wrap_spaces(galley: &egui::Galley) -> Vec<std::ops::Range<usize>> {
    let text = galley.text();
    let starts: Vec<usize> = text.char_indices().map(|(at, _)| at).chain([text.len()]).collect();
    let mut breaks = Vec::new();
    let mut chars = 0;
    for row in &galley.rows {
        let end = chars + row.glyphs.len();
        if !row.ends_with_newline && end < starts.len() - 1 {
            let spaces =
                row.glyphs.iter().rev().take_while(|glyph| glyph.chr.is_whitespace()).count();
            if spaces > 0 {
                breaks.push(starts[end - spaces]..starts[end]);
            }
        }
        chars = end + usize::from(row.ends_with_newline);
    }
    breaks
}

/// The size a link with these words takes: its words, at least a line and
/// the target size.
pub(crate) fn link_size(ui: &Ui, galley: &egui::Galley) -> egui::Vec2 {
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    egui::vec2(galley.size().x, galley.size().y.max(line))
        .max(egui::Vec2::splat(foundations::target_size(ui)))
}

/// Make `response`, a click in `rect`, the link `label`: its role, Enter
/// and not Space, the pointing hand, its words and the focus ring.
pub(crate) fn finish_link(
    ui: &Ui,
    rect: Rect,
    mut response: Response,
    galley: std::sync::Arc<egui::Galley>,
    label: &str,
) -> Response {
    let p = foundations::palette(ui);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, ui.is_enabled(), label));
    activate_as_link(ui, &mut response);
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let at = egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, p.accent);
    focus_ring(ui, &response, p);
    response
}

/// Let Enter activate a focused link and not Space, as a web link. egui
/// activates any focused widget with either key.
pub(crate) fn activate_as_link(ui: &Ui, response: &mut Response) {
    if response.has_focus() && ui.input(|i| i.key_pressed(Key::Space) && !i.key_pressed(Key::Enter))
    {
        response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
    }
}
