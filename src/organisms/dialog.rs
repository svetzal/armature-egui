//! A modal dialog.

use super::dialog_parts::{
    DialogParts, DialogResponse, contents_only, contents_then_actions, dialog_scope, title_bar,
    with_actions,
};
use crate::foundations;
use crate::keys;
use crate::modal::{self, DialogFocus};
use egui::{AsIdSalt, Id, Key, Ui};

/// A modal dialog for a short task, such as a small form: Armature's
/// `dialog` organism, the WAI-ARIA Dialog (Modal) pattern.
///
/// A title bar holds the title, which names the dialog, and a Close icon
/// button at its trailing end. The caller's contents follow, then, with
/// [`Dialog::show_with_actions`], the buttons that finish the task at the
/// trailing edge. The application owns whether the dialog is open and closes
/// it when [`DialogResponse::close`] is set.
///
/// When the dialog opens, the focus goes to [`Dialog::initial_focus`], else
/// to the first focusable widget after the title bar, else to Close. While
/// it is open the rest of the page takes no input or focus: Tab and
/// Shift+Tab wrap inside the dialog, and Escape closes it, as Close does.
/// When it closes, the focus returns to the widget that had it when the
/// dialog opened, or, if that widget is gone, to [`Dialog::return_focus`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant};
/// use armature_egui::organisms::Dialog;
///
/// let mut open = true;
/// let mut name = String::new();
/// let shown = Dialog::new("rename", "Rename the record").show_with_actions(
///     ui,
///     open,
///     |ui| ui.text_edit_singleline(&mut name),
///     |ui| atoms::button(ui, "Save", ButtonVariant::Primary).clicked(),
/// );
/// if shown.close || shown.inner.is_some_and(|(_, saved)| saved) {
///     open = false;
/// }
/// # });
/// ```
#[must_use = "show the dialog with `Dialog::show`"]
pub struct Dialog<'a> {
    parts: DialogParts<'a>,
}

impl<'a> Dialog<'a> {
    /// A dialog titled `title`, whose Close button is named "Close".
    pub fn new(id_salt: impl AsIdSalt, title: &'a str) -> Self {
        Self {
            parts: DialogParts::new(id_salt, title),
        }
    }

    /// The Close button's name, in place of "Close".
    pub fn close_label(mut self, words: &'a str) -> Self {
        self.parts.close_label = words;
        self
    }

    /// The widget that takes the focus when the dialog opens.
    pub fn initial_focus(mut self, id: Id) -> Self {
        self.parts.initial_focus = Some(id);
        self
    }

    /// The widget that takes the focus when the dialog closes and the widget
    /// that opened it is gone.
    pub fn return_focus(mut self, id: Id) -> Self {
        self.parts.return_focus = Some(id);
        self
    }

    /// Show the dialog while `open`, with `contents` beneath its title bar.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        open: bool,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> DialogResponse<R> {
        contents_only(self.show_inner(ui, open, |ui| (contents(ui), None::<()>)))
    }

    /// Show the dialog while `open`, with `contents`, then `actions` at its
    /// trailing edge. `inner` holds what both returned.
    pub fn show_with_actions<R, A>(
        self,
        ui: &mut Ui,
        open: bool,
        contents: impl FnOnce(&mut Ui) -> R,
        actions: impl FnOnce(&mut Ui) -> A,
    ) -> DialogResponse<(R, A)> {
        with_actions(self.show_inner(ui, open, |ui| contents_then_actions(ui, contents, actions)))
    }

    fn show_inner<R>(
        self,
        ui: &mut Ui,
        open: bool,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> DialogResponse<R> {
        let parts = self.parts;
        let ids = parts.ids(ui);
        let focus =
            DialogFocus::begin(ui, ids.focus, open, parts.initial(ids.close), parts.return_focus);
        if !open {
            focus.end(ui, ids.focus, false, None);
            return DialogResponse {
                inner: None,
                close: false,
            };
        }
        let p = foundations::palette(ui);
        let modal = egui::Modal::new(ids.area)
            .backdrop_color(p.shadow)
            .frame(modal::surface(p))
            .show(ui.ctx(), |ui| {
                ui.set_width(modal::width(ui));
                dialog_scope(ui, parts.title, true, |ui| {
                    ui.spacing_mut().item_spacing.y = foundations::SPACE_3;
                    let closed = title_bar(ui, parts.title, parts.close_label, ids.close);
                    (closed, body(ui))
                })
            });
        // Read after the contents, so a control inside that takes Escape,
        // as an open popup does, keeps it from the dialog.
        let escaped = keys::pressed_alone(ui).contains(&Key::Escape);
        focus.end(ui, ids.focus, true, Some(modal.response.layer_id));
        let (closed, inner) = modal.inner;
        DialogResponse {
            inner: Some(inner),
            close: closed || escaped,
        }
    }
}
