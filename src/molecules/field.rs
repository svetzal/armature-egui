//! A labelled input with its messages.

use super::field_parts::{field_gaps, field_messages};
use crate::atoms;
use crate::foundations;
use egui::{AsIdSalt, IdSalt, Response, Ui, Widget};

/// A labelled text control with an optional hint and error: Armature's
/// `field` of a text-like type, or of type `textarea` with
/// [`Field::textarea`].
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
/// use armature_egui::atoms::InputType;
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
///
/// let mut quantity = String::from("1");
/// ui.add(Field::new("quantity", "Quantity", &mut quantity).input_type(InputType::Number));
///
/// let mut notes = String::new();
/// ui.add(Field::new("notes", "Notes", &mut notes).textarea(4));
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
    kind: atoms::InputType,
    min: Option<&'a str>,
    max: Option<&'a str>,
    step: Option<f64>,
    rows: Option<usize>,
    before_input: Option<BeforeInput<'a>>,
}

/// What runs just before a [`Field`] draws its input, with the input's id
/// and value: for a composite, such as the composer, that takes keys
/// before the input sees them.
type BeforeInput<'a> = Box<dyn FnOnce(&mut Ui, egui::Id, &str) + 'a>;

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
            kind: atoms::InputType::Text,
            min: None,
            max: None,
            step: None,
            rows: None,
            before_input: None,
        }
    }

    /// Run `hook` just before the input is drawn, with its id and value.
    pub(crate) fn before_input(mut self, hook: impl FnOnce(&mut Ui, egui::Id, &str) + 'a) -> Self {
        self.before_input = Some(Box::new(hook));
        self
    }

    /// Guidance that stays visible beneath the control.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// What the control holds, as [`atoms::Input::input_type`]. Default
    /// [`atoms::InputType::Text`].
    pub fn input_type(mut self, kind: atoms::InputType) -> Self {
        self.kind = kind;
        self
    }

    /// The least value, as [`atoms::Input::min`].
    pub fn min(mut self, min: &'a str) -> Self {
        self.min = Some(min);
        self
    }

    /// The greatest value, as [`atoms::Input::max`].
    pub fn max(mut self, max: &'a str) -> Self {
        self.max = Some(max);
        self
    }

    /// How far Up and Down step a number, as [`atoms::Input::step`].
    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    /// A multiline text area of `rows` rows, Armature's `field` of type
    /// `textarea`, as [`atoms::Input::multiline`]. It is always text.
    pub fn textarea(mut self, rows: usize) -> Self {
        self.rows = Some(rows);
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
        ui.vertical(|ui| {
            field_gaps(ui);
            let label = atoms::label(ui, self.label);
            let mut input = if let Some(rows) = self.rows {
                atoms::Input::multiline(self.id_salt, self.value, rows)
            } else {
                atoms::Input::new(self.id_salt, self.value).input_type(self.kind)
            };
            // A text area is always text, so its input ignores the bounds.
            if let Some(min) = self.min {
                input = input.min(min);
            }
            if let Some(max) = self.max {
                input = input.max(max);
            }
            if let Some(step) = self.step {
                input = input.step(step);
            }
            let mut input = input.labelled_by(label.id).invalid(self.error.is_some());
            if let Some(placeholder) = self.placeholder {
                input = input.placeholder(placeholder);
            }
            if let Some(hook) = self.before_input {
                hook(ui, input.id(ui), input.value());
            }
            let response = ui.add(input);
            field_messages(ui, &[response.id], self.hint, self.error, p);
            response
        })
        .inner
    }
}
