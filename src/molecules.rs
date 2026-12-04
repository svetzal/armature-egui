//! Page headings, fields, feedback, choices, rows and empty states composed
//! from atoms.
//!
//! The application owns every value these show: text, selection and theme.
//! Each molecule reports what the person did and changes nothing else.

use crate::atoms;
use crate::foundations::{self, Palette};
use egui::{
    AsIdSalt, Color32, FontId, IdSalt, Rect, Response, RichText, Role, Sense, Stroke,
    ThemePreference, Ui, Widget, WidgetInfo, accesskit,
};
use std::sync::Arc;

/// The words of a [`page_heading`]: its title and optional context.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "pass the heading to `page_heading`"]
pub struct PageHeading<'a> {
    /// The page's title, exposed as a level 1 heading.
    pub title: &'a str,
    /// Context above the title, drawn as an [`atoms::eyebrow`].
    pub eyebrow: Option<&'a str>,
    /// A muted sentence beneath the title.
    pub description: Option<&'a str>,
}

impl<'a> PageHeading<'a> {
    /// A heading with only a title.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            eyebrow: None,
            description: None,
        }
    }

    /// Context above the title.
    pub fn eyebrow(mut self, eyebrow: &'a str) -> Self {
        self.eyebrow = Some(eyebrow);
        self
    }

    /// A muted sentence beneath the title.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
}

/// A page's title, with an optional eyebrow and description, and its actions.
///
/// The title is exposed to assistive technology as a level 1 heading; the
/// eyebrow adds context and is not a heading. `actions` draws the page's
/// actions or status at the trailing edge, and its value is returned. Pass
/// `|_| ()` for a page without actions.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant};
/// use armature_egui::molecules::{PageHeading, page_heading};
///
/// let heading = PageHeading::new("Overview").eyebrow("Library");
/// let add = page_heading(ui, &heading, |ui| {
///     atoms::button(ui, "Add record", ButtonVariant::Primary).clicked()
/// });
/// # let _ = add;
/// # });
/// ```
pub fn page_heading<R>(
    ui: &mut Ui,
    heading: &PageHeading<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    let p = foundations::palette(ui);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
            if let Some(eyebrow) = heading.eyebrow {
                atoms::eyebrow(ui, eyebrow);
            }
            let title = ui.add(
                egui::Label::new(
                    RichText::new(heading.title)
                        .font(foundations::emphasis(ui, foundations::TEXT_PAGE_HEADING)),
                )
                .wrap(),
            );
            expose_heading(ui, &title, heading.title, 1);
            if let Some(description) = heading.description {
                ui.add(egui::Label::new(RichText::new(description).color(p.muted)).wrap());
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), actions).inner
    })
    .inner
}

/// Expose a text label to assistive technology as a heading of `level`.
pub(crate) fn expose_heading(ui: &Ui, response: &Response, title: &str, level: usize) {
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::Heading);
        node.set_level(level);
        node.set_label(title);
    });
}

/// A labelled single-line text control with an optional hint and error.
///
/// The visible label names the control for assistive technology. The hint
/// stays visible beneath the control; the error appears beneath it in the
/// error emphasis colour, and the control reports itself invalid. Both
/// describe the control. A placeholder is example text inside an empty
/// control and never replaces the hint.
///
/// The control fills the width the surrounding layout gives it. Constrain it
/// with [`Ui::set_max_width`] or a column. Its [`egui::Id`] comes from the
/// `id_salt` and the parent [`Ui`], so focus and cursor survive redraws.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::Field;
///
/// let mut name = String::new();
/// let error = name.is_empty().then_some("Enter a name.");
/// let response = ui.add(
///     Field::new("name", "Name", &mut name)
///         .hint("Use the name people know it by.")
///         .error(error),
/// );
/// if response.changed() {
///     // Validate the new value.
/// }
/// # });
/// ```
#[must_use = "add the field with `ui.add(field)`"]
pub struct Field<'a> {
    id_salt: IdSalt,
    label: &'a str,
    value: &'a mut String,
    hint: Option<&'a str>,
    placeholder: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> Field<'a> {
    /// A field named `label` that edits `value`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str, value: &'a mut String) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            value,
            hint: None,
            placeholder: None,
            error: None,
        }
    }

    /// Guidance that stays visible beneath the control.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Example text shown inside the control while it is empty.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// The validation error to show, or `None` when the value is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }
}

