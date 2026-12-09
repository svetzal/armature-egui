//! Armature's reorderable list: a list a person puts in order with a move
//! button on each item.

use crate::a11y::{self, BoundedScope as _};
use crate::foundations;
use crate::icons::Icon;
use crate::keys;
use crate::molecules::{IconButton, announce};
use egui::{
    AsIdSalt, CursorIcon, Id, IdSalt, Key, Modifiers, Rect, Response, RichText, Role, Sense,
    Stroke, Ui, UiBuilder,
};
use std::fmt::Debug;
use std::hash::Hash;

/// The words of a [`ReorderableList`]. In each, `{label}` is the item's
/// label, `{position}` its position counted from 1 and `{count}` the number
/// of items. [`ReorderableListWords::ENGLISH`] is the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReorderableListWords<'a> {
    /// An item's move button. Default "Move {label}".
    pub move_button: &'a str,
    /// The hint above the list, which also describes the list and each move
    /// button: how to move an item with the keys.
    pub hint: &'a str,
    /// Announced when an item is picked up. Default "Picked up {label}.
    /// Position {position} of {count}."
    pub picked: &'a str,
    /// Announced when a picked-up item moves. Default "Moved {label} to
    /// position {position} of {count}."
    pub moved: &'a str,
    /// Announced when an item is dropped. Default "Dropped {label} at
    /// position {position} of {count}."
    pub dropped: &'a str,
    /// Announced when a move is cancelled. Default "Cancelled. {label} is
    /// back at position {position} of {count}."
    pub cancelled: &'a str,
}

impl ReorderableListWords<'static> {
    /// Armature's default words, in English.
    pub const ENGLISH: Self = Self {
        move_button: "Move {label}",
        hint: "To move an item, press Space or Enter on its move button, use the Up and Down \
               arrow keys, then press Space or Enter to drop it. Escape puts it back.",
        picked: "Picked up {label}. Position {position} of {count}.",
        moved: "Moved {label} to position {position} of {count}.",
        dropped: "Dropped {label} at position {position} of {count}.",
        cancelled: "Cancelled. {label} is back at position {position} of {count}.",
    };
}

impl Default for ReorderableListWords<'static> {
    fn default() -> Self {
        Self::ENGLISH
    }
}

/// One item of a [`ReorderableList`]: its key and its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReorderableItem<'a, K> {
    /// What tells the item apart from the others for as long as it is in
    /// the list, wherever it moves.
    pub key: K,
    /// The item's name in its move button and the announcements, such as
    /// "Invoices".
    pub label: &'a str,
}

impl<'a, K> ReorderableItem<'a, K> {
    /// The item with `key`, named `label`.
    pub const fn new(key: K, label: &'a str) -> Self {
        Self { key, label }
    }
}

/// A move the person made: put the item with `key` at `position`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reordered<K> {
    /// The item that moved.
    pub key: K,
    /// Where it was dropped, counted from 1 in the order before the move
    /// with the item taken out and put back there.
    pub position: usize,
}

/// What the person did with a [`ReorderableList`] this frame.
#[derive(Debug)]
#[must_use = "apply the move the person made, or refuse it"]
pub struct ReorderableListOutput<K> {
    /// The list's response.
    pub response: Response,
    /// The move the person dropped this frame, away from where the item
    /// started. Apply it to the order you keep, or keep the order to refuse
    /// it, and say why.
    pub reordered: Option<Reordered<K>>,
}

/// A list a person puts in order: Armature's `reorderable_list` organism.
///
/// The application owns the order and draws each item's content. Each item
/// is a row on paper with a move button at its start, a toggle named "Move"
/// and the item's label. Space, Enter or a click on the move button picks
/// the item up and presses the button; the Up and Down arrow keys move it
/// one place, Home and End to the top and the bottom; Space, Enter or a
/// click drops it. Escape, the focus leaving the button, or a press
/// anywhere but the button puts it back. A drag that starts on a move
/// button moves the item to the place under the pointer and drops it on
/// release. Each pick-up, move, drop and cancel is announced in a polite
/// status, such as "Moved Invoices to position 3 of 7."
///
/// A drop where the item started sends nothing. Any other drop comes back
/// in [`ReorderableListOutput::reordered`]: draw the list in the order you
/// keep from then on. That order is the truth, so a move you refuse goes
/// back; say why, such as with a toast. When the order changes while an
/// item is picked up, the item stays picked up at the place the new order
/// gives it, and Escape returns it there.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{ReorderableItem, ReorderableList};
///
/// let mut queues = vec!["Inbox", "Invoices", "Receipts"];
/// let items: Vec<_> = queues.iter().map(|queue| ReorderableItem::new(*queue, *queue)).collect();
/// let output = ReorderableList::new("queues", "Queue order").show(ui, &items, |ui, item| {
///     ui.label(item.label);
/// });
/// if let Some(moved) = output.reordered {
///     queues.retain(|queue| *queue != moved.key);
///     queues.insert(moved.position - 1, moved.key);
/// }
/// # });
/// ```
#[must_use = "show the list with `ReorderableList::show`"]
pub struct ReorderableList<'a> {
    id_salt: IdSalt,
    label: &'a str,
    words: ReorderableListWords<'a>,
}

