//! A labelled switch with its messages.

use super::check_row::{Mark, check_row};
use super::field_parts::{field_gaps, field_messages};
use crate::foundations;
use egui::{Key, Response, Role, Ui, Widget, WidgetInfo};

/// A labelled switch with an optional hint and error: Armature's `field` of
/// type `switch`, the WAI-ARIA Switch pattern.
///
/// A switch applies its setting at once, with no Save step; for a choice
/// that waits for a Save, use [`CheckboxField`](super::CheckboxField). The track sits before its
/// label in one row at least the target size tall, and a click anywhere on
/// the row turns it on or off. Off, the thumb stands at the inline start of
/// a recessed track; on, at the inline end of an accent track, so the state
/// is a position as well as a colour. The row is one Tab stop, named by the
/// label, which does not change with the state; Space turns it on or off,
/// and Enter does not. The hint and error sit beneath the row and describe
/// the switch, which reports itself invalid while it has an error. In a
/// disabled [`Ui`] it is no Tab stop, ignores clicks, and draws a dashed
/// border and a muted thumb on the canvas colour.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::SwitchField;
///
/// let mut updates = false;
/// if ui.add(SwitchField::new("Email me updates", &mut updates)).changed() {
///     // Apply the setting now.
/// }
/// # });
/// ```
#[must_use = "add the field with `ui.add(field)`"]
pub struct SwitchField<'a> {
    label: &'a str,
    on: &'a mut bool,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> SwitchField<'a> {
    /// A switch named `label`, on while `on` is true.
    pub fn new(label: &'a str, on: &'a mut bool) -> Self {
        Self {
            label,
            on,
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

impl Widget for SwitchField<'_> {
    /// Returns the switch's response; it reports a change when the person
    /// turns it on or off.
    fn ui(self, ui: &mut Ui) -> Response {
        let p = foundations::palette(ui);
        ui.vertical(|ui| {
            field_gaps(ui);
            let invalid = self.error.is_some();
            let mut response = check_row(ui, self.label, Mark::Switch, *self.on, invalid, p, None);
            if response.has_focus() && ui.input(|input| input.key_pressed(Key::Enter)) {
                response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
            }
            if response.clicked() {
                *self.on = !*self.on;
                response.mark_changed();
            }
            let on = *self.on;
            response.widget_info(|| {
                WidgetInfo::selected(Role::Switch, ui.is_enabled(), on, self.label)
            });
            field_messages(ui, &[response.id], self.hint, self.error, p);
            response
        })
        .inner
    }
}