impl Widget for Field<'_> {
    /// Returns the text control's response.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        ui.vertical(|ui| {
            let label = ui.label(
                RichText::new(self.label).font(foundations::emphasis(ui, foundations::TEXT_BASE)),
            );
            let mut edit = egui::TextEdit::singleline(self.value)
                .id(id)
                .desired_width(f32::INFINITY)
                .min_size(egui::vec2(0.0, foundations::CONTROL_HEIGHT))
                .margin(egui::Margin::symmetric(
                    foundations::margin(foundations::SPACE_DETAIL),
                    foundations::margin(foundations::SPACE_INPUT),
                ));
            if let Some(placeholder) = self.placeholder {
                edit = edit.hint_text(placeholder);
            }
            let response = ui.add(edit).labelled_by(label.id);
            if self.error.is_some() {
                ui.painter().rect_stroke(
                    response.rect,
                    foundations::RADIUS_BASE,
                    Stroke::new(foundations::BORDER_WIDTH, p.error_emphasis),
                    egui::StrokeKind::Inside,
                );
            }
            atoms::focus_ring(ui, &response, p);
            for (text, colour) in [(self.hint, p.muted), (self.error, p.error_emphasis)] {
                if let Some(text) = text {
                    ui.add(
                        egui::Label::new(
                            RichText::new(text).size(foundations::TEXT_SMALL).color(colour),
                        )
                        .wrap(),
                    );
                }
            }
            let description = [self.hint, self.error].into_iter().flatten().collect::<Vec<_>>();
            ui.ctx().accesskit_node_builder(response.id, |node| {
                if !description.is_empty() {
                    node.set_description(description.join(" "));
                }
                if self.error.is_some() {
                    node.set_invalid(accesskit::Invalid::True);
                }
            });
            response
        })
        .inner
    }
}

/// The tone of feedback. Tone supports words; it never carries meaning alone.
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

fn cue_colour(tone: Tone, p: Palette) -> Color32 {
    match tone {
        Tone::Neutral | Tone::Success => p.accent,
        Tone::Warning => p.warning_emphasis,
        Tone::Error => p.error_emphasis,
    }
}

/// Feedback with an optional title, marked by a rule in its tone's colour.
///
/// Say the tone in words, in the title or the content. `contents` draws the
/// body and its value is returned, so a notice can carry recovery actions.
pub fn notice<R>(
    ui: &mut Ui,
    tone: Tone,
    title: Option<&str>,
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
    let shown = egui::Frame::new().inner_margin(margin).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.style_mut().override_font_id = Some(FontId::proportional(foundations::TEXT_CONTROL));
        if let Some(title) = title {
            ui.label(
                RichText::new(title).font(foundations::emphasis(ui, foundations::TEXT_CONTROL)),
            );
        }
        contents(ui)
    });
    let rule = Rect::from_min_size(
        shown.response.rect.min,
        egui::vec2(foundations::CUE_WIDTH, shown.response.rect.height()),
    );
    ui.painter().rect_filled(rule, 0.0, cue_colour(tone, p));
    shown.inner
}

/// The words of a [`theme_switch`]. The defaults are Armature's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeSwitchLabels<'a> {
    /// What the group chooses. Default "Theme".
    pub legend: &'a str,
    /// The choice that follows the platform. Default "System".
    pub system: &'a str,
    /// The light choice. Default "Light".
    pub light: &'a str,
    /// The dark choice. Default "Dark".
    pub dark: &'a str,
}

