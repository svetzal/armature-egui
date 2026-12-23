//! Notices and results: messages in the page, in a tone.

use crate::a11y::BoundedScope as _;
use crate::atoms::{self, Tone};
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use egui::{Color32, FontId, Rect, RichText, Role, Sense, Ui, accesskit};

fn cue_colour(tone: Tone, p: Palette) -> Color32 {
    match tone {
        Tone::Neutral | Tone::Success => p.accent,
        Tone::Warning => p.warning_emphasis,
        Tone::Error => p.error_emphasis,
    }
}

/// The tone words a success, warning or error [`notice`] starts with, for
/// assistive technology only. [`NoticeWords::ENGLISH`] is the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoticeWords<'a> {
    /// A success notice's. Default "Success".
    pub success: &'a str,
    /// A warning notice's. Default "Warning".
    pub warning: &'a str,
    /// An error notice's. Default "Error".
    pub error: &'a str,
}

impl NoticeWords<'static> {
    /// Armature's default words, in English.
    pub const ENGLISH: Self = Self {
        success: "Success",
        warning: "Warning",
        error: "Error",
    };
}

impl Default for NoticeWords<'static> {
    fn default() -> Self {
        Self::ENGLISH
    }
}

impl<'a> NoticeWords<'a> {
    /// The words for `tone`; a neutral notice has none.
    pub(crate) fn of(&self, tone: Tone) -> Option<&'a str> {
        match tone {
            Tone::Neutral => None,
            Tone::Success => Some(self.success),
            Tone::Warning => Some(self.warning),
            Tone::Error => Some(self.error),
        }
    }
}

/// A notice's tone icon and its colour; a neutral notice has none.
fn tone_icon(tone: Tone, p: Palette) -> Option<(Icon, Color32)> {
    match tone {
        Tone::Neutral => None,
        Tone::Success => Some((Icon::CircleCheck, p.success_emphasis)),
        Tone::Warning => Some((Icon::TriangleAlert, p.warning_emphasis)),
        Tone::Error => Some((Icon::CircleAlert, p.error_emphasis)),
    }
}

/// Feedback with an optional title, marked by a rule in its tone's colour:
/// Armature's `notice` molecule.
///
/// A success, warning or error notice shows its tone icon (circle-check,
/// triangle-alert or circle-alert) in the tone's emphasis colour, centred on
/// the first line, and starts with its tone in words, "Success", "Warning"
/// or "Error", for assistive technology only, titled or not, so the tone
/// never rests on colour. A neutral notice has neither. `contents` draws the
/// body and its value is returned, so a notice can carry recovery actions.
/// [`notice_with_words`] takes the tone words in another language.
pub fn notice<R>(
    ui: &mut Ui,
    tone: Tone,
    title: Option<&str>,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    notice_with_words(ui, tone, title, &NoticeWords::ENGLISH, contents)
}

/// A [`notice`] whose tone words are `words`.
pub fn notice_with_words<R>(
    ui: &mut Ui,
    tone: Tone,
    title: Option<&str>,
    words: &NoticeWords<'_>,
    contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let p = foundations::palette(ui);
    let inset = foundations::SPACE_TEXT + foundations::CUE_WIDTH;
    let margin = egui::Margin {
        left: foundations::margin(inset),
        right: foundations::margin(foundations::SPACE_TEXT),
        top: foundations::margin(foundations::SPACE_NOTICE),
        bottom: foundations::margin(foundations::SPACE_NOTICE),
    };
    let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
    let shown = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.style_mut().override_font_id = Some(FontId::proportional(foundations::TEXT_CONTROL));
        let body = |ui: &mut Ui| {
            if let Some(words) = words.of(tone) {
                // The tone in words, ahead of the title and content, for
                // assistive technology only: a point with no ink.
                let at = Rect::from_min_size(ui.cursor().min, egui::Vec2::splat(1.0));
                let said = ui.interact(at, ui.unique_id().with("tone words"), Sense::hover());
                ui.ctx().accesskit_node_builder(said.id, |node| {
                    node.set_role(Role::Label);
                    node.set_label(words);
                    node.set_bounds(crate::a11y::bounds(at));
                });
            }
            if let Some(title) = title {
                ui.label(
                    RichText::new(title)
                        .font(foundations::emphasis(ui, foundations::TEXT_CONTROL))
                        .line_height(Some(line)),
                );
            }
            contents(ui)
        };
        let Some((glyph, colour)) = tone_icon(tone, p) else {
            return body(ui);
        };
        let size = foundations::TEXT_LARGE;
        let top = ui.cursor().min;
        let mark = Rect::from_min_size(
            egui::pos2(top.x, top.y + (line - size) / 2.0),
            egui::Vec2::splat(size),
        );
        icons::paint(ui.painter(), mark, glyph, colour);
        let room = Rect::from_min_max(
            egui::pos2(top.x + size + foundations::SPACE_2, top.y),
            ui.max_rect().right_bottom(),
        );
        let mut inside = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let value = body(&mut inside);
        ui.advance_cursor_after_rect(inside.min_rect().union(mark));
        value
    });
    let rule = Rect::from_min_size(
        shown.response.rect.min,
        egui::vec2(foundations::CUE_WIDTH, shown.response.rect.height()),
    );
    ui.painter().rect_filled(rule, 0.0, cue_colour(tone, p));
    shown.inner
}

/// A [`notice`] that reports the result of something the person did, such
/// as "Record saved": Armature's notice with `result` set.
///
/// It is a live region, so assistive technology announces it whole when it
/// appears or changes: an error is an alert, announced at once, and every
/// other tone a polite status. The tone words, the title and `message` are
/// the words announced, and the region's name, because AccessKit's platform
/// adapters announce a live region's name; `actions` draws anything after
/// the message, such as a recovery action, and its value is returned. A
/// plain [`notice`] is static information, and has no live region even when
/// it is an error.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Tone;
/// use armature_egui::molecules::result_notice;
///
/// result_notice(ui, Tone::Success, Some("Record saved"), "Birch is in the library.", |_| ());
/// # });
/// ```
pub fn result_notice<R>(
    ui: &mut Ui,
    tone: Tone,
    title: Option<&str>,
    message: &str,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    result_notice_with_words(ui, tone, title, message, &NoticeWords::ENGLISH, actions)
}

/// A [`result_notice`] whose tone words are `words`.
pub fn result_notice_with_words<R>(
    ui: &mut Ui,
    tone: Tone,
    title: Option<&str>,
    message: &str,
    words: &NoticeWords<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    let (role, politeness) = if tone == Tone::Error {
        (Role::Alert, accesskit::Live::Assertive)
    } else {
        (Role::Status, accesskit::Live::Polite)
    };
    let said = [words.of(tone), title, Some(message)].into_iter().flatten();
    let said = said.collect::<Vec<_>>().join(" ");
    let region = egui::UiBuilder::new().accessibility_role(role);
    ui.scope_with_bounds(region, |ui| {
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_label(said);
            node.set_live(politeness);
            node.set_live_atomic();
        });
        notice_with_words(ui, tone, title, words, |ui| {
            ui.add(atoms::Paragraph::new(message));
            actions(ui)
        })
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notice_rules_follow_armature_tone_colours() {
        let p = Palette::LIGHT;
        assert_eq!(cue_colour(Tone::Neutral, p), p.accent);
        assert_eq!(cue_colour(Tone::Success, p), p.accent);
        assert_eq!(cue_colour(Tone::Warning, p), p.warning_emphasis);
        assert_eq!(cue_colour(Tone::Error, p), p.error_emphasis);
    }
}
