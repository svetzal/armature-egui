//! The keyboard grid behind `DataTable`: where each cell is, where the keys
//! move the focus, and which cell is the grid's one Tab stop.

use super::Column;
use crate::foundations::{self, Palette};
use crate::keys;
use egui::{Id, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, Vec2};

/// The strip a cell's content takes: inside the padding, as tall as the
/// content and centred vertically, as Armature's cells centre theirs.
pub(super) fn place(cell: Rect, pad: Vec2, size: Vec2) -> Rect {
    let inner = Rect::from_min_max(
        cell.min + pad,
        cell.max - egui::vec2(pad.x, pad.y + foundations::BORDER_WIDTH),
    );
    let top = inner.center().y - size.y / 2.0;
    Rect::from_min_size(
        egui::pos2(inner.left(), top),
        egui::vec2(inner.width().max(size.x), size.y),
    )
}

/// Where content `width` wide starts in `strip`: at the leading edge, or at
/// the trailing edge for numbers.
pub(super) fn start(strip: Rect, width: f32, numeric: bool) -> f32 {
    if numeric {
        strip.right() - width
    } else {
        strip.left()
    }
}

/// Armature's focus ring, inside the cell so the scroll region cannot clip it.
pub(super) fn ring_inside(ui: &Ui, response: &Response, rect: Rect, p: Palette) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(foundations::BORDER_WIDTH / 2.0),
            0.0,
            Stroke::new(foundations::FOCUS_WIDTH, p.focus),
            egui::StrokeKind::Inside,
        );
    }
}

/// How far the heading row of a table drawn in `table` moves down to stay
/// in view at the top of the scroll region, as Armature's sticky headings
/// do: as far as the table has scrolled up out of view, but not past its
/// last row. While the focus is in the table the headings scroll with the
/// rows, as Armature's do, so they never cover the focused cell.
///
/// The table knows where the focus is from its own cells. It must not ask
/// egui for the focused widget's response: `Context::read_response` runs that
/// widget's interaction, which drops its focus when a click this frame landed
/// elsewhere, even when the click asked to focus it.
pub(super) fn sticky_lift(ui: &Ui, table: Rect, heading_height: f32, focus_within: bool) -> f32 {
    if focus_within {
        return 0.0;
    }
    let clip = ui.clip_rect();
    (clip.top() - table.top()).clamp(0.0, (table.height() - heading_height).max(0.0))
}

/// Column widths and row heights, with row 0 the header row.
pub(super) struct Geometry {
    pub(super) widths: Vec<f32>,
    pub(super) heights: Vec<f32>,
}

impl Geometry {
    pub(super) fn size(&self) -> Vec2 {
        egui::vec2(self.widths.iter().sum(), self.heights.iter().sum())
    }

    pub(super) fn row_rect(&self, table: Rect, row: usize) -> Rect {
        let top = table.top() + self.heights[..row].iter().sum::<f32>();
        Rect::from_min_size(
            egui::pos2(table.left(), top),
            egui::vec2(table.width(), self.heights[row]),
        )
    }

    pub(super) fn cell_rect(&self, table: Rect, pos: Pos) -> Rect {
        let row = self.row_rect(table, pos.row);
        let left = table.left() + self.widths[..pos.col].iter().sum::<f32>();
        Rect::from_min_size(
            egui::pos2(left, row.top()),
            egui::vec2(self.widths[pos.col], row.height()),
        )
    }
}

/// A cell's place in the grid. Row 0 is the header row; row `n` is the
/// `n`th body row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Pos {
    pub(super) row: usize,
    pub(super) col: usize,
}

/// Where one key press moves the focus from `from`, in a grid whose last
/// cell is `last`, or `None` for a key the grid does not move with.
pub(super) fn navigate(from: Pos, key: Key, modifiers: Modifiers, last: Pos) -> Option<Pos> {
    let control = (modifiers.ctrl || modifiers.command) && !modifiers.shift && !modifiers.alt;
    if control {
        return match key {
            Key::Home => Some(Pos { row: 0, col: 0 }),
            Key::End => Some(last),
            _ => None,
        };
    }
    if !modifiers.is_none() {
        return None;
    }
    let Pos { row, col } = from;
    match key {
        Key::ArrowUp => Some(Pos {
            row: row.saturating_sub(1),
            col,
        }),
        Key::ArrowDown => Some(Pos {
            row: (row + 1).min(last.row),
            col,
        }),
        Key::ArrowLeft => Some(Pos {
            row,
            col: col.saturating_sub(1),
        }),
        Key::ArrowRight => Some(Pos {
            row,
            col: (col + 1).min(last.col),
        }),
        Key::Home => Some(Pos { row, col: 0 }),
        Key::End => Some(Pos { row, col: last.col }),
        _ => None,
    }
}

