//! Page headings, fields, feedback, choices, rows and empty states composed
//! from atoms.
//!
//! The application owns every value these show: text, selection and theme.
//! Each molecule reports what the person did and changes nothing else.

use crate::atoms::{self, Tone};
use crate::foundations::{self, Palette};
use crate::keys;
use egui::{
    AsIdSalt, Color32, FontId, IdSalt, Key, Modifiers, Rect, Response, RichText, Role, Sense,
    Stroke, ThemePreference, Ui, Widget, WidgetInfo, accesskit,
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
/// icon. The checked choice is a raised thumb. The group follows the WAI-ARIA
/// radio group pattern: it is one Tab stop, on the checked choice; Right and
/// Down move to the next choice and check it, Left and Up to the previous,
/// wrapping at the ends; Space checks the focused choice. Returns the new
/// choice when the person changes it; apply it with
/// [`egui::Context::set_theme`].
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
    // The group is one Tab stop: the focused choice, else the checked one.
    let focused = ui.memory(|memory| {
        THEME_CHOICES.into_iter().find(|choice| memory.has_focus(choice_id(*choice)))
    });
    let mut chosen = None;
    if let Some(from) = focused {
        let steps: Vec<bool> = keys::pressed_alone(ui)
            .into_iter()
            .filter_map(|key| match key {
                Key::ArrowRight | Key::ArrowDown => Some(true),
                Key::ArrowLeft | Key::ArrowUp => Some(false),
                _ => None,
            })
            .collect();
        if !steps.is_empty() {
            let next = steps.into_iter().fold(from, step);
            chosen = Some(next);
            keys::hold_focus(ui);
            ui.memory_mut(|memory| memory.request_focus(choice_id(next)));
        }
    }
    // A widget that has the focus but cannot take it loses it, so the choice
    // the arrows moved to is the Tab stop from this frame on.
    let tab_stop = chosen.or(focused).unwrap_or(current);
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
        let sense = if choice == tab_stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let response = ui.interact(rect, choice_id(choice), sense);
        response.widget_info(|| {
            WidgetInfo::selected(
                Role::RadioButton,
                ui.is_enabled(),
                current == choice,
                format!("{}: {name}", labels.legend),
            )
        });
        if response.clicked() {
            response.request_focus();
            chosen = Some(choice);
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

/// A selectable row with a label and an optional secondary line: Armature's
/// `list_row`.
///
/// The row is one single-select listbox option named by its label, which
/// reports whether it is selected. Place rows in a [`Ui`] whose
/// accessibility role is a list box, named for what it lists, as
/// [`crate::templates::ListInspector`] does. A selected row has the selected
/// surface and an accent bar along its leading edge, so selection never rests
/// on colour alone. The secondary line describes the row. Each row ends in a
/// one-point divider.
///
/// The row is at least [`foundations::ROW_HEIGHT`] tall, divider included,
/// and grows with its text, which wraps: a row with a secondary line is 61
/// points tall. The label is [`foundations::TEXT_CONTROL`] at the emphasis
/// weight; the secondary line is muted [`foundations::TEXT_MICRO`]. The focus
/// ring sits inside the row and covers the selected bar.
///
/// The caller owns selection: check [`Response::clicked`] and pass the new
/// state back on the next frame. Give each row an `id_salt` drawn from the
/// record it shows, so focus follows the record when the list changes.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::ListRow;
///
/// let listbox = egui::UiBuilder::new()
///     .accessibility_role(egui::accesskit::Role::ListBox)
///     .accessibility_label("Trees");
/// ui.scope_builder(listbox, |ui| {
///     let row = ListRow::new("alder", "Alder").secondary("Wet ground").selected(true);
///     if ui.add(row).clicked() {
///         // Select the alder.
///     }
/// });
/// # });
/// ```
#[must_use = "add the row with `ui.add(row)`"]
pub struct ListRow<'a> {
    id_salt: IdSalt,
    label: &'a str,
    secondary: Option<&'a str>,
    selected: bool,
    tab_stop: bool,
}

impl<'a> ListRow<'a> {
    /// A row named `label`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            secondary: None,
            selected: false,
            tab_stop: true,
        }
    }

    /// Whether Tab can reach the row. A list that is one Tab stop makes
    /// only one row reachable and moves the focus between rows itself.
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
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
    /// Returns the row's response. Its rectangle includes the divider.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let width = ui.available_width();
        let text_width = (width - foundations::SPACE_4 * 2.0).max(0.0);
        let label_font = foundations::emphasis(ui, foundations::TEXT_CONTROL);
        let lines: Vec<_> =
            std::iter::once(text_block(ui, self.label, label_font, p.ink, text_width))
                .chain(self.secondary.map(|text| {
                    let font = FontId::proportional(foundations::TEXT_MICRO);
                    text_block(ui, text, font, p.muted, text_width)
                }))
                .collect();
        let text_height: f32 = lines.iter().map(|line| line.height).sum();
        let height = (text_height + foundations::SPACE_3 * 2.0 + foundations::BORDER_WIDTH)
            .max(foundations::ROW_HEIGHT);
        let (_, rect) = ui.allocate_space(egui::vec2(width, height));
        let sense = if self.tab_stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let response = ui.interact(rect, ui.make_persistent_id(self.id_salt), sense);
        response
            .widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, ui.is_enabled(), self.label));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_selected(self.selected);
            if let Some(secondary) = self.secondary {
                node.set_description(secondary);
            }
        });
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let fill = if self.selected {
                p.selected
            } else if response.hovered() || response.has_focus() {
                p.hover
            } else {
                Color32::TRANSPARENT
            };
            painter.rect_filled(rect, 0.0, fill);
            let divider_top = rect.bottom() - foundations::BORDER_WIDTH;
            if self.selected {
                let cue = Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.left() + foundations::CUE_WIDTH, divider_top),
                );
                painter.rect_filled(cue, 0.0, p.accent);
            }
            let divider = Rect::from_min_max(egui::pos2(rect.left(), divider_top), rect.max);
            painter.rect_filled(divider, 0.0, p.line);
            let mut top = rect.top() + (divider_top - rect.top() - text_height) / 2.0;
            for line in lines {
                painter.galley(
                    egui::pos2(rect.left() + foundations::SPACE_4, top),
                    line.galley,
                    p.ink,
                );
                top += line.height;
            }
            if response.has_focus() {
                painter.rect_stroke(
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

/// Laid-out text and the height Armature's line height gives it.
struct TextBlock {
    galley: Arc<egui::Galley>,
    height: f32,
}

/// Wrapping text at Armature's line height. The height is exact, where the
/// galley's own height is rounded to whole pixels.
fn text_block(ui: &Ui, text: &str, font_id: FontId, colour: Color32, width: f32) -> TextBlock {
    let line_height = font_id.size * foundations::LINE_HEIGHT;
    let format = egui::TextFormat {
        line_height: Some(line_height),
        font_id,
        color: colour,
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::single_section(text.into(), format);
    job.wrap.max_width = width;
    let galley = ui.painter().layout_job(job);
    // A row count is small, so it is exact as a float.
    #[allow(clippy::cast_precision_loss)]
    let height = galley.rows.len() as f32 * line_height;
    TextBlock { galley, height }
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

/// Labelled facts about one record, added by the closure given to [`facts`].
pub struct Facts<'u> {
    ui: &'u mut Ui,
}

impl Facts<'_> {
    /// A fact whose value is words.
    pub fn text(&mut self, label: &str, value: &str) {
        self.fact(label, |ui| {
            ui.add(egui::Label::new(value).wrap());
        });
    }

    /// A fact whose value `contents` draws, such as an [`atoms::badge`].
    /// Text in it is emphasised. Returns what `contents` returns.
    pub fn fact<R>(&mut self, label: &str, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let p = foundations::palette(self.ui);
        self.ui
            .scope_builder(egui::UiBuilder::new().accessibility_role(Role::Group), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.scope_builder(egui::UiBuilder::new().accessibility_role(Role::Term), |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(label)
                                .size(foundations::TEXT_SMALL)
                                .line_height(Some(
                                    foundations::TEXT_SMALL * foundations::LINE_HEIGHT,
                                ))
                                .color(p.muted),
                        )
                        .wrap(),
                    );
                });
                ui.scope_builder(
                    egui::UiBuilder::new().accessibility_role(Role::Definition),
                    |ui| {
                        let font = foundations::emphasis(ui, foundations::TEXT_BASE);
                        let style = ui.style_mut();
                        style.override_font_id = Some(font);
                        style.visuals.override_text_color = Some(p.ink);
                        contents(ui)
                    },
                )
                .inner
            })
            .inner
    }
}