impl<'a> ReorderableList<'a> {
    /// A list named `label`. `id_salt` tells lists apart.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            words: ReorderableListWords::ENGLISH,
        }
    }

    /// The list's words. Default [`ReorderableListWords::ENGLISH`].
    pub const fn words(mut self, words: ReorderableListWords<'a>) -> Self {
        self.words = words;
        self
    }

    /// Draw `items` in the order given, each item's content drawn by
    /// `content` after its move button.
    pub fn show<K: Hash + Debug + Clone>(
        self,
        ui: &mut Ui,
        items: &[ReorderableItem<'_, K>],
        mut content: impl FnMut(&mut Ui, &ReorderableItem<'_, K>),
    ) -> ReorderableListOutput<K> {
        let id = ui.make_persistent_id(self.id_salt);
        let ids: Vec<Id> = items.iter().map(|item| id.with(&item.key)).collect();
        let held: Held = ui.data(|data| data.get_temp(id)).unwrap_or_default();
        let mut moves = Moves {
            picked: redrawn(held.picked, &held.order, &ids),
            count: ids.len(),
        };
        let mut said = Vec::new();
        said.extend(picked_keys(ui, &mut moves));
        if let Some(picked) = moves.picked
            && !picked.dragging
            && !ui.memory(|memory| memory.has_focus(move_id(ids[picked.from])))
        {
            said.extend(moves.cancel());
        }

        let p = foundations::palette(ui);
        let shown = shown(ids.len(), moves.picked);
        let mut rows = Vec::with_capacity(shown.len());
        let outer = ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
            ui.add(
                egui::Label::new(
                    RichText::new(self.words.hint)
                        .size(foundations::TEXT_SMALL)
                        .line_height(Some(foundations::TEXT_SMALL * foundations::LINE_HEIGHT))
                        .color(p.muted),
                )
                .wrap(),
            );
            let list = UiBuilder::new().scope_id(id).accessibility_role(Role::List);
            ui.scope_with_bounds(list, |ui| {
                for at in &shown {
                    let item = &items[*at];
                    let picked = moves.picked.is_some_and(|picked| picked.from == *at);
                    rows.push(self.row(ui, item, ids[*at], picked, &mut content));
                }
            })
            .response
        });
        let response = outer.inner;
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_label(self.label);
            node.set_description(self.words.hint);
        });

        let placed = pointer(ui, &mut moves, &shown, &rows, &mut said);
        let reordered = placed.map(|(at, position)| Reordered {
            key: items[at].key.clone(),
            position: position + 1,
        });

        let words = said.last().map_or(held.said, |last| {
            let template = match last.kind {
                Said::Picked => self.words.picked,
                Said::Moved => self.words.moved,
                Said::Dropped => self.words.dropped,
                Said::Cancelled => self.words.cancelled,
            };
            fill(template, items[last.item].label, last.position + 1, ids.len())
        });
        let status = Rect::from_min_size(response.rect.left_bottom(), egui::vec2(1.0, 1.0));
        let status = ui.interact(status, id.with("status"), Sense::hover());
        ui.ctx().accesskit_node_builder(status.id, |node| {
            announce(node, &words);
            node.set_bounds(a11y::bounds(status.rect));
        });
        if !said.is_empty() {
            ui.ctx().request_repaint();
        }
        let held = Held {
            picked: moves.picked,
            order: ids,
            said: words,
        };
        ui.data_mut(|data| data.insert_temp(id, held));
        ReorderableListOutput {
            response,
            reordered,
        }
    }

    /// One item's row: paper in a line border, or the selected surface in
    /// the selected cue's border while it is picked up, with the move button
    /// at its start and the item's content after it, centred on each other.
    fn row<K>(
        &self,
        ui: &mut Ui,
        item: &ReorderableItem<'_, K>,
        id: Id,
        picked: bool,
        content: &mut impl FnMut(&mut Ui, &ReorderableItem<'_, K>),
    ) -> Row {
        let p = foundations::palette(ui);
        let name = self.words.move_button.replace("{label}", item.label);
        let button = IconButton::new(&name, Icon::GripVertical)
            .pressed(picked)
            .draggable()
            .id(move_id(id));
        let button_size = button.size(ui);
        let height_id = id.with("content height");
        let content_height: f32 = ui.data(|data| data.get_temp(height_id)).unwrap_or(0.0);
        let inset = foundations::BORDER_WIDTH + foundations::SPACE_2;
        let inner = button_size.y.max(content_height);
        let rect = Rect::from_min_size(
            ui.cursor().min,
            egui::vec2(ui.available_width(), inner + 2.0 * inset),
        );
        let (fill, line) = if picked {
            (p.selected, p.selected_cue)
        } else {
            (p.paper, p.line)
        };
        let item_ui = UiBuilder::new().max_rect(rect).accessibility_role(Role::ListItem);
        let shown = ui.scope_with_bounds(item_ui, |ui| {
            ui.painter().rect(
                rect,
                foundations::RADIUS_PANEL,
                fill,
                Stroke::new(foundations::BORDER_WIDTH, line),
                egui::StrokeKind::Inside,
            );
            let middle = rect.center().y;
            let button_rect = Rect::from_center_size(
                egui::pos2(rect.left() + inset + button_size.x / 2.0, middle),
                button_size,
            );
            let button = ui.put(button_rect, button);
            if button.hovered() && !button.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
            let left = button_rect.right() + foundations::SPACE_2;
            let content_rect = Rect::from_min_max(
                egui::pos2(left, middle - content_height / 2.0),
                egui::pos2(rect.right() - inset, rect.bottom() - inset),
            );
            let mut inside = ui.new_child(
                UiBuilder::new()
                    .max_rect(content_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            content(&mut inside, item);
            let drawn = inside.min_rect().height();
            if (drawn - content_height).abs() > 0.5 {
                ui.data_mut(|data| data.insert_temp(height_id, drawn));
                ui.ctx().request_discard("a reorderable item's content changed height");
            }
            ui.advance_cursor_after_rect(rect);
            button
        });
        let button = shown.inner;
        ui.ctx()
            .accesskit_node_builder(button.id, |node| node.set_description(self.words.hint));
        Row { id, button, rect }
    }
}

/// The keys pressed on the picked item's move button: the arrows, Home
/// and End move it, and Escape puts it back. Escape has already taken
/// the focus from the button, as egui does, so it gives it back.
fn picked_keys(ui: &mut Ui, moves: &mut Moves) -> Vec<Spoken> {
    let Some(picked) = moves.picked else {
        return Vec::new();
    };
    let button = move_id(picked.item);
    let focused = ui.memory(|memory| memory.has_focus(button));
    let mut said = Vec::new();
    for key in keys::pressed_alone(ui) {
        let Some(picked) = moves.picked else {
            break;
        };
        let last = moves.count - 1;
        let target = match key {
            Key::Escape => {
                ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
                ui.memory_mut(|memory| memory.request_focus(button));
                said.extend(moves.cancel());
                continue;
            }
            _ if !focused => continue,
            Key::ArrowUp => picked.at.saturating_sub(1),
            Key::ArrowDown => (picked.at + 1).min(last),
            Key::Home => 0,
            Key::End => last,
            _ => continue,
        };
        ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        keys::hold_focus(ui);
        said.extend(moves.move_to(target));
    }
    said
}

/// The pointer on the move buttons: a press away from the picked item's
/// button cancels, a click picks up or drops, and a drag picks up,
/// moves the item to the place under the pointer and drops it on
/// release. Returns the item dropped away from where it started and its
/// new place, as indexes in the application's order.
fn pointer(
    ui: &Ui,
    moves: &mut Moves,
    shown: &[usize],
    rows: &[Row],
    said: &mut Vec<Spoken>,
) -> Option<(usize, usize)> {
    let button_of = |item: usize| shown.iter().position(|at| *at == item).map(|row| &rows[row]);
    let pressed_at = ui
        .input(|input| input.pointer.any_pressed().then(|| input.pointer.press_origin()).flatten());
    if let (Some(picked), Some(at)) = (moves.picked, pressed_at)
        && button_of(picked.from).is_none_or(|row| !row.button.rect.contains(at))
    {
        said.extend(moves.cancel());
    }
    let mut dropped = None;
    for (row, item) in rows.iter().zip(shown) {
        let button = &row.button;
        let mine = moves.picked.is_some_and(|picked| picked.from == *item);
        if button.drag_started() {
            if !mine {
                said.extend(moves.cancel());
                said.push(moves.pick_up(*item, row.id));
                ui.memory_mut(|memory| memory.request_focus(button.id));
            }
            if let Some(picked) = &mut moves.picked {
                picked.dragging = true;
            }
        } else if button.clicked() {
            if mine {
                let (spoken, placed) = moves.drop();
                said.extend(spoken);
                dropped = placed;
            } else {
                said.extend(moves.cancel());
                said.push(moves.pick_up(*item, row.id));
                ui.memory_mut(|memory| memory.request_focus(button.id));
            }
        }
    }
    if let Some(picked) = moves.picked.filter(|picked| picked.dragging)
        && let Some(row) = button_of(picked.from)
    {
        if row.button.drag_stopped() {
            let (spoken, placed) = moves.drop();
            said.extend(spoken);
            return placed;
        }
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        if let Some(y) = ui.input(|input| input.pointer.latest_pos()).map(|at| at.y) {
            let middles: Vec<f32> = rows
                .iter()
                .zip(shown)
                .filter(|(_, item)| **item != picked.from)
                .map(|(row, _)| row.rect.center().y)
                .collect();
            said.extend(moves.move_to(place_under(y, &middles)));
        }
    }
    dropped
}

/// The move button of the item `id`.
fn move_id(id: Id) -> Id {
    id.with("move")
}

/// One drawn row: its item's id, its move button and where it stands.
struct Row {
    id: Id,
    button: Response,
    rect: Rect,
}

/// The picked-up item: where it was picked up and where it is now, as
/// indexes in the application's order and the order shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Picked {
    item: Id,
    from: usize,
    at: usize,
    dragging: bool,
}

/// What a list keeps between frames: the picked-up item, the order it last
/// drew and the words its status last said.
#[derive(Clone, Debug, Default)]
struct Held {
    picked: Option<Picked>,
    order: Vec<Id>,
    said: String,
}

/// What a status says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    Picked,
    Moved,
    Dropped,
    Cancelled,
}

