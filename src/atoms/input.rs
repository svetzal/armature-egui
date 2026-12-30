//! Armature's input atom: one text, number, date or time field, or a
//! textarea.

use super::accessible_name::AccessibleName;
use super::paint::{dashed_outline, focus_ring, full_opacity, invalid_stroke};
use crate::foundations::{self, Palette};
use egui::{AsIdSalt, IdSalt, Key, Response, Role, Sense, Ui, WidgetInfo, accesskit};

/// A single-line text control: Armature's `input` atom.
///
/// It fills the width its layout gives it and is one control tall. Name it
/// with a visible [`label`](super::label()) or an accessible name. Hovering turns its
/// boundary accent; an invalid input has a double-weight error boundary and
/// reports itself invalid. In a disabled [`Ui`] it takes Armature's disabled
/// treatment (canvas surface, muted words, dashed boundary) and is not a Tab
/// stop. For a labelled input with a hint and an error message, use
/// [`crate::molecules::Field`].
#[must_use = "add the input with `ui.add(input)`"]
pub struct Input<'a> {
    id_salt: IdSalt,
    value: &'a mut String,
    name: AccessibleName<'a>,
    placeholder: Option<&'a str>,
    kind: InputType,
    bounds: Bounds<'a>,
    invalid: bool,
    rows: Option<usize>,
    /// Whether Enter leaves a single line with the focus, as in a browser,
    /// where egui's single line gives the focus up.
    enter_keeps_focus: bool,
}

/// An input's `min`, `max` and `step`, as HTML's.
#[derive(Clone, Copy, Debug, Default)]
struct Bounds<'a> {
    min: Option<&'a str>,
    max: Option<&'a str>,
    step: Option<f64>,
}

/// What an [`Input`] holds, as the `type` of Armature's native input: it sets
/// the role assistive technology reports and, for some types, the keys.
///
/// egui draws a date, a time or a date and time in parts, as a browser does,
/// and every other type as a text field. A plain input has no calendar or
/// clock picker; [`crate::organisms::DatePicker`] is a date with a calendar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputType {
    /// Plain text, the default.
    #[default]
    Text,
    /// A password: the characters are hidden.
    Password,
    /// An email address.
    Email,
    /// A web address.
    Url,
    /// A telephone number.
    Tel,
    /// Search words.
    Search,
    /// A number. Up and Down step it by [`Input::step`], one unless set,
    /// within [`Input::min`] and [`Input::max`], when the value is a number.
    Number,
    /// A date, as `2026-12-04`, edited in its parts: year, month and day,
    /// in that order. Each part is a Tab stop. Up and Down change the focused
    /// part and wrap, the year within the years of [`Input::min`] and
    /// [`Input::max`]; digits type into it and move on when it is complete;
    /// Backspace and Delete empty it. While a part is empty, or the parts
    /// make no real date, the value is empty.
    Date,
    /// A time of day on a 24-hour clock, as `14:30` or `14:30:05`, edited in
    /// its parts as [`InputType::Date`] is. It shows seconds when the
    /// value's seconds are not zero, or when [`Input::step`] is not a whole
    /// number of minutes.
    Time,
    /// A date and a time of day, a browser's `datetime-local`, as
    /// `2026-12-04T14:30` or `2026-12-04T14:30:05`, edited in its parts: the
    /// date's, then the time's, as [`InputType::Date`] and
    /// [`InputType::Time`] are. A part wraps without carrying into the next.
    /// The value drops zero seconds.
    DateTime,
}

impl InputType {
    /// The role an input of this type reports.
    fn role(self) -> Role {
        match self {
            Self::Text => Role::TextInput,
            Self::Password => Role::PasswordInput,
            Self::Email => Role::EmailInput,
            Self::Url => Role::UrlInput,
            Self::Tel => Role::PhoneNumberInput,
            Self::Search => Role::SearchInput,
            Self::Number => Role::NumberInput,
            Self::Date => Role::DateInput,
            Self::Time => Role::TimeInput,
            Self::DateTime => Role::DateTimeInput,
        }
    }