/// A list of labelled facts: each label small and muted, each value
/// emphasised beneath it. It is a description list for assistive
/// technology, each label a term and each value its definition.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, Tone};
/// use armature_egui::molecules::facts;
///
/// facts(ui, |list| {
///     list.text("Identifier", "R-001");
///     list.fact("State", |ui| atoms::badge(ui, "Available", Tone::Success));
/// });
/// # });
/// ```
pub fn facts<R>(ui: &mut Ui, add: impl FnOnce(&mut Facts<'_>) -> R) -> R {
    // A browser's 1em margin above and below a description list.
    foundations::gap(ui, foundations::TEXT_BASE);
    let inner = ui
        .scope_builder(egui::UiBuilder::new().accessibility_role(Role::DescriptionList), |ui| {
            ui.spacing_mut().item_spacing.y = foundations::SPACE_DETAIL;
            add(&mut Facts { ui })
        })
        .inner;
    foundations::gap(ui, foundations::TEXT_BASE);
    inner
}

/// The words of a [`record_header`]: the record's title and optional context
/// and status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "pass the header to `record_header`"]
pub struct RecordHeader<'a> {
    /// The record's name, exposed as a level 2 heading.
    pub title: &'a str,
    /// Small muted words beneath the title, such as an identifier.
    pub context: Option<&'a str>,
    /// The record's state in words, drawn as a neutral [`atoms::badge`].
    pub status: Option<&'a str>,
}