/// One announcement: what happened to the item at `item` in the
/// application's order, and its place in the order shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Spoken {
    kind: Said,
    item: usize,
    position: usize,
}

/// The picked-up item among `count` items, and the moves made on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Moves {
    picked: Option<Picked>,
    count: usize,
}

impl Moves {
    fn pick_up(&mut self, item: usize, id: Id) -> Spoken {
        self.picked = Some(Picked {
            item: id,
            from: item,
            at: item,
            dragging: false,
        });
        Spoken {
            kind: Said::Picked,
            item,
            position: item,
        }
    }

    /// Move the picked-up item to `target`, held in the list. Nothing is
    /// said when it stays where it is.
    fn move_to(&mut self, target: usize) -> Option<Spoken> {
        let picked = self.picked.as_mut()?;
        let target = target.min(self.count.saturating_sub(1));
        if target == picked.at {
            return None;
        }
        picked.at = target;
        Some(Spoken {
            kind: Said::Moved,
            item: picked.from,
            position: target,
        })
    }

    /// Drop the picked-up item where it is. Returns what is said, and the
    /// item and its new place when it is away from where it started.
    fn drop(&mut self) -> (Option<Spoken>, Option<(usize, usize)>) {
        let Some(picked) = self.picked.take() else {
            return (None, None);
        };
        let spoken = Spoken {
            kind: Said::Dropped,
            item: picked.from,
            position: picked.at,
        };
        let placed = (picked.at != picked.from).then_some((picked.from, picked.at));
        (Some(spoken), placed)
    }