    /// Whether `value` lies outside `min` and `max`, as a browser's range
    /// underflow and overflow: a number compared as a number, a date as
    /// `YYYY-MM-DD`, a time as `HH:MM` or `HH:MM:SS` and a date and time as
    /// the two joined by `T`, where no seconds means zero. An empty value, one
    /// that is not of this type, a bound that is not, and the other types
    /// are never out of range.
    ///
    /// ```
    /// use armature_egui::atoms::InputType;
    ///
    /// assert!(InputType::Number.out_of_range("12", Some("1"), Some("10")));
    /// assert!(InputType::Date.out_of_range("2026-01-05", Some("2026-02-01"), None));
    /// assert!(!InputType::Time.out_of_range("9:30", Some("10:00"), None), "not HH:MM");
    /// assert!(!InputType::DateTime.out_of_range("2026-01-05T10:30", None, Some("2026-01-05T10:30:00")));
    /// assert!(!InputType::Time.out_of_range("10:30:00", None, Some("10:30")), "no seconds is zero");
    /// ```
    #[must_use]
    pub fn out_of_range(self, value: &str, min: Option<&str>, max: Option<&str>) -> bool {
        let value = value.trim();
        match self {
            Self::Number => {
                let parse = |text: &str| text.trim().parse::<f64>().ok();
                let Some(number) = parse(value) else {
                    return false;
                };
                min.and_then(parse).is_some_and(|min| number < min)
                    || max.and_then(parse).is_some_and(|max| number > max)
            }
            Self::Date | Self::Time | Self::DateTime => {
                // Well-formed dates and times order as their text does, once
                // a time without seconds has its zero seconds.
                let ordered = |text: &str| {
                    let text = text.trim();
                    self.well_formed(text).then(|| {
                        let short = matches!(self, Self::Time if text.len() == 5)
                            || matches!(self, Self::DateTime if text.len() == 16);
                        if short {
                            format!("{text}:00")
                        } else {
                            text.to_owned()
                        }
                    })
                };
                let Some(value) = ordered(value) else {
                    return false;
                };
                min.and_then(ordered).is_some_and(|min| value < min)
                    || max.and_then(ordered).is_some_and(|max| value > max)
            }
            _ => false,
        }
    }

    /// Whether `text` is a date as `YYYY-MM-DD`, a time as `HH:MM` or
    /// `HH:MM:SS`, or a date and time as the two joined by `T`, for those
    /// types.
    fn well_formed(self, text: &str) -> bool {
        let pattern: &[&str] = match self {
            Self::Date => &["dddd-dd-dd"],
            Self::Time => &["dd:dd", "dd:dd:dd"],
            Self::DateTime => &["dddd-dd-ddTdd:dd", "dddd-dd-ddTdd:dd:dd"],
            _ => &[],
        };
        pattern.iter().any(|pattern| {
            pattern.len() == text.len()
                && pattern.bytes().zip(text.bytes()).all(|(want, got)| match want {
                    b'd' => got.is_ascii_digit(),
                    other => other == got,
                })
        })
    }
}