impl Default for ThemeSwitchLabels<'_> {
    fn default() -> Self {
        Self {
            legend: "Theme",
            system: "System",
            light: "Light",
            dark: "Dark",
        }
    }
}

const THEME_CHOICES: [ThemePreference; 3] = [
    ThemePreference::System,
    ThemePreference::Light,
    ThemePreference::Dark,
];

/// The choice an arrow key moves to: the next or previous, wrapping at the ends.
fn step(choice: ThemePreference, forward: bool) -> ThemePreference {
    let index = THEME_CHOICES.iter().position(|c| *c == choice).unwrap_or(0);
    let len = THEME_CHOICES.len();
    THEME_CHOICES[if forward {
        (index + 1) % len
    } else {
        (index + len - 1) % len
    }]
}

/// A three-way System, Light or Dark choice on a recessed track.
///
/// Each choice is a radio button named "Theme: Dark" and so on, drawn as an
/// icon. The checked choice is a raised thumb. Left and Right arrows move the
/// choice and the focus, as native radios do. Returns the new choice when the
/// person changes it; apply it with [`egui::Context::set_theme`].
pub fn theme_switch(
    ui: &mut Ui,
    current: ThemePreference,
    labels: &ThemeSwitchLabels<'_>,
) -> Option<ThemePreference> {
    const PAD: f32 = 4.0;
    const GAP: f32 = 2.0;
    const CHOICE: egui::Vec2 = egui::vec2(36.0, foundations::TARGET_SIZE);
    let p = foundations::palette(ui);
    let (_, track) = ui.allocate_space(egui::vec2(
        PAD * 2.0 + CHOICE.x * 3.0 + GAP * 2.0,
        foundations::CONTROL_HEIGHT_COMPACT,
    ));
    ui.painter().rect_filled(track, foundations::RADIUS_PILL, p.recessed);
    let choice_id = |choice: ThemePreference| ui.scope_id().with(("armature-theme-choice", choice));
    let mut chosen = None;
    // Moving the focus to the next choice must not move it again in this frame.
    let mut navigated = false;
    for (index, choice) in THEME_CHOICES.into_iter().enumerate() {
        // Three choices: the index is exact as a float.
        #[allow(clippy::cast_precision_loss)]
        let offset = index as f32 * (CHOICE.x + GAP);
        let rect = Rect::from_min_size(
            egui::pos2(track.left() + PAD + offset, track.center().y - CHOICE.y / 2.0),
            CHOICE,
        );
        let name = match choice {
            ThemePreference::System => labels.system,
            ThemePreference::Light => labels.light,
            ThemePreference::Dark => labels.dark,
        };
        let response = ui.interact(rect, choice_id(choice), Sense::click());
        response.widget_info(|| {
            WidgetInfo::selected(
                Role::RadioButton,
                ui.is_enabled(),
                current == choice,
                format!("{}: {name}", labels.legend),
            )
        });
        if response.clicked() {
            chosen = Some(choice);
        }
        if response.has_focus() && !navigated {
            let forward = ui.input(|input| input.key_pressed(egui::Key::ArrowRight));
            let back = ui.input(|input| input.key_pressed(egui::Key::ArrowLeft));
            if forward != back {
                let next = step(choice, forward);
                chosen = Some(next);
                navigated = true;
                ui.memory_mut(|memory| memory.request_focus(choice_id(next)));
            }
        }
        let checked = chosen.unwrap_or(current) == choice;
        if checked {
            let thumb = rect;
            ui.painter().rect_filled(
                thumb.translate(egui::vec2(0.0, 1.0)),
                foundations::RADIUS_PILL,
                p.shadow,
            );
            ui.painter().rect_filled(thumb, foundations::RADIUS_PILL, p.paper);
            ui.painter().rect_stroke(
                thumb,
                foundations::RADIUS_PILL,
                Stroke::new(foundations::BORDER_WIDTH, p.control_border),
                egui::StrokeKind::Inside,
            );
        } else if response.hovered() {
            ui.painter().rect_filled(rect, foundations::RADIUS_PILL, p.hover);
        }
        theme_icon(
            ui,
            Rect::from_center_size(rect.center(), egui::Vec2::splat(16.0)),
            choice,
            if checked || response.hovered() {
                p.ink
            } else {
                p.muted
            },
        );
        atoms::focus_ring(ui, &response, p);
    }
    chosen.filter(|choice| *choice != current)
}

