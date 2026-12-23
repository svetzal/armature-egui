//! A labelled select with its messages.

use super::field_parts::{field_gaps, field_messages};
use crate::atoms;
use crate::foundations;
use egui::{AsIdSalt, IdSalt, Ui};

/// A labelled select with an optional hint and error: Armature's `field` of
/// type `select`.
///
/// The visible label names the select for assistive technology, and the hint
/// and error describe it, as for [`Field`](super::Field). While there is an error the
/// select reports itself invalid and draws Armature's invalid border. A
/// prompt is an option like any other: put it first, and treat its index as
/// no choice.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::SelectField;
///
/// let options = ["Choose a size", "Small", "Medium", "Large"];
/// let mut size = 0;
/// let error = (size == 0).then_some("Choose a size.");
/// if let Some(choice) = SelectField::new("size", "Size", &options, size).error(error).show(ui).inner {
///     size = choice;
/// }
/// # });
/// ```
#[must_use = "show the field with `show`"]
pub struct SelectField<'a> {
    id_salt: IdSalt,
    label: &'a str,
    options: &'a [&'a str],
    chosen: usize,
    groups: &'a [atoms::OptionGroup<'a>],
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> SelectField<'a> {
    /// A field named `label` that chooses one of `options`, with the option
    /// at index `chosen` chosen.
    pub fn new(
        id_salt: impl AsIdSalt,
        label: &'a str,
        options: &'a [&'a str],
        chosen: usize,
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            options,
            chosen,
            groups: &[],
            hint: None,
            error: None,
        }
    }

    /// Name runs of the options as groups, as [`atoms::Select::groups`].
    pub fn groups(mut self, groups: &'a [atoms::OptionGroup<'a>]) -> Self {
        self.groups = groups;
        self
    }

    /// Guidance that stays visible beneath the select.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the choice is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    /// Draw the field. `inner` is the index the person chose when it
    /// differs from the chosen one, as [`atoms::Select::show`].
    pub fn show(self, ui: &mut Ui) -> egui::InnerResponse<Option<usize>> {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            field_gaps(ui);
            let label = atoms::label(ui, self.label);
            let shown = atoms::Select::new(self.id_salt, self.options, self.chosen)
                .labelled_by(label.id)
                .groups(self.groups)
                .invalid(self.error.is_some())
                .show(ui);
            field_messages(ui, &[shown.response.id], self.hint, self.error, p);
            shown
        })
        .inner
    }
}