impl<'a> Input<'a> {
    /// A single-line input that edits `value`.
    pub fn new(id_salt: impl AsIdSalt, value: &'a mut String) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            value,
            name: AccessibleName::None,
            placeholder: None,
            kind: InputType::Text,
            bounds: Bounds::default(),
            invalid: false,
            rows: None,
            enter_keeps_focus: false,
        }
    }

    /// A multiline input of `rows` visible lines that edits `value`:
    /// Armature's `textarea` atom. Enter starts a new line.
    pub fn multiline(id_salt: impl AsIdSalt, value: &'a mut String, rows: usize) -> Self {
        Self {
            rows: Some(rows.max(1)),
            ..Self::new(id_salt, value)
        }
    }

    /// Name the input by a visible label, such as one from [`label`](super::label()).
    pub fn labelled_by(mut self, label: egui::Id) -> Self {
        self.name = AccessibleName::LabelledBy(label);
        self
    }

    /// Name the input for assistive technology only.
    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.name = AccessibleName::Words(name);
        self
    }

    /// Example text shown inside the input while it is empty. It never
    /// replaces a label or a hint.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    /// Hide the characters, as for a password: [`InputType::Password`].
    pub fn password(self) -> Self {
        self.input_type(InputType::Password)
    }

    /// What the input holds. Default [`InputType::Text`]. A multiline input
    /// is always text.
    pub fn input_type(mut self, kind: InputType) -> Self {
        self.kind = kind;
        self
    }

    /// The least value, as HTML's `min`: a number for a number input, a
    /// date or time for those. Up and Down stop at it, and a value below it
    /// is reported invalid to assistive technology, as a browser reports a
    /// range underflow. Armature draws no error border for it; show an error
    /// with [`InputType::out_of_range`].
    pub fn min(mut self, min: &'a str) -> Self {
        self.bounds.min = Some(min);
        self
    }

    /// The greatest value, as HTML's `max`. As [`Input::min`], above.
    pub fn max(mut self, max: &'a str) -> Self {
        self.bounds.max = Some(max);
        self
    }

    /// How far Up and Down step a number input, as HTML's `step`, counted
    /// from [`Input::min`] or else from zero. Default one; a step that is not
    /// above zero is one.
    ///
    /// For a time, as HTML's, the step is in seconds, and a step that is not
    /// a whole number of minutes shows a seconds part.
    pub fn step(mut self, step: f64) -> Self {
        self.bounds.step = Some(step);
        self
    }

    /// Keep the focus on Enter, where egui's single line gives it up as its
    /// submit, for a control that reports Enter itself.
    pub(crate) fn enter_keeps_focus(mut self) -> Self {
        self.enter_keeps_focus = true;
        self
    }

    /// Mark the value invalid. Say why in words beside the input.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl Input<'_> {
    /// The id the input takes when it is added to `ui`.
    pub(crate) fn id(&self, ui: &Ui) -> egui::Id {
        ui.make_persistent_id(self.id_salt)
    }

    /// What the input holds.
    pub(crate) fn value(&self) -> &str {
        self.value
    }
}