    /// Put the picked-up item back where it was picked up.
    fn cancel(&mut self) -> Option<Spoken> {
        let picked = self.picked.take()?;
        Some(Spoken {
            kind: Said::Cancelled,
            item: picked.from,
            position: picked.from,
        })
    }
}

/// The picked-up item after the application drew `now`, having drawn
/// `before`: unchanged while the order is, else picked up at its place in
/// the new order, or dropped from the list when the item has gone.
fn redrawn(picked: Option<Picked>, before: &[Id], now: &[Id]) -> Option<Picked> {
    let picked = picked?;
    if before == now {
        return Some(picked);
    }
    let at = now.iter().position(|id| *id == picked.item)?;
    Some(Picked {
        from: at,
        at,
        ..picked
    })
}

/// The application's indexes of `count` items in the order shown: the
/// picked-up item taken from where it started and put where it is.
fn shown(count: usize, picked: Option<Picked>) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    if let Some(picked) = picked {
        let item = order.remove(picked.from);
        order.insert(picked.at, item);
    }
    order
}

/// The place under a pointer at `y`: the number of the other items whose
/// middle is above it.
fn place_under(y: f32, middles: &[f32]) -> usize {
    middles.iter().filter(|middle| **middle < y).count()
}

/// `template` with the item's `label`, `position` and the `count`.
fn fill(template: &str, label: &str, position: usize, count: usize) -> String {
    template
        .replace("{label}", label)
        .replace("{position}", &position.to_string())
        .replace("{count}", &count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(count: u64) -> Vec<Id> {
        (0..count).map(|at| Id::unique("item").with(at)).collect()
    }

    fn picked(item: Id, from: usize, at: usize) -> Picked {
        Picked {
            item,
            from,
            at,
            dragging: false,
        }
    }

    #[test]
    fn the_shown_order_moves_only_the_picked_item() {
        assert_eq!(shown(4, None), [0, 1, 2, 3]);
        let item = ids(4)[1];
        assert_eq!(shown(4, Some(picked(item, 1, 3))), [0, 2, 3, 1]);
        assert_eq!(shown(4, Some(picked(item, 1, 0))), [1, 0, 2, 3]);
    }

    #[test]
    fn a_move_stays_in_the_list_and_says_nothing_when_it_stays_put() {
        let mut moves = Moves {
            picked: None,
            count: 3,
        };
        moves.pick_up(0, ids(3)[0]);
        assert_eq!(moves.move_to(0), None);
        assert_eq!(moves.move_to(9).map(|said| said.position), Some(2));
        assert_eq!(moves.move_to(2), None);
    }

    #[test]
    fn a_drop_where_the_item_started_moves_nothing() {
        let mut moves = Moves {
            picked: None,
            count: 3,
        };
        moves.pick_up(1, ids(3)[1]);
        moves.move_to(2);
        moves.move_to(1);
        let (said, placed) = moves.drop();
        assert_eq!(said.map(|said| said.kind), Some(Said::Dropped));
        assert_eq!(placed, None);
    }

    #[test]
    fn a_cancel_puts_the_item_back_where_it_was_picked_up() {
        let mut moves = Moves {
            picked: None,
            count: 3,
        };
        moves.pick_up(0, ids(3)[0]);
        moves.move_to(2);
        let said = moves.cancel();
        assert_eq!(said.map(|said| (said.kind, said.position)), Some((Said::Cancelled, 0)));
        assert_eq!(moves.picked, None);
    }

    #[test]
    fn a_redraw_keeps_the_item_picked_up_at_its_new_place() {
        let before = ids(3);
        let mut now = before.clone();
        now.insert(0, Id::unique("added"));
        let item = before[1];
        assert_eq!(redrawn(Some(picked(item, 1, 2)), &before, &before), Some(picked(item, 1, 2)));
        assert_eq!(redrawn(Some(picked(item, 1, 2)), &before, &now), Some(picked(item, 2, 2)));
        now.retain(|id| *id != item);
        assert_eq!(redrawn(Some(picked(item, 1, 2)), &before, &now), None);
    }

    #[test]
    fn the_place_under_the_pointer_counts_the_middles_above_it() {
        let middles = [10.0, 30.0, 50.0];
        assert_eq!(place_under(0.0, &middles), 0);
        assert_eq!(place_under(31.0, &middles), 2);
        assert_eq!(place_under(99.0, &middles), 3);
    }

    #[test]
    fn the_words_fill_in_the_label_position_and_count() {
        let words = ReorderableListWords::ENGLISH;
        assert_eq!(fill(words.moved, "Invoices", 3, 7), "Moved Invoices to position 3 of 7.");
    }
}
