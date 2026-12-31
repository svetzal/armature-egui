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

/// Where `key` moves the focus in a list from place `at`, when the last
/// place is `last`: Up and Down move one place and stop at the ends, and Home
/// and End go to the first and last. `None` for any other key.
pub(crate) fn step(key: Key, at: usize, last: usize) -> Option<usize> {
    match key {
        Key::ArrowUp => Some(at.saturating_sub(1)),
        Key::ArrowDown => Some((at + 1).min(last)),
        Key::Home => Some(0),
        Key::End => Some(last),
        _ => None,
    }
}

/// The characters typed this frame, in order, that a type-ahead searches for.
pub(crate) fn typed(ui: &Ui) -> Vec<char> {
    ui.input(|input| first_characters(&input.events))
}

/// The first character of each text event in `events`, in order, without
/// whitespace.
fn first_characters(events: &[egui::Event]) -> Vec<char> {
    events
        .iter()
        .filter_map(|event| match event {
            egui::Event::Text(text) => text.chars().next(),
            _ => None,
        })
        .filter(|typed| !typed.is_whitespace())
        .collect()
}

/// The next item after `focused`, wrapping, whose words start with
/// `character`, ignoring case.
pub(crate) fn next_starting_with(
    labels: &[&str],
    focused: Option<usize>,
    character: char,
) -> Option<usize> {
    let count = labels.len();
    let start = focused.map_or(0, |index| index + 1);
    let wanted: String = character.to_lowercase().collect();
    (0..count)
        .map(|step| (start + step) % count)
        .find(|index| labels[*index].to_lowercase().starts_with(&wanted))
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

#[cfg(test)]
mod tests {
    use super::{first_characters, next_starting_with, step};
    use egui::{Event, Key};

    #[test]
    fn typed_characters_are_the_first_of_each_text_in_order_without_whitespace() {
        let events = [
            Event::Text("beta".to_owned()),
            Event::Copy,
            Event::Text(" ".to_owned()),
            Event::Text(String::new()),
            Event::PointerGone,
            Event::Text("Alpha".to_owned()),
        ];
        assert_eq!(first_characters(&events), ['b', 'A']);
    }

    #[test]
    fn typeahead_finds_the_next_item_ignoring_case_and_wraps() {
        let labels = ["Rename", "Archive", "restore"];
        assert_eq!(next_starting_with(&labels, Some(0), 'R'), Some(2));
        assert_eq!(next_starting_with(&labels, Some(2), 'r'), Some(0));
        assert_eq!(next_starting_with(&labels, None, 'a'), Some(1));
        assert_eq!(next_starting_with(&labels, Some(0), 'z'), None);
        assert_eq!(next_starting_with(&[], None, 'a'), None);
    }

    #[test]
    fn up_and_down_step_one_place() {
        assert_eq!(step(Key::ArrowUp, 2, 4), Some(1));
        assert_eq!(step(Key::ArrowDown, 2, 4), Some(3));
    }

    #[test]
    fn up_and_down_stop_at_the_ends() {
        assert_eq!(step(Key::ArrowUp, 0, 4), Some(0));
        assert_eq!(step(Key::ArrowDown, 4, 4), Some(4));
    }

    #[test]
    fn home_and_end_go_to_the_first_and_last() {
        assert_eq!(step(Key::Home, 2, 4), Some(0));
        assert_eq!(step(Key::End, 2, 4), Some(4));
    }

    #[test]
    fn every_step_stays_in_a_list_of_one() {
        for key in [Key::ArrowUp, Key::ArrowDown, Key::Home, Key::End] {
            assert_eq!(step(key, 0, 0), Some(0), "{key:?}");
        }
    }

    #[test]
    fn a_key_that_does_not_step_leads_nowhere() {
        for key in [Key::ArrowLeft, Key::Space, Key::Enter] {
            assert_eq!(step(key, 2, 4), None, "{key:?}");
        }
    }
}