impl egui::Widget for Input<'_> {
    /// Returns the text control's response.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        let id = self.id(ui);
        let input_type = if self.rows.is_some() {
            InputType::Text
        } else {
            self.kind
        };
        let stepped = input_type == InputType::Number
            && ui.is_enabled()
            && ui.memory(|memory| memory.has_focus(id))
            && step_number(ui, self.value, &NumberRange::of(self.bounds));
        let parts = match (input_type, self.rows) {
            (InputType::Date, None) => Some(crate::dates::Format::Date),
            (InputType::Time, None) => Some(crate::dates::Format::Time),
            (InputType::DateTime, None) => Some(crate::dates::Format::DateTime),
            _ => None,
        };
        let response = if let Some(format) = parts.filter(|_| ui.is_enabled()) {
            let current = crate::dates::today(ui.ctx()).year();
            let years = crate::dates::Years::of(self.bounds.min, self.bounds.max, current);
            // A time's step is in seconds, as HTML's.
            let seconds = self.bounds.step.is_some_and(|step| step % 60.0 > 0.0);
            crate::segmented::show(ui, id, self.value, format, seconds, years, p)
        } else if ui.is_enabled() {
            // A text area's lines are Armature's line height apart, as its
            // words are laid out by the layouter below.
            let ink = ui
                .visuals()
                .override_text_color
                .unwrap_or_else(|| ui.visuals().widgets.inactive.text_color());
            let mut lines = move |ui: &Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
                let mut job = egui::text::LayoutJob::simple(
                    text.as_str().to_owned(),
                    egui::FontId::proportional(foundations::TEXT_CONTROL),
                    ink,
                    wrap_width,
                );
                job.sections[0].format.line_height =
                    Some(foundations::TEXT_CONTROL * foundations::LINE_HEIGHT);
                ui.fonts_mut(|fonts| fonts.layout_job(job))
            };
            let edit = match self.rows {
                Some(rows) => {
                    egui::TextEdit::multiline(self.value).desired_rows(rows).layouter(&mut lines)
                }
                // A browser centres a single line in an input taller than
                // the line, as an enlarged target's input is.
                None => egui::TextEdit::singleline(self.value)
                    .password(input_type == InputType::Password)
                    .align(egui::Align2::LEFT_CENTER),
            };
            let mut edit = edit
                .id(id)
                .font(egui::FontId::proportional(foundations::TEXT_CONTROL))
                .desired_width(f32::INFINITY)
                .min_size(egui::vec2(
                    0.0,
                    self.rows.map_or(0.0, textarea_height).max(foundations::control_height(ui)),
                ))
                .margin(egui::Margin::symmetric(
                    foundations::margin(foundations::SPACE_DETAIL),
                    foundations::margin(foundations::SPACE_INPUT),
                ));
            if let Some(placeholder) = self.placeholder {
                edit = edit.hint_text(placeholder);
            }
            if self.enter_keeps_focus {
                edit = edit.return_key(None);
            }
            // egui paints the hint in the weak text colour, which Armature
            // has as muted.
            ui.scope(|ui| {
                ui.visuals_mut().weak_text_color = Some(p.muted);
                ui.add(edit)
            })
            .inner
        } else {
            disabled_input(ui, id, self.value, self.rows.unwrap_or(1), p)
        };
        let mut response = response;
        if stepped {
            response.mark_changed();
        }
        if input_type != InputType::Text {
            type_node(ui, response.id, input_type, self.value, self.bounds);
        }
        let response = self.name.apply(ui, response);
        if self.invalid {
            ui.painter().rect_stroke(
                response.rect,
                foundations::RADIUS_BASE,
                invalid_stroke(p),
                egui::StrokeKind::Inside,
            );
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_invalid(accesskit::Invalid::True);
            });
        }
        focus_ring(ui, &response, p);
        response
    }
}

/// What assistive technology learns of an input of `kind` holding `value`:
/// its role, a number's value, bounds and step, and whether the value is out
/// of range.
fn type_node(ui: &Ui, id: egui::Id, kind: InputType, value: &str, bounds: Bounds<'_>) {
    let out_of_range = kind.out_of_range(value, bounds.min, bounds.max);
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_role(kind.role());
        if kind == InputType::Number {
            let range = NumberRange::of(bounds);
            node.set_numeric_value_step(range.step);
            if let Ok(number) = value.trim().parse::<f64>() {
                node.set_numeric_value(number);
            }
            if let Some(min) = range.min {
                node.set_min_numeric_value(min);
            }
            if let Some(max) = range.max {
                node.set_max_numeric_value(max);
            }
        }
        if out_of_range {
            node.set_invalid(accesskit::Invalid::True);
        }
    });
}

/// A number input's bounds and step, as numbers.
struct NumberRange {
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
}

impl NumberRange {
    fn of(bounds: Bounds<'_>) -> Self {
        let parse = |text: &str| text.trim().parse::<f64>().ok();
        Self {
            min: bounds.min.and_then(parse),
            max: bounds.max.and_then(parse),
            step: bounds.step.filter(|step| *step > 0.0).unwrap_or(1.0),
        }
    }