/// A monitor, a sun or a moon, drawn as vectors so no font glyph is needed.
fn theme_icon(ui: &Ui, rect: Rect, choice: ThemePreference, colour: Color32) {
    let painter = ui.painter();
    let stroke = Stroke::new(1.5, colour);
    let point = |x: f32, y: f32| rect.min + egui::vec2(x * rect.width(), y * rect.height());
    match choice {
        ThemePreference::System => {
            let screen = Rect::from_min_max(point(0.08, 0.12), point(0.92, 0.70));
            painter.rect_stroke(screen, 2.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment([point(0.5, 0.70), point(0.5, 0.92)], stroke);
            painter.line_segment([point(0.3, 0.92), point(0.7, 0.92)], stroke);
        }
        ThemePreference::Light => {
            painter.circle_stroke(rect.center(), rect.width() * 0.19, stroke);
            for index in 0_u8..8 {
                let angle = std::f32::consts::TAU * f32::from(index) / 8.0;
                let direction = egui::vec2(angle.cos(), angle.sin());
                painter.line_segment(
                    [
                        rect.center() + direction * rect.width() * 0.33,
                        rect.center() + direction * rect.width() * 0.46,
                    ],
                    stroke,
                );
            }
        }
        ThemePreference::Dark => {
            for points in [
                [
                    point(0.55, 0.08),
                    point(-0.10, 0.10),
                    point(-0.08, 1.10),
                    point(0.88, 0.72),
                ],
                [
                    point(0.88, 0.72),
                    point(0.35, 0.90),
                    point(0.20, 0.30),
                    point(0.55, 0.08),
                ],
            ] {
                painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                    points,
                    false,
                    Color32::TRANSPARENT,
                    stroke,
                ));
            }
        }
    }
}

/// A selectable row with a label and an optional secondary line.
///
/// The whole row is one button named by its label, which reports whether it
/// is selected (pressed). A selected row has the selected surface and a cue
/// bar along its leading edge, so selection never rests on colour alone. The
/// secondary line describes the row. Long text ends in an ellipsis.
///
/// The caller owns selection: check [`Response::clicked`] and pass the new
/// state back on the next frame. Give each row an `id_salt` drawn from the
/// record it shows, so focus follows the record when the list changes.
#[must_use = "add the row with `ui.add(row)`"]
pub struct ListRow<'a> {
    id_salt: IdSalt,
    label: &'a str,
    secondary: Option<&'a str>,
    selected: bool,
}

