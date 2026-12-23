//! A labelled multiple select with its messages.

use super::field_parts::{field_gaps, field_messages};
use crate::atoms;
use crate::foundations;
use egui::{AsIdSalt, IdSalt, Response, Ui, Widget};

/// A labelled multi-select list box with an optional hint and error:
/// Armature's `field` of type `select` with `multiple`.
///
/// The visible label names the [`atoms::MultiSelect`] for assistive
/// technology, and the hint and error describe it, as for [`Field`](super::Field). While
/// there is an error the list box reports itself invalid and draws
/// Armature's invalid border.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::MultiSelectField;
///
/// let options = ["Alder", "Birch", "Cedar", "Douglas fir", "Elm"];
/// let mut chosen = [false; 5];
/// let error = (!chosen.contains(&true)).then_some("Choose at least one tree.");
/// let field = MultiSelectField::new("trees", "Trees", &options, &mut chosen).error(error);
/// if ui.add(field).changed() {
///     // Validate again.
/// }
/// # });
/// ```
#[must_use = "add the field with `ui.add(field)`"]
pub struct MultiSelectField<'a> {
    id_salt: IdSalt,
    label: &'a str,
    options: &'a [&'a str],
    selected: &'a mut [bool],
    rows: Option<usize>,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> MultiSelectField<'a> {
    /// A field named `label` that chooses any of `options`, where `selected`
    /// holds whether each is chosen.
    pub fn new(
        id_salt: impl AsIdSalt,
        label: &'a str,
        options: &'a [&'a str],
        selected: &'a mut [bool],
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            options,
            selected,
            rows: None,
            hint: None,
            error: None,
        }
    }

    /// How many options show at a time, as [`atoms::MultiSelect::rows`].
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = Some(rows);
        self
    }

    /// Guidance that stays visible beneath the list box.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the choices are valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }
}

impl Widget for MultiSelectField<'_> {
    /// Returns the list box's response, which reports a change when a
    /// choice changed.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            field_gaps(ui);
            let label = atoms::label(ui, self.label);
            let mut list = atoms::MultiSelect::new(self.id_salt, self.options, self.selected)
                .labelled_by(label.id)
                .invalid(self.error.is_some());
            if let Some(rows) = self.rows {
                list = list.rows(rows);
            }
            let response = ui.add(list);
            field_messages(ui, &[response.id], self.hint, self.error, p);
            response
        })
        .inner
    }
}