/// The ids of a grid's cells and their focus targets.
pub(super) struct GridIds<'a> {
    pub(super) base: Id,
    pub(super) rows: Vec<Id>,
    /// The control that fills a cell, by row id (`None` for the header row)
    /// and column, from the previous frame.
    pub(super) controls: Vec<(Option<Id>, usize, Id)>,
    pub(super) columns: &'a [Column<'a>],
}

impl GridIds<'_> {
    pub(super) fn row_key(&self, row: usize) -> Option<Id> {
        row.checked_sub(1).map(|index| self.rows[index])
    }

    pub(super) fn cell(&self, pos: Pos) -> Id {
        self.base.with(("cell", self.row_key(pos.row), pos.col))
    }

    pub(super) fn sort(&self, col: usize) -> Id {
        self.base.with(("sort", col))
    }

    pub(super) fn control(&self, pos: Pos) -> Option<Id> {
        let row = self.row_key(pos.row);
        self.controls
            .iter()
            .find(|(at, col, _)| *at == row && *col == pos.col)
            .map(|(.., control)| *control)
    }

    /// The widget that takes the focus for the cell at `pos`.
    pub(super) fn target(&self, pos: Pos) -> Id {
        if pos.row == 0 && self.columns[pos.col].sort_key.is_some() {
            self.sort(pos.col)
        } else {
            self.control(pos).unwrap_or_else(|| self.cell(pos))
        }
    }

    /// The position of a remembered cell, if its row is still shown.
    pub(super) fn remembered_pos(&self, remembered: Option<(Option<Id>, usize)>) -> Option<Pos> {
        let (row, col) = remembered?;
        let row = match row {
            None => 0,
            Some(id) => self.rows.iter().position(|row| *row == id)? + 1,
        };
        (col < self.columns.len()).then_some(Pos { row, col })
    }
}

/// The grid's focus this frame.
#[derive(Debug, Default)]
pub(super) struct GridFocus {
    pub(super) grid: bool,
    /// The cell that had the focus at the start of the frame.
    pub(super) focused: Option<Pos>,
    /// The cell the keys moved the focus to.
    pub(super) moved: Option<Pos>,
    /// Whether the move selects the row it lands on.
    pub(super) selects: bool,
    /// The cell clicked this frame.
    pub(super) clicked: Option<Pos>,
    /// The cell that has the focus at the end of the frame.
    pub(super) holds: Option<Pos>,
    /// The single Tab stop.
    pub(super) tab_stop: Option<Pos>,
    /// Tab or Shift+Tab is taking the focus out of the grid.
    pub(super) leaving: Option<egui::FocusDirection>,
    /// The focus is in the table: on a cell, on a control in one, or on a
    /// plain table's scroll region.
    pub(super) within: bool,
}

impl GridFocus {
    pub(super) fn read(ui: &Ui, ids: &GridIds<'_>, last: Pos, entry: Pos) -> Self {
        let remembered: Option<(Option<Id>, usize)> =
            ui.data(|data| data.get_temp(ids.base.with("focus")));
        let all = (0..=last.row).flat_map(|row| (0..=last.col).map(move |col| Pos { row, col }));
        let mut focused =
            ui.memory(|memory| all.clone().find(|pos| memory.has_focus(ids.target(*pos))));
        let mut focus = Self {
            grid: true,
            ..Self::default()
        };
        let entry = ids.remembered_pos(remembered).unwrap_or(entry);
        // Tab and Shift+Tab land on the grid's Tab stop, never on a control
        // in another cell.
        let previous: Option<Id> = ui.data(|data| data.get_temp(ids.base.with("held")));
        if let Some(at) = focused {
            let arrived = previous != Some(ids.target(at));
            let by_tab = ui.memory(|memory| {
                matches!(
                    memory.focused_via(),
                    Some(egui::FocusDirection::Next | egui::FocusDirection::Previous)
                )
            });
            if arrived && by_tab && at != entry {
                ui.memory_mut(|memory| memory.request_focus(ids.target(entry)));
                focused = Some(entry);
            }
        }
        focus.focused = focused;
        let Some(mut at) = focused else {
            focus.tab_stop = Some(entry);
            return focus;
        };
        for (key, modifiers) in keys::pressed(ui) {
            if key == Key::Tab {
                if modifiers.is_none() {
                    focus.leaving = Some(egui::FocusDirection::Next);
                } else if modifiers.shift_only() {
                    focus.leaving = Some(egui::FocusDirection::Previous);
                }
                continue;
            }
            if let Some(to) = navigate(at, key, modifiers, last) {
                // The grid moves the focus itself, even when an edge stops
                // it; egui must not move it to a widget outside.
                keys::hold_focus(ui);
                let vertical = matches!(key, Key::ArrowUp | Key::ArrowDown)
                    || (modifiers.ctrl || modifiers.command);
                focus.selects |= vertical && to.row != at.row;
                at = to;
                focus.moved = Some(at);
            }
        }
        if focus.moved == focused {
            focus.moved = None;
        }
        if let Some(to) = focus.moved {
            ui.memory_mut(|memory| memory.request_focus(ids.target(to)));
        }
        match focus.leaving {
            Some(egui::FocusDirection::Previous) => {
                keys::hold_focus(ui);
                ui.memory_mut(|memory| {
                    memory.surrender_focus(ids.target(at));
                    memory.move_focus(egui::FocusDirection::Previous);
                });
            }
            Some(_) => {
                keys::hold_focus(ui);
                ui.memory_mut(|memory| memory.surrender_focus(ids.target(at)));
            }
            None => {}
        }
        focus.tab_stop = Some(at);
        focus
    }