impl<'a> RecordHeader<'a> {
    /// A header with only a title.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            context: None,
            status: None,
        }
    }

    /// Small muted words beneath the title, such as an identifier.
    pub fn context(mut self, context: &'a str) -> Self {
        self.context = Some(context);
        self
    }

    /// The record's state in words.
    pub fn status(mut self, status: &'a str) -> Self {
        self.status = Some(status);
        self
    }
}

/// The head of one record's details: its title, context and status on the
/// leading side, `actions` on the trailing side, and a divider beneath.
///
/// Returns what `actions` returns. It has no inline inset, so it lines up
/// with the content of the panel or inspector that holds it.
pub fn record_header<R>(
    ui: &mut Ui,
    header: &RecordHeader<'_>,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    let p = foundations::palette(ui);
    let block = foundations::margin(foundations::SPACE_PANEL);
    let shown = egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(0, block))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let title = ui.add(
                        egui::Label::new(
                            RichText::new(header.title)
                                .font(foundations::emphasis(ui, foundations::TEXT_HEADING))
                                .line_height(Some(
                                    foundations::TEXT_HEADING * foundations::LINE_HEIGHT,
                                ))
                                .color(p.ink),
                        )
                        .wrap(),
                    );
                    expose_heading(ui, &title, header.title, 2);
                    if let Some(context) = header.context {
                        ui.add_space(foundations::SPACE_1);
                        ui.add(
                            egui::Label::new(
                                RichText::new(context)
                                    .size(foundations::TEXT_SMALL)
                                    .line_height(Some(
                                        foundations::TEXT_SMALL * foundations::LINE_HEIGHT,
                                    ))
                                    .color(p.muted),
                            )
                            .wrap(),
                        );
                        ui.add_space(foundations::SPACE_1);
                    }
                    if let Some(status) = header.status {
                        atoms::badge(ui, status, Tone::Neutral);
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), actions).inner
            })
            .inner
        });
    let edge = shown.response.rect;
    ui.painter().line_segment(
        [edge.left_bottom(), edge.right_bottom()],
        Stroke::new(foundations::BORDER_WIDTH, p.line),
    );
    ui.add_space(foundations::BORDER_WIDTH);
    shown.inner
}

/// The page state and words of a [`pagination`]. The application owns the
/// page state; the defaults for the words are Armature's.
#[must_use = "pass the pagination to `pagination`"]
pub struct Pagination<'a> {
    page: usize,
    pages: usize,
    first: usize,
    last: usize,
    total: usize,
    page_size: usize,
    page_sizes: &'a [usize],
    label: &'a str,
    previous_label: &'a str,
    next_label: &'a str,
    page_size_label: &'a str,
    range_label: Box<dyn Fn(usize, usize, usize) -> String + 'a>,
}