    /// The value one step up or down from `number`, as Armature's contract
    /// sets it: the next value a whole number of steps from the minimum (or
    /// zero), kept within the bounds. A number outside the bounds steps only
    /// toward them, to the nearest such value inside them; a step away
    /// leaves it as it is.
    fn step_from(&self, number: f64, up: bool) -> f64 {
        let base = self.min.unwrap_or(0.0);
        // The greatest value a whole number of steps from the base that is
        // not above `max`.
        let last_under = |max: f64| base + ((max - base) / self.step).floor() * self.step;
        if let Some(max) = self.max.filter(|max| number > *max) {
            return if up { number } else { last_under(max) };
        }
        if let Some(min) = self.min.filter(|min| number < *min) {
            // The minimum is the base, so it is a whole number of steps.
            return if up { min } else { number };
        }
        // Round away the float error in "how many steps", so 0.3 is three
        // steps of 0.1.
        let steps = ((number - base) / self.step * 1e9).round() / 1e9;
        let steps = if up {
            steps.floor() + 1.0
        } else {
            steps.ceil() - 1.0
        };
        let next = base + steps * self.step;
        match (self.min, self.max) {
            (_, Some(max)) if next > max => last_under(max).max(number),
            (Some(min), _) if next < min => min.min(number),
            _ => next,
        }
    }
}

/// `number` as a number input shows it, without float noise such as
/// `0.30000000000000004`.
fn number_words(number: f64) -> String {
    let rounded = (number * 1e10).round() / 1e10;
    // No "-0".
    (rounded + 0.0).to_string()
}

/// Take Up and Down, pressed with no modifier, from the input queue and step
/// `value` once for each, when it is a number. Returns whether the value
/// changed.
fn step_number(ui: &Ui, value: &mut String, range: &NumberRange) -> bool {
    let Ok(mut number) = value.trim().parse::<f64>() else {
        return false;
    };
    let (up, down) = ui.input_mut(|input| {
        let mut count = |key| {
            let mut times = 0_u16;
            while input.consume_key(egui::Modifiers::NONE, key) {
                times += 1;
            }
            times
        };
        (count(Key::ArrowUp), count(Key::ArrowDown))
    });
    for up in std::iter::repeat_n(true, up.into()).chain(std::iter::repeat_n(false, down.into())) {
        number = range.step_from(number, up);
    }
    let words = number_words(number);
    if up + down == 0 || words == *value {
        return false;
    }
    *value = words;
    true
}

/// Armature's disabled text control, drawn at full opacity: the canvas
/// surface, muted words and a dashed boundary. It is reported as a disabled
/// text input and cannot take the focus.
fn disabled_input(ui: &mut Ui, id: egui::Id, value: &str, rows: usize, p: Palette) -> Response {
    let font = egui::FontId::proportional(foundations::TEXT_CONTROL);
    let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
    let height = textarea_height(rows).max(foundations::control_height(ui));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::text_edit(false, value, value, ""));
    let painter = full_opacity(ui);
    painter.rect_filled(rect, foundations::RADIUS_BASE, p.canvas);
    dashed_outline(&painter, rect, p.control_border);
    let galley = painter.layout(
        value.to_owned(),
        font,
        p.muted,
        rect.width() - foundations::SPACE_DETAIL * 2.0,
    );
    // Each line of text sits in the middle of its 1.5 line height.
    #[allow(
        clippy::cast_precision_loss,
        reason = "a row count is small, so it is exact as a float"
    )]
    let row = galley.size().y / galley.rows.len().max(1) as f32;
    let inset =
        egui::vec2(foundations::SPACE_DETAIL, foundations::SPACE_INPUT + (line - row) / 2.0);
    painter.galley(rect.min + inset, galley, p.muted);
    response
}

/// The height of an input that shows `rows` lines: the lines at Armature's
/// line height, the input's inset above and below, and its border.
fn textarea_height(rows: usize) -> f32 {
    #[allow(
        clippy::cast_precision_loss,
        reason = "a row count is small, so it is exact as a float"
    )]
    let lines = rows as f32;
    foundations::TEXT_CONTROL * foundations::LINE_HEIGHT * lines
        + (foundations::SPACE_INPUT + foundations::BORDER_WIDTH) * 2.0
}