impl<'a> ListRow<'a> {
    /// A row named `label`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            secondary: None,
            selected: false,
        }
    }

    /// A second, muted line beneath the label.
    pub fn secondary(mut self, secondary: &'a str) -> Self {
        self.secondary = Some(secondary);
        self
    }

    /// Whether the row shows the selected state.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl Widget for ListRow<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        const INSET: f32 = foundations::SPACE_DETAIL + foundations::CUE_WIDTH;
        let p = foundations::palette(ui);
        let (_, rect) =
            ui.allocate_space(egui::vec2(ui.available_width(), foundations::ROW_HEIGHT));
        let response = ui.interact(rect, ui.make_persistent_id(self.id_salt), Sense::click());
        response.widget_info(|| {
            WidgetInfo::selected(Role::Button, ui.is_enabled(), self.selected, self.label)
        });
        if let Some(secondary) = self.secondary {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_description(secondary);
            });
        }
        if ui.is_rect_visible(rect) {
            let fill = if self.selected {
                p.selected
            } else if response.hovered() {
                p.hover
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, 0.0, fill);
            if self.selected {
                let cue = Rect::from_min_size(
                    rect.min,
                    egui::vec2(foundations::CUE_WIDTH, rect.height()),
                );
                ui.painter().rect_filled(cue, 0.0, p.selected_cue);
            }
            let width = (rect.width() - INSET * 2.0).max(0.0);
            let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
            let lines: Vec<_> = std::iter::once((self.label, foundations::TEXT_BASE, p.ink))
                .chain(self.secondary.map(|text| (text, foundations::TEXT_SMALL, p.muted)))
                .map(|(text, size, colour)| (truncated(ui, text, size, colour, width), colour))
                .collect();
            let height: f32 = lines.iter().map(|(galley, _)| galley.size().y).sum();
            let mut top = rect.center().y - height / 2.0;
            for (galley, colour) in lines {
                let line_height = galley.size().y;
                painter.galley(egui::pos2(rect.left() + INSET, top), galley, colour);
                top += line_height;
            }
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                    egui::StrokeKind::Inside,
                );
            }
        }
        response
    }
}

/// One line of text, cut with an ellipsis to fit `width`.
fn truncated(ui: &Ui, text: &str, size: f32, colour: Color32, width: f32) -> Arc<egui::Galley> {
    let mut job =
        egui::text::LayoutJob::simple(text.into(), FontId::proportional(size), colour, width);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.break_on_newline = false;
    ui.painter().layout_job(job)
}

/// What an empty list, panel or region means, in words, with a way forward.
///
/// `title` says what is missing, in emphasised text; it is not a heading.
/// `explanation` says why, or what would put something here, in muted text.
/// `actions` draws the controls that move on, such as a button that clears a
/// search; pass `|_| ()` for none. Its value is returned. Everything is
/// centred and wraps. The empty state has no surface or border of its own, so
/// it sits on the region that holds it, and it never announces itself: the
/// change that emptied the region does that.
pub fn empty_state<R>(
    ui: &mut Ui,
    title: &str,
    explanation: &str,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    let p = foundations::palette(ui);
    let margin = egui::Margin::symmetric(
        foundations::margin(foundations::SPACE_4),
        foundations::margin(foundations::SPACE_6),
    );
    egui::Frame::new()
        .inner_margin(margin)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                let centred =
                    |text: RichText| egui::Label::new(text).wrap().halign(egui::Align::Center);
                ui.add(centred(
                    RichText::new(title)
                        .font(foundations::emphasis(ui, foundations::TEXT_BASE))
                        .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT))
                        .color(p.ink),
                ));
                ui.add(centred(
                    RichText::new(explanation)
                        .size(foundations::TEXT_CONTROL)
                        .line_height(Some(foundations::TEXT_CONTROL * foundations::LINE_HEIGHT))
                        .color(p.muted),
                ));
                ui.add_space(foundations::SPACE_2);
                actions(ui)
            })
            .inner
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_move_through_the_theme_choices_and_wrap() {
        assert_eq!(step(ThemePreference::System, true), ThemePreference::Light);
        assert_eq!(step(ThemePreference::Light, true), ThemePreference::Dark);
        assert_eq!(step(ThemePreference::Dark, true), ThemePreference::System);
        assert_eq!(step(ThemePreference::System, false), ThemePreference::Dark);
        assert_eq!(step(ThemePreference::Dark, false), ThemePreference::Light);
    }

    #[test]
    fn notice_rules_follow_armature_tone_colours() {
        let p = Palette::LIGHT;
        assert_eq!(cue_colour(Tone::Neutral, p), p.accent);
        assert_eq!(cue_colour(Tone::Success, p), p.accent);
        assert_eq!(cue_colour(Tone::Warning, p), p.warning_emphasis);
        assert_eq!(cue_colour(Tone::Error, p), p.error_emphasis);
    }
}