impl<'a> Pagination<'a> {
    /// The number of records across every page.
    pub(crate) fn total(&self) -> usize {
        self.total
    }

    /// Page `page` of `pages`, showing records `first` to `last` of `total`.
    /// Pass page 1 of 1 and the range 0 to 0 when there are no results.
    pub fn new(page: usize, pages: usize, first: usize, last: usize, total: usize) -> Self {
        Self {
            page,
            pages,
            first,
            last,
            total,
            page_size: 0,
            page_sizes: &[],
            label: "Table pages",
            previous_label: "Previous",
            next_label: "Next",
            page_size_label: "Records per page",
            range_label: Box::new(|first, last, total| {
                format!("{}–{} of {}", group_digits(first), group_digits(last), group_digits(total))
            }),
        }
    }

    /// Offer these page sizes, with `page_size` chosen, in a labelled select.
    pub fn page_sizes(mut self, page_sizes: &'a [usize], page_size: usize) -> Self {
        self.page_sizes = page_sizes;
        self.page_size = page_size;
        self
    }

    /// The name of the page controls as a group. Default "Table pages".
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// The previous-page button's words. Default "Previous".
    pub fn previous_label(mut self, label: &'a str) -> Self {
        self.previous_label = label;
        self
    }

    /// The next-page button's words. Default "Next".
    pub fn next_label(mut self, label: &'a str) -> Self {
        self.next_label = label;
        self
    }

    /// The page-size select's label. Default "Records per page".
    pub fn page_size_label(mut self, label: &'a str) -> Self {
        self.page_size_label = label;
        self
    }

    /// The range, as a function of the first, last and total record numbers,
    /// so a translation controls word order and grouping. Default
    /// "26–50 of 2,000".
    pub fn range_label(mut self, label: impl Fn(usize, usize, usize) -> String + 'a) -> Self {
        self.range_label = Box::new(label);
        self
    }
}

/// What the person asked a [`pagination`] to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaginationIntent {
    /// Show this page.
    Page(usize),
    /// Show this many records on each page.
    PageSize(usize),
}

/// Named page controls with the range they show: Armature's `pagination`.
///
/// The range ("1–25 of 200") is a polite live region. Previous and Next are
/// [`atoms::button`]s, disabled on the first and last page. With page sizes,
/// a select labelled "Records per page" offers them. Each control is its own
/// Tab stop. Returns the page or page size the person chose.
pub fn pagination(ui: &mut Ui, pagination: &Pagination<'_>) -> Option<PaginationIntent> {
    let p = foundations::palette(ui);
    let group = egui::UiBuilder::new()
        .accessibility_role(Role::Navigation)
        .accessibility_label(pagination.label);
    ui.scope_builder(group, |ui| {
        let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(
            foundations::margin(foundations::SPACE_4),
            foundations::margin(foundations::SPACE_DETAIL),
        ));
        let drawn = frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.style_mut().override_font_id = Some(FontId::proportional(foundations::TEXT_SMALL));
            ui.horizontal(|ui| page_controls(ui, pagination, p)).inner
        });
        let edge = drawn.response.rect;
        ui.painter().line_segment(
            [edge.left_top(), edge.right_top()],
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
        drawn.inner
    })
    .inner
}

