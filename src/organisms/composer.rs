//! Armature's composer: where the reader writes their next message.

use crate::atoms::Button;
use crate::foundations;
use crate::molecules::Field;
use egui::{AsIdSalt, Event, Id, IdSalt, ImeEvent, Key, Response, Ui};

/// Where the reader writes their next message in a conversation:
/// Armature's `composer`, as the contract's "Composer" sets it.
///
/// A labelled multi-line text box, where Enter sends, and a primary "Send"
/// button at the inline end of a row below it. Enter, Ctrl+Enter and
/// Cmd+Enter send, as a click on Send does; Shift+Enter and Alt+Enter start
/// a new line. While an input method is composing, Enter is the input
/// method's and does not send. While the message is empty or only spaces,
/// or Send is disabled, Enter does nothing: it neither sends nor starts a
/// new line.
///
/// The application owns the message. When [`ComposerOutput::sent`] is set,
/// take the message and clear it, or keep it and give the reason with
/// [`Composer::error`]. A send from the composer moves the focus to the
/// box, so after a click on Send the reader can write the next message.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::Composer;
///
/// let mut message = String::new();
/// let mut said: Vec<String> = Vec::new();
/// let waiting = false;
/// let output = Composer::new("compose", "Message to Ada Lovelace", &mut message)
///     .send_disabled(waiting)
///     .show(ui);
/// if output.sent && !message.trim().is_empty() {
///     said.push(std::mem::take(&mut message));
/// }
/// # });
/// ```
#[must_use = "show the composer with `show`"]
pub struct Composer<'a> {
    id_salt: IdSalt,
    label: &'a str,
    message: &'a mut String,
    rows: usize,
    hint: &'a str,
    send_label: &'a str,
    send_disabled: bool,
    error: Option<&'a str>,
}

/// What a [`Composer`] reports for one frame.
#[derive(Debug)]
pub struct ComposerOutput {
    /// The text box's response.
    pub response: Response,
    /// The reader sent the message, with Enter or Send. Take it and clear
    /// the message, or keep it with an error.
    pub sent: bool,
}

impl<'a> Composer<'a> {
    /// A composer whose text box is named `label` and edits `message`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str, message: &'a mut String) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            message,
            rows: 2,
            hint: "Enter sends. Shift+Enter starts a new line.",
            send_label: "Send",
            send_disabled: false,
            error: None,
        }
    }

    /// How many lines the box shows. Default 2, as a browser's text area.
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// The words that describe the box. Default "Enter sends. Shift+Enter
    /// starts a new line."
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    /// The send button's words. Default "Send".
    pub fn send_label(mut self, words: &'a str) -> Self {
        self.send_label = words;
        self
    }

    /// Disable Send, such as while a reply is on its way. Enter then does
    /// nothing, and the words stay in the box.
    pub fn send_disabled(mut self, disabled: bool) -> Self {
        self.send_disabled = disabled;
        self
    }

    /// Why the application did not take the message, or `None`.
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    /// Draw the composer.
    pub fn show(self, ui: &mut Ui) -> ComposerOutput {
        let send_disabled = self.send_disabled;
        ui.vertical(|ui| {
            // Armature's composer is a grid with `--armature-space-2` between
            // the field and the send button's row.
            ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
            let mut entered = false;
            let response = ui.add(
                Field::new(self.id_salt, self.label, self.message)
                    .textarea(self.rows)
                    .hint(self.hint)
                    .error(self.error)
                    .before_input(|ui, id, message| {
                        let sendable = !send_disabled && !message.trim().is_empty();
                        entered = take_enter(ui, id, sendable);
                    }),
            );
            let clicked = ui
                .with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    ui.add_enabled(!send_disabled, Button::new(self.send_label)).clicked()
                })
                .inner;
            if clicked {
                ui.memory_mut(|memory| memory.request_focus(response.id));
            }
            ComposerOutput {
                response,
                sent: entered || clicked,
            }
        })
        .inner
    }
}

/// Take this frame's Enter presses from the box `id` before the box sees
/// them, while it has the focus: an Enter while an input method composes is
/// the input method's, Shift+Enter and Alt+Enter stay for the box to start
/// a line, and any other Enter starts no line and sends when `sendable`.
/// Returns whether one sent.
fn take_enter(ui: &Ui, id: Id, sendable: bool) -> bool {
    let composing_id = id.with("composing");
    if !ui.is_enabled() || !ui.memory(|memory| memory.has_focus(id)) {
        ui.data_mut(|data| data.remove_temp::<bool>(composing_id));
        return false;
    }
    let mut composing = ui.data(|data| data.get_temp::<bool>(composing_id)).unwrap_or(false);
    let mut sent = false;
    ui.input_mut(|input| {
        input.events.retain(|event| match event {
            Event::Ime(ImeEvent::Preedit { text, .. }) => {
                composing = !text.is_empty();
                true
            }
            Event::Ime(ImeEvent::Commit(_)) => {
                composing = false;
                true
            }
            Event::Key {
                key: Key::Enter,
                pressed: true,
                modifiers,
                ..
            } => {
                if composing {
                    return false;
                }
                if modifiers.shift || modifiers.alt {
                    return true;
                }
                sent |= sendable;
                false
            }
            _ => true,
        });
    });
    ui.data_mut(|data| data.insert_temp(composing_id, composing));
    sent
}
