//! The key presses a composite widget reads to move its own focus.

use egui::{Key, Modifiers, Ui};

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

/// Stop egui moving the focus to the nearest widget in an arrow's direction,
/// because the widget has moved it itself.
pub(crate) fn hold_focus(ui: &Ui) {
    ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
}
