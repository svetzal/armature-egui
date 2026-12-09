//! The key presses a composite widget reads to move its own focus.

use egui::{Id, Key, Modifiers, Ui};

/// The keys pressed this frame, in order, with the modifiers held.
pub(crate) fn pressed(ui: &Ui) -> Vec<(Key, Modifiers)> {
    ui.input(|input| {
        input
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => Some((*key, *modifiers)),
                _ => None,
            })
            .collect()
    })
}

/// The keys pressed this frame with no modifier held.
pub(crate) fn pressed_alone(ui: &Ui) -> Vec<Key> {
    pressed(ui)
        .into_iter()
        .filter(|(_, modifiers)| modifiers.is_none())
        .map(|(key, _)| key)
        .collect()
}

/// Where a focused control that keeps the page keys says so.
fn keeper() -> Id {
    Id::unique("armature_egui::keys::keeper")
}

/// Say that the focused control `id` keeps Page Up, Page Down, Ctrl+Home and
/// Ctrl+End, as a select does, so a container such as a feed leaves them to
/// it. Call it each frame the control has the focus.
pub(crate) fn keep_page_keys(ui: &Ui, id: Id) {
    ui.data_mut(|data| data.insert_temp(keeper(), id));
}

/// Whether the focused control keeps Page Up, Page Down, Ctrl+Home and
/// Ctrl+End: a text input, or a control that said so last frame with
/// [`keep_page_keys`].
pub(crate) fn focus_keeps_page_keys(ui: &Ui) -> bool {
    let Some(focused) = ui.memory(egui::Memory::focused) else {
        return false;
    };
    ui.ctx().text_edit_focused() || ui.data(|data| data.get_temp::<Id>(keeper())) == Some(focused)
}

/// The arrow keys do not move the focus between widgets, as in a browser.
///
/// egui reads each pass's input before any widget runs and, for an arrow
/// key without modifiers, moves the focus at the end of the pass to the
/// nearest widget that way. A composite widget that sets its own arrow keys
/// moves the focus itself, and a text input keeps its arrows, so this plugin
/// cancels the move at the start of each pass. It leaves a pass with a Tab or
/// an Escape press to egui, which moves or clears the focus for those.
pub(crate) struct ArrowsStay;

impl egui::Plugin for ArrowsStay {
    fn debug_name(&self) -> &'static str {
        "armature arrows stay"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        let keys = pressed(ui);
        let arrow = keys.iter().any(|(key, modifiers)| {
            modifiers.is_none()
                && matches!(key, Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight)
        });
        let tab_or_escape = keys.iter().any(|(key, _)| matches!(key, Key::Tab | Key::Escape));
        if arrow && !tab_or_escape {
            hold_focus(ui);
        }
    }
}

/// Stop egui moving the focus to the nearest widget in an arrow's direction,
/// because the widget has moved it itself.
pub(crate) fn hold_focus(ui: &Ui) {
    ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
}