    /// The cell that has the focus now, or is about to.
    pub(super) fn current(&self) -> Option<Pos> {
        if self.leaving.is_some() {
            return None;
        }
        self.moved.or(self.focused)
    }

    /// Whether drawing `row` matters to the focus, so it is drawn even when
    /// scrolled out of view.
    pub(super) fn involves(&self, row: usize) -> bool {
        self.current().is_some_and(|at| at.row == row)
    }

    /// The sense of the focus target at `pos`: focusable only at the Tab stop.
    pub(super) fn sense(&self, pos: Pos) -> Sense {
        if self.grid && self.tab_stop == Some(pos) {
            Sense::click()
        } else {
            Sense::CLICK
        }
    }

    pub(super) fn track(&mut self, response: &Response, pos: Pos) {
        if response.has_focus() {
            self.holds = Some(pos);
        }
        if response.clicked() {
            self.holds = Some(pos);
        }
    }

    /// Remember the focused cell, and finish moving the focus out of the
    /// grid on Tab.
    pub(super) fn write(&self, ui: &Ui, ids: &GridIds<'_>) {
        let at = self.moved.or(self.clicked).or(self.holds);
        if let Some(at) = at {
            ui.data_mut(|data| {
                data.insert_temp(ids.base.with("focus"), (ids.row_key(at.row), at.col));
            });
        }
        let held = self.current().map(|at| ids.target(at));
        ui.data_mut(|data| match held {
            Some(id) => {
                data.insert_temp(ids.base.with("held"), id);
            }
            None => data.remove::<Id>(ids.base.with("held")),
        });
        if self.leaving == Some(egui::FocusDirection::Next) {
            ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::Next));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Pos, navigate};
    use egui::{Key, Modifiers};

    const LAST: Pos = Pos { row: 3, col: 2 };

    fn at(row: usize, col: usize) -> Pos {
        Pos { row, col }
    }

    #[test]
    fn arrows_move_one_cell_without_wrapping() {
        let none = Modifiers::NONE;
        assert_eq!(navigate(at(1, 1), Key::ArrowUp, none, LAST), Some(at(0, 1)));
        assert_eq!(navigate(at(0, 1), Key::ArrowUp, none, LAST), Some(at(0, 1)));
        assert_eq!(navigate(at(3, 1), Key::ArrowDown, none, LAST), Some(at(3, 1)));
        assert_eq!(navigate(at(1, 0), Key::ArrowLeft, none, LAST), Some(at(1, 0)));
        assert_eq!(navigate(at(1, 2), Key::ArrowRight, none, LAST), Some(at(1, 2)));
        assert_eq!(navigate(at(1, 1), Key::ArrowRight, none, LAST), Some(at(1, 2)));
    }

    #[test]
    fn home_and_end_stay_in_the_row_and_control_leaves_it() {
        let none = Modifiers::NONE;
        assert_eq!(navigate(at(2, 1), Key::Home, none, LAST), Some(at(2, 0)));
        assert_eq!(navigate(at(2, 1), Key::End, none, LAST), Some(at(2, 2)));
        assert_eq!(navigate(at(2, 1), Key::Home, Modifiers::CTRL, LAST), Some(at(0, 0)));
        assert_eq!(navigate(at(2, 1), Key::End, Modifiers::COMMAND, LAST), Some(LAST));
        assert_eq!(navigate(at(2, 1), Key::ArrowUp, Modifiers::SHIFT, LAST), None);
        assert_eq!(navigate(at(2, 1), Key::Enter, none, LAST), None);
    }
}