/// The range, the page-size select, Previous and Next, spread across the
/// row with equal space between them, as Armature's `space-between` does.
/// They are drawn in reading order, so Tab meets them in the order they are
/// read; their widths come from the previous frame.
fn page_controls(ui: &mut Ui, pagination: &Pagination<'_>, p: Palette) -> Option<PaginationIntent> {
    let widths_id = ui.make_persistent_id("pagination-widths");
    let widths: Vec<f32> = ui.data(|data| data.get_temp(widths_id)).unwrap_or_default();
    let gaps = widths.len().saturating_sub(1).max(1);
    // At most four controls: the count is exact as a float.
    #[allow(clippy::cast_precision_loss)]
    let gap = ((ui.available_width() - widths.iter().sum::<f32>()) / gaps as f32)
        .max(foundations::SPACE_3);
    ui.spacing_mut().item_spacing.x = 0.0;
    let mut drawn = Vec::with_capacity(4);
    let mut intent = None;
    let mut item = |ui: &mut Ui, draw: &mut dyn FnMut(&mut Ui)| {
        if !drawn.is_empty() {
            ui.add_space(gap);
        }
        let start = ui.cursor().left();
        draw(ui);
        drawn.push(ui.min_rect().right() - start);
    };
    let range = (pagination.range_label)(pagination.first, pagination.last, pagination.total);
    item(ui, &mut |ui| {
        let shown = ui.label(RichText::new(&range).color(p.muted));
        ui.ctx().accesskit_node_builder(shown.id, |node| announce(node, &range));
    });
    if !pagination.page_sizes.is_empty() {
        item(ui, &mut |ui| {
            if let Some(size) = page_size_select(ui, pagination, p) {
                intent = Some(PaginationIntent::PageSize(size));
            }
        });
    }
    ui.spacing_mut().button_padding.x = foundations::SPACE_DETAIL;
    let pages = [
        (
            pagination.page > 1,
            pagination.previous_label,
            pagination.page.saturating_sub(1),
        ),
        (pagination.page < pagination.pages, pagination.next_label, pagination.page + 1),
    ];
    for (enabled, label, page) in pages {
        item(ui, &mut |ui| {
            let clicked = ui.push_id(label, |ui| page_button(ui, label, enabled, p)).inner;
            if clicked {
                intent = Some(PaginationIntent::Page(page));
            }
        });
    }
    let changed = drawn.len() != widths.len()
        || drawn.iter().zip(&widths).any(|(now, before)| (now - before).abs() > 0.5);
    if changed {
        ui.data_mut(|data| data.insert_temp(widths_id, drawn));
        ui.ctx().request_discard("pagination controls measured");
    }
    intent
}

/// Previous or Next. A disabled button that has the focus keeps it, so
/// pressing Next onto the last page leaves the focus where it was: it is
/// drawn and reported as disabled, and pressing it does nothing. Returns
/// whether an enabled button was pressed.
fn page_button(ui: &mut Ui, label: &str, enabled: bool, p: Palette) -> bool {
    let id = ui.next_auto_id();
    if enabled {
        return atoms::button(ui, label, atoms::ButtonVariant::Secondary).clicked();
    }
    if ui.memory(|memory| memory.has_focus(id)) {
        let held = atoms::disabled_button(ui, label, p);
        atoms::focus_ring(ui, &held, p);
    } else {
        ui.add_enabled_ui(false, |ui| atoms::button(ui, label, atoms::ButtonVariant::Secondary));
    }
    false
}

/// The labelled page-size select.
fn page_size_select(ui: &mut Ui, pagination: &Pagination<'_>, p: Palette) -> Option<usize> {
    let label = ui.label(RichText::new(pagination.page_size_label).color(p.muted));
    ui.add_space(foundations::SPACE_2);
    let choice = pagination.page_sizes.iter().position(|size| *size == pagination.page_size);
    let words: Vec<String> = pagination.page_sizes.iter().map(ToString::to_string).collect();
    select(ui, "page-size", label.id, &words, choice.unwrap_or(0), p)
        .map(|index| pagination.page_sizes[index])
}

/// What a closed select does with a key, or an open one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectKey {
    /// Show the options with this one active.
    Open(usize),
    /// Make this option active.
    Activate(usize),
    /// Choose the active option and close.
    Choose,
    /// Choose the active option, close, and let the key move the focus on.
    Leave,
    /// Close without choosing.
    Close,
}

/// How a select answers one unmodified key, as the WAI-ARIA select-only
/// combobox pattern defines it, or `None` for a key it leaves alone.
fn select_key(key: Key, open: Option<usize>, chosen: usize, last: usize) -> Option<SelectKey> {
    match (open, key) {
        (None, Key::ArrowDown | Key::ArrowUp | Key::Enter | Key::Space) => {
            Some(SelectKey::Open(chosen))
        }
        (None, Key::Home) => Some(SelectKey::Open(0)),
        (None, Key::End) => Some(SelectKey::Open(last)),
        (Some(active), Key::ArrowDown) => Some(SelectKey::Activate((active + 1).min(last))),
        (Some(active), Key::ArrowUp) => Some(SelectKey::Activate(active.saturating_sub(1))),
        (Some(_), Key::Home) => Some(SelectKey::Activate(0)),
        (Some(_), Key::End) => Some(SelectKey::Activate(last)),
        (Some(_), Key::Enter | Key::Space) => Some(SelectKey::Choose),
        (Some(_), Key::Tab) => Some(SelectKey::Leave),
        (Some(_), Key::Escape) => Some(SelectKey::Close),
        _ => None,
    }
}

