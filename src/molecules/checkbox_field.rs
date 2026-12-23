//! A labelled checkbox with its messages.

use super::check_row::{Mark, check_row};
use super::field_parts::{field_gaps, field_messages};
use crate::foundations;
use egui::{Key, Response, Role, Ui, Widget, WidgetInfo};

/// A labelled checkbox with an optional hint and error: Armature's `field`
/// of type `checkbox`, the WAI-ARIA dual-state Checkbox pattern.
///
/// The box sits before its label in one row at least the target size tall,
/// and a click anywhere on the row checks or unchecks it. The row is one Tab
/// stop, named by the label; Space checks or unchecks it, and Enter does
/// not. The hint and error sit beneath the row and describe the checkbox,
/// which reports itself invalid while it has an error. In a disabled [`Ui`]
/// it is no Tab stop and ignores clicks. There is no mixed state.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::CheckboxField;
///
/// let mut accepted = false;
/// let error = (!accepted).then_some("Accept the terms to continue.");
/// if ui.add(CheckboxField::new("Accept terms", &mut accepted).error(error)).changed() {
///     // Validate again.
/// }
/// # });
/// ```
#[must_use = "add the field with `ui.add(field)`"]
pub struct CheckboxField<'a> {
    label: &'a str,
    checked: &'a mut bool,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> CheckboxField<'a> {
    /// A checkbox named `label`, checked while `checked` is true.
    pub fn new(label: &'a str, checked: &'a mut bool) -> Self {
        Self {
            label,
            checked,
            hint: None,
            error: None,
        }
    }

    /// Guidance that stays visible beneath the row.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// The validation error to show, or `None` when the value is valid.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }
}

impl Widget for CheckboxField<'_> {
    /// Returns the checkbox's response; it reports a change when the person
    /// checks or unchecks it.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            field_gaps(ui);
            let mut response =
                check_row(ui, self.label, Mark::Checkbox, *self.checked, false, p, None);
            if response.has_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
            }
            if response.clicked() {
                *self.checked = !*self.checked;
                response.mark_changed();
            }
            let checked = *self.checked;
            response.widget_info(|| {
                WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), checked, self.label)
            });
            field_messages(ui, &[response.id], self.hint, self.error, p);
            response
        })
        .inner
    }
}
