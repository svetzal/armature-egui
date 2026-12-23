//! The dialog that asks before an action.

use super::heading::expose_heading;
use crate::a11y::BoundedScope as _;
use crate::atoms::{self, Tone};
use crate::foundations;
use crate::keys;
use crate::modal::{self, DialogFocus, Initial};
use egui::{AsIdSalt, IdSalt, Key, Response, RichText, Role, Ui};

/// What a person chose in a [`ConfirmDialog`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmIntent {
    /// Confirm, the action the dialog asks about.
    Confirm,
    /// Cancel, or Escape: keep things as they are.
    Cancel,
}

/// A modal question that asks a person to confirm an action: Armature's
/// `confirm_dialog` molecule, the WAI-ARIA Alert Dialog pattern.
///
/// The title asks the question and names the dialog; the explanation the
/// caller draws says what will happen and describes it. Cancel comes before
/// Confirm and takes the focus when the dialog opens, because it is the
/// least destructive action. [`Tone::Error`] gives Confirm the error tone for
/// a destructive action.
///
/// The application owns whether the dialog is open and closes it when
/// [`ConfirmDialog::show`] returns an intent. While it is open the rest of
/// the page takes no input or focus: Tab and Shift+Tab move between Cancel
/// and Confirm and wrap, Enter and Space activate the focused button, and
/// Escape cancels. When it closes, the focus returns to the widget that had
/// it when the dialog opened; if that widget is gone, as after a removal, it
/// goes to [`ConfirmDialog::return_focus`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{Paragraph, Tone};
/// use armature_egui::molecules::{ConfirmDialog, ConfirmIntent};
///
/// let mut confirming = Some("Birch");
/// if let Some(name) = confirming {
///     let title = format!("Remove {name}?");
///     let dialog = ConfirmDialog::new("remove-tree", &title, "Remove").tone(Tone::Error);
///     let words = format!("{name} leaves the list.");
///     match dialog.show(ui, true, |ui| ui.add(Paragraph::new(&words))) {
///         Some(ConfirmIntent::Confirm) => confirming = None, // and remove it
///         Some(ConfirmIntent::Cancel) => confirming = None,
///         None => {}
///     }
/// }
/// # });
/// ```
#[must_use = "show the dialog with `ConfirmDialog::show`"]
pub struct ConfirmDialog<'a> {
    id_salt: IdSalt,
    title: &'a str,
    confirm_label: &'a str,
    cancel_label: &'a str,
    tone: Tone,
    return_focus: Option<egui::Id>,
}

impl<'a> ConfirmDialog<'a> {
    /// A dialog asking `title`, whose confirm button says `confirm_label`,
    /// such as "Remove". The cancel button says "Cancel".
    pub fn new(id_salt: impl AsIdSalt, title: &'a str, confirm_label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            title,
            confirm_label,
            cancel_label: "Cancel",
            tone: Tone::Neutral,
            return_focus: None,
        }
    }

    /// The cancel button's words, in place of "Cancel".
    pub fn cancel_label(mut self, words: &'a str) -> Self {
        self.cancel_label = words;
        self
    }

    /// [`Tone::Error`] gives Confirm the error tone. Other tones look neutral.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// The widget that takes the focus when the dialog closes and the widget
    /// that opened it is gone, such as the heading of a list after a removal.
    pub fn return_focus(mut self, id: egui::Id) -> Self {
        self.return_focus = Some(id);
        self
    }

    /// Show the dialog while `open`, with `explanation` beneath the title.
    /// Returns the person's choice in the frame they make it.
    pub fn show(
        self,
        ui: &mut Ui,
        open: bool,
        explanation: impl FnOnce(&mut Ui) -> Response,
    ) -> Option<ConfirmIntent> {
        let id = ui.make_persistent_id(self.id_salt);
        let state_id = id.with("state");
        let cancel_id = id.with("cancel");
        let confirm_id = id.with("confirm");
        let focus =
            DialogFocus::begin(ui, state_id, open, Initial::Widget(cancel_id), self.return_focus);
        let (intent, layer) = if open {
            let (intent, layer) = self.modal(ui, id, cancel_id, confirm_id, explanation);
            (intent, Some(layer))
        } else {
            (None, None)
        };
        focus.end(ui, state_id, open, layer);
        intent
    }

    /// The open dialog over a dimmed page.
    fn modal(
        &self,
        ui: &Ui,
        id: egui::Id,
        cancel_id: egui::Id,
        confirm_id: egui::Id,
        explanation: impl FnOnce(&mut Ui) -> Response,
    ) -> (Option<ConfirmIntent>, egui::LayerId) {
        let p = foundations::palette(ui);
        let escaped = keys::pressed_alone(ui).contains(&Key::Escape);
        let modal = egui::Modal::new(id.with("modal"))
            .backdrop_color(p.shadow)
            .frame(modal::surface(p))
            .show(ui.ctx(), |ui| {
                ui.set_width(modal::width(ui));
                crate::a11y::plain_layer(ui);
                let dialog = egui::UiBuilder::new()
                    .accessibility_role(Role::AlertDialog)
                    .accessibility_label(self.title);
                ui.scope_with_bounds(dialog, |ui| {
                    self.contents(ui, cancel_id, confirm_id, explanation)
                })
                .inner
            });
        let intent = if escaped {
            Some(ConfirmIntent::Cancel)
        } else {
            modal.inner
        };
        (intent, modal.response.layer_id)
    }

    /// The title, explanation and the two buttons.
    fn contents(
        &self,
        ui: &mut Ui,
        cancel_id: egui::Id,
        confirm_id: egui::Id,
        explanation: impl FnOnce(&mut Ui) -> Response,
    ) -> Option<ConfirmIntent> {
        let p = foundations::palette(ui);
        ui.spacing_mut().item_spacing.y = 0.0;
        let title = ui.add(
            egui::Label::new(
                RichText::new(self.title)
                    .font(foundations::emphasis(ui, foundations::TEXT_HEADING))
                    .line_height(Some(foundations::TEXT_HEADING * foundations::LINE_HEIGHT))
                    .color(p.ink),
            )
            .wrap(),
        );
        expose_heading(ui, &title, self.title, 2);
        ui.add_space(foundations::SPACE_2);
        let described = explanation(ui);
        let dialog = ui.unique_id();
        ui.ctx().accesskit_node_builder(dialog, |node| {
            node.push_described_by(described.id.accesskit_id());
        });
        ui.add_space(foundations::SPACE_PANEL);
        // Cancel comes first in reading and focus order, and the pair sits
        // at the trailing edge.
        let cancel = atoms::Button::new(self.cancel_label)
            .variant(atoms::ButtonVariant::Secondary)
            .id(cancel_id);
        let confirm = atoms::Button::new(self.confirm_label).tone(self.tone).id(confirm_id);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = foundations::SPACE_CONTROL;
            let pair = cancel.size(ui).x + foundations::SPACE_CONTROL + confirm.size(ui).x;
            ui.add_space(ui.available_width() - pair - foundations::SPACE_CONTROL);
            let cancelled = ui.add(cancel).clicked();
            let confirmed = ui.add(confirm).clicked();
            if cancelled {
                Some(ConfirmIntent::Cancel)
            } else {
                confirmed.then_some(ConfirmIntent::Confirm)
            }
        })
        .inner
    }
}