/// A select's open state: the active option while the options show.
#[derive(Clone, Copy, Debug, Default)]
struct SelectState {
    open: Option<usize>,
    choice: Option<usize>,
}

/// Apply this frame's keys to a focused select.
fn select_keys(ui: &mut Ui, mut state: SelectState, chosen: usize, last: usize) -> SelectState {
    for key in keys::pressed_alone(ui) {
        let Some(action) = select_key(key, state.open, chosen, last) else {
            continue;
        };
        if action != SelectKey::Leave {
            ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
            keys::hold_focus(ui);
        }
        match action {
            SelectKey::Open(active) | SelectKey::Activate(active) => state.open = Some(active),
            SelectKey::Choose | SelectKey::Leave => {
                state.choice = state.open;
                state.open = None;
            }
            SelectKey::Close => state.open = None,
        }
    }
    state
}

/// A select-only combobox: Armature's `<select>`, named by the widget
/// `label`. Returns the index the person chose when it differs from `chosen`.
///
/// Focus stays on the combobox while its options are open, and the active
/// option is its active descendant. Closed, Down, Up, Enter and Space open
/// the options at the chosen one, Home and End at the first and last. Open,
/// Up and Down move through them without wrapping, Home and End go to the
/// ends, Enter and Space choose, Escape closes, and Tab chooses and moves on.
fn select(
    ui: &mut Ui,
    id_salt: &str,
    label: egui::Id,
    options: &[String],
    chosen: usize,
    p: Palette,
) -> Option<usize> {
    let id = ui.make_persistent_id(id_salt);
    let open_id = id.with("open");
    let mut state = SelectState {
        open: ui.data(|data| data.get_temp::<usize>(open_id)),
        choice: None,
    };
    if ui.memory(|memory| memory.has_focus(id)) {
        state = select_keys(ui, state, chosen, options.len().saturating_sub(1));
    }
    let font = FontId::proportional(foundations::TEXT_CONTROL);
    let widest = options
        .iter()
        .map(|words| ui.painter().layout_no_wrap(words.clone(), font.clone(), p.ink).size().x)
        .fold(0.0, f32::max);
    let size = egui::vec2(
        widest + foundations::SPACE_3 * 3.0 + foundations::SPACE_2,
        foundations::CONTROL_HEIGHT_COMPACT,
    );
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let response = ui.interact(rect, id, Sense::click()).labelled_by(label);
    let shown = state.choice.unwrap_or(chosen);
    if response.clicked() {
        response.request_focus();
        state.open = if state.open.is_some() {
            None
        } else {
            Some(shown)
        };
    }
    if ui.memory(|memory| memory.focused().is_some_and(|focused| focused != id)) {
        state.open = None;
    }
    paint_select(ui, &response, &options[shown], &font, p);

    let option_id = |index: usize| id.with(("option", index));
    if let Some(active) = state.open {
        let options = SelectOptions {
            under: rect,
            words: options,
            active,
            shown,
            font: &font,
        };
        let (clicked, area) = select_options(ui, &options, option_id, p);
        if clicked.is_some() {
            state.choice = clicked;
            state.open = None;
            response.request_focus();
        } else if area.clicked_elsewhere() && !response.clicked() {
            state.open = None;
        }
    }

    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::ComboBox);
        node.set_value(options[state.choice.unwrap_or(chosen)].as_str());
        node.set_has_popup(accesskit::HasPopup::Listbox);
        node.set_expanded(state.open.is_some());
        if let Some(active) = state.open {
            node.set_active_descendant(option_id(active).accesskit_id());
        }
    });
    // While the options are open, Escape closes them rather than leaving the
    // select, as egui otherwise would.
    let filter = egui::EventFilter {
        escape: state.open.is_some(),
        ..Default::default()
    };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
    ui.data_mut(|data| match state.open {
        Some(active) => {
            data.insert_temp(open_id, active);
        }
        None => data.remove::<usize>(open_id),
    });
    state.choice.filter(|index| *index != chosen)
}

/// The closed select: its box, chosen words, chevron and focus ring.
fn paint_select(ui: &Ui, response: &Response, words: &str, font: &FontId, p: Palette) {
    let rect = response.rect;
    let painter = ui.painter();
    painter.rect(
        rect,
        foundations::RADIUS_BASE,
        p.paper,
        Stroke::new(foundations::BORDER_WIDTH, p.control_border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.left_center() + egui::vec2(foundations::SPACE_3, 0.0),
        egui::Align2::LEFT_CENTER,
        words,
        font.clone(),
        p.ink,
    );
    let chevron_rect = Rect::from_center_size(
        rect.right_center() - egui::vec2(foundations::SPACE_3 * 1.5, 0.0),
        egui::Vec2::splat(foundations::SPACE_3),
    );
    chevron(ui, chevron_rect, p.ink);
    atoms::focus_ring(ui, response, p);
}

/// What the open options of a select show.
struct SelectOptions<'a> {
    under: Rect,
    words: &'a [String],
    active: usize,
    shown: usize,
    font: &'a FontId,
}

/// The open options in a listbox beneath the select. Returns the option
/// clicked, if any, and the listbox's response.
fn select_options(
    ui: &Ui,
    options: &SelectOptions<'_>,
    option_id: impl Fn(usize) -> egui::Id,
    p: Palette,
) -> (Option<usize>, Response) {
    let mut clicked = None;
    let area = egui::Area::new(option_id(usize::MAX))
        .order(egui::Order::Foreground)
        .fixed_pos(options.under.left_bottom() + egui::vec2(0.0, foundations::SPACE_1))
        .show(ui.ctx(), |ui| {
            let listbox = egui::UiBuilder::new().accessibility_role(Role::ListBox);
            ui.scope_builder(listbox, |ui| {
                egui::Frame::new()
                    .fill(p.paper)
                    .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
                    .corner_radius(foundations::RADIUS_BASE)
                    .inner_margin(foundations::SPACE_1)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let size = egui::vec2(
                            options.under.width() - foundations::SPACE_1 * 2.0,
                            foundations::TARGET_SIZE + foundations::SPACE_1,
                        );
                        for (index, words) in options.words.iter().enumerate() {
                            let (row, _) = ui.allocate_exact_size(size, Sense::hover());
                            // The focus stays on the select: an option is
                            // clickable but never a Tab stop.
                            let option = ui.interact(row, option_id(index), Sense::CLICK);
                            option.widget_info(|| {
                                WidgetInfo::labeled(Role::ListBoxOption, true, words)
                            });
                            ui.ctx().accesskit_node_builder(option.id, |node| {
                                node.set_selected(index == options.shown);
                            });
                            if index == options.active || option.hovered() {
                                ui.painter().rect_filled(row, foundations::RADIUS_BASE, p.hover);
                            }
                            let colour = if index == options.shown {
                                p.accent
                            } else {
                                p.ink
                            };
                            ui.painter().text(
                                row.left_center() + egui::vec2(foundations::SPACE_2, 0.0),
                                egui::Align2::LEFT_CENTER,
                                words,
                                options.font.clone(),
                                colour,
                            );
                            if option.clicked() {
                                clicked = Some(index);
                            }
                        }
                    });
            });
        });
    (clicked, area.response)
}

/// A downward chevron, drawn as vectors so no font glyph is needed.
fn chevron(ui: &Ui, rect: Rect, colour: Color32) {
    let centre = rect.center();
    let half = rect.width().min(rect.height()) * 0.3;
    ui.painter().add(egui::Shape::line(
        vec![
            centre + egui::vec2(-half, -half / 2.0),
            centre + egui::vec2(0.0, half / 2.0),
            centre + egui::vec2(half, -half / 2.0),
        ],
        Stroke::new(1.5, colour),
    ));
}

/// `count` with its digits grouped in threes by commas, as Armature counts.
pub(crate) fn group_digits(count: usize) -> String {
    let digits = count.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// Make `node` a polite, atomic status that assistive technology announces
/// as `text` whenever `text` changes.
pub(crate) fn announce(node: &mut accesskit::Node, text: &str) {
    node.set_role(Role::Status);
    node.set_label(text);
    node.set_live(accesskit::Live::Polite);
    node.set_live_atomic();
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
    fn counts_group_their_digits_in_threes() {
        assert_eq!(group_digits(0), "0");
        assert_eq!(group_digits(999), "999");
        assert_eq!(group_digits(1_234), "1,234");
        assert_eq!(group_digits(50_000), "50,000");
        assert_eq!(group_digits(1_234_567), "1,234,567");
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
