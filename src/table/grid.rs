//! The keyboard grid behind `DataTable`: where each cell is, where the keys
//! move the focus, and which cell is the grid's one Tab stop.

use super::{Column, Density, SortDirection};
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use crate::keys;
use egui::{
    Align, FontId, Id, Key, Layout, Modifiers, Rect, Response, Role, Sense, Stroke, Ui, Vec2,
    accesskit,
};

/// The strip a cell's content takes: inside the padding, as tall as the
/// content and centred vertically, as Armature's cells centre theirs.
pub(crate) fn place(cell: Rect, pad: Vec2, size: Vec2) -> Rect {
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
pub(crate) fn start(strip: Rect, width: f32, numeric: bool) -> f32 {
    if numeric {
        strip.right() - width
    } else {
        strip.left()
    }
}

/// Armature's focus ring, inside the cell so the scroll region cannot clip it.
pub(crate) fn ring_inside(ui: &Ui, response: &Response, rect: Rect, p: Palette) {
    if response.has_focus() {
        let inside = rect.shrink(foundations::BORDER_WIDTH / 2.0);
        atoms::focus_inside(ui.painter(), inside, 0.0, p.focus);
    }
}

/// The padding inside a body cell at `density`.
pub(crate) fn cell_padding(density: Density) -> Vec2 {
    egui::vec2(
        foundations::SPACE_4,
        match density {
            Density::Default => foundations::SPACE_3,
            Density::Compact => foundations::SPACE_CONTROL,
        },
    )
}

/// The `Ui` the application draws a body cell's content in: inside `strip`,
/// a child of the cell `cell_id` in the accessibility tree, at the trailing
/// edge for numbers, with words that neither wrap nor take clicks, in
/// `font` (with tabular figures for numbers).
pub(crate) fn content_ui(ui: &mut Ui, cell_id: Id, strip: Rect, numeric: bool, font: FontId) -> Ui {
    let layout = if numeric {
        Layout::top_down(Align::Max)
    } else {
        Layout::top_down(Align::Min)
    };
    // Keyed by the row, so the application's widgets keep their ids, and
    // their focus, when a sort, an update or rows above them opening or
    // closing move the row.
    let builder = egui::UiBuilder::new()
        .scope_id(cell_id.with("content"))
        .max_rect(strip)
        .layout(layout)
        .accessibility_parent(cell_id);
    let mut content = ui.new_child(builder);
    content.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
    // A click anywhere in a cell belongs to the cell, not to its words.
    content.style_mut().interaction.selectable_labels = false;
    content.spacing_mut().item_spacing.y = 0.0;
    content.style_mut().override_font_id = Some(if numeric {
        foundations::tabular(ui, font)
    } else {
        font
    });
    content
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
fn sticky_lift(ui: &Ui, table: Rect, heading_height: f32, focus_within: bool) -> f32 {
    if focus_within {
        return 0.0;
    }
    let clip = ui.clip_rect();
    (clip.top() - table.top()).clamp(0.0, (table.height() - heading_height).max(0.0))
}

/// Where a grid's rows and cells draw this frame, with its heading row
/// lifted to stay in view (see [`sticky_lift`]).
pub(crate) struct Placement<'g> {
    geometry: &'g Geometry,
    table: Rect,
    lift: f32,
    /// The clip of the `Ui` the table draws in, for the heading row.
    clip: Rect,
    /// While the headings stay in view, the body rows draw and take pointer
    /// input only below them.
    body_clip: Rect,
}

impl<'g> Placement<'g> {
    /// The placement of a table laid out by `geometry` in `table`, whose
    /// headings scroll with its rows while `focus_within`.
    pub(crate) fn new(ui: &Ui, geometry: &'g Geometry, table: Rect, focus_within: bool) -> Self {
        let heading = geometry.row_rect(table, 0);
        let lift = sticky_lift(ui, table, heading.height(), focus_within);
        let clip = ui.clip_rect();
        let mut body_clip = clip;
        body_clip.min.y = body_clip.min.y.max(heading.bottom() + lift);
        Self {
            geometry,
            table,
            lift,
            clip,
            body_clip,
        }
    }

    /// Row `row`'s rectangle; row 0, the heading row, lifted.
    pub(crate) fn row_rect(&self, row: usize) -> Rect {
        self.lifted(row, self.geometry.row_rect(self.table, row))
    }

    /// The rectangle of row `row`'s cell in column `column` (the column's
    /// index, not its grid column); row 0's lifted.
    pub(crate) fn cell_rect(&self, row: usize, column: usize) -> Rect {
        let pos = Pos { row, col: column };
        self.lifted(row, self.geometry.cell_rect(self.table, pos))
    }

    /// The clip row `row` draws in.
    pub(crate) fn clip(&self, row: usize) -> Rect {
        if row == 0 { self.clip } else { self.body_clip }
    }

    fn lifted(&self, row: usize, rect: Rect) -> Rect {
        if row == 0 {
            rect.translate(egui::vec2(0.0, self.lift))
        } else {
            rect
        }
    }
}

/// The measured content sizes of a grid's cells, row by row: those the
/// previous frame measured, which lay out this frame, and this frame's.
pub(crate) struct CellSizes {
    id: Id,
    stored: Vec<Vec2>,
    measured: Vec<Vec2>,
}

impl CellSizes {
    /// The sizes the grid `base` stored for its `count` cells, or zeros when
    /// it has a different number of cells now.
    pub(crate) fn read(ui: &Ui, base: Id, count: usize) -> Self {
        let id = base.with("sizes");
        let stored: Vec<Vec2> = ui.data(|data| data.get_temp(id)).unwrap_or_default();
        let stored = if stored.len() == count {
            stored
        } else {
            vec![Vec2::ZERO; count]
        };
        Self {
            id,
            stored,
            measured: vec![Vec2::ZERO; count],
        }
    }

    /// The sizes the previous frame measured.
    pub(crate) fn stored(&self) -> &[Vec2] {
        &self.stored
    }

    /// Record the size cell `index` measured this frame.
    pub(crate) fn record(&mut self, index: usize, size: Vec2) {
        self.measured[index] = size;
    }

    /// Store this frame's sizes and, when a cell's changed, discard the
    /// frame for `reason` so the next lays out with them.
    pub(crate) fn finish(self, ui: &Ui, reason: &'static str) {
        let changed = self
            .measured
            .iter()
            .zip(&self.stored)
            .any(|(now, before)| (*now - *before).length() > 0.5);
        if changed {
            ui.data_mut(|data| data.insert_temp(self.id, self.measured));
            ui.ctx().request_discard(reason);
        }
    }
}

/// Column widths and row heights, with row 0 the header row.
pub(crate) struct Geometry {
    pub(crate) widths: Vec<f32>,
    pub(crate) heights: Vec<f32>,
}

impl Geometry {
    /// The widths and heights of a grid of `rows` body rows and `columns`
    /// columns whose cells' contents measured `sizes`, row by row, stretched
    /// to fill `available`.
    pub(crate) fn measure(
        sizes: &[Vec2],
        rows: usize,
        columns: usize,
        available: f32,
        density: Density,
    ) -> Self {
        let pad = cell_padding(density);
        let pad_x = pad.x * 2.0;
        let mut widths: Vec<f32> = (0..columns)
            .map(|col| {
                (0..=rows).map(|row| sizes[row * columns + col].x).fold(0.0, f32::max) + pad_x
            })
            .collect();
        let total: f32 = widths.iter().sum();
        if total < available && total > 0.0 {
            let scale = available / total;
            for width in &mut widths {
                *width *= scale;
            }
        }
        let pad_y = pad.y;
        let min_height = match density {
            Density::Default => foundations::ROW_HEIGHT,
            Density::Compact => foundations::ROW_HEIGHT_COMPACT,
        };
        let heights = (0..=rows)
            .map(|row| {
                let content =
                    (0..columns).map(|col| sizes[row * columns + col].y).fold(0.0, f32::max);
                if row == 0 {
                    content.max(foundations::TEXT_MICRO * foundations::LINE_HEIGHT)
                        + foundations::SPACE_DETAIL * 2.0
                        + foundations::BORDER_WIDTH
                } else {
                    (content + pad_y * 2.0 + foundations::BORDER_WIDTH).max(min_height)
                }
            })
            .collect();
        Self { widths, heights }
    }

    pub(crate) fn size(&self) -> Vec2 {
        egui::vec2(self.widths.iter().sum(), self.heights.iter().sum())
    }

    pub(crate) fn row_rect(&self, table: Rect, row: usize) -> Rect {
        let top = table.top() + self.heights[..row].iter().sum::<f32>();
        Rect::from_min_size(
            egui::pos2(table.left(), top),
            egui::vec2(table.width(), self.heights[row]),
        )
    }

    pub(crate) fn cell_rect(&self, table: Rect, pos: Pos) -> Rect {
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
pub(crate) struct Pos {
    pub(crate) row: usize,
    pub(crate) col: usize,
}

/// Where a cell is, in the grid and on the screen, and the room its content
/// takes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CellPlace {
    pub(crate) pos: Pos,
    pub(crate) rect: Rect,
    /// The content's size, measured in the previous frame.
    pub(crate) size: Vec2,
}

/// Where one key press moves the focus from `from`, in a grid whose last
/// cell is `last`, or `None` for a key the grid does not move with.
pub(crate) fn navigate(from: Pos, key: Key, modifiers: Modifiers, last: Pos) -> Option<Pos> {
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

/// The control that fills a cell, by row id (`None` for the header row)
/// and column.
pub(crate) type Controls = Vec<(Option<Id>, usize, Id)>;

/// The ids of a grid's cells and their focus targets.
pub(crate) struct GridIds<'a> {
    pub(crate) base: Id,
    pub(crate) rows: Vec<Id>,
    /// The control that fills a cell, by row id (`None` for the header row)
    /// and column, from the previous frame.
    pub(crate) controls: Controls,
    pub(crate) columns: &'a [Column<'a>],
    /// Whether grid column 0 is the row itself, as in a treegrid, so the
    /// columns start at grid column 1.
    pub(crate) row_focus: bool,
}

impl GridIds<'_> {
    /// The controls that filled the cells of the grid `base` in the
    /// previous frame.
    pub(crate) fn stored_controls(ui: &Ui, base: Id) -> Controls {
        ui.data(|data| data.get_temp(base.with("controls"))).unwrap_or_default()
    }

    /// Store the controls that filled the cells this frame.
    pub(crate) fn store_controls(&self, ui: &Ui, controls: Controls) {
        ui.data_mut(|data| data.insert_temp(self.base.with("controls"), controls));
    }

    pub(crate) fn row_key(&self, row: usize) -> Option<Id> {
        row.checked_sub(1).map(|index| self.rows[index])
    }

    pub(crate) fn cell(&self, pos: Pos) -> Id {
        self.base.with(("cell", self.row_key(pos.row), pos.col))
    }

    pub(crate) fn sort(&self, col: usize) -> Id {
        self.base.with(("sort", col))
    }

    pub(crate) fn control(&self, pos: Pos) -> Option<Id> {
        let row = self.row_key(pos.row);
        self.controls
            .iter()
            .find(|(at, col, _)| *at == row && *col == pos.col)
            .map(|(.., control)| *control)
    }

    /// The index of the column `pos` is in, which assistive technology
    /// reads; `None` for a treegrid's row itself, which is in no column.
    pub(crate) fn column_index(&self, pos: Pos) -> Option<usize> {
        if self.row_focus {
            pos.col.checked_sub(1)
        } else {
            Some(pos.col)
        }
    }

    /// The column at grid column `col`.
    fn column(&self, col: usize) -> Option<&Column<'_>> {
        let index = self.column_index(Pos { row: 0, col })?;
        self.columns.get(index)
    }

    /// The widget that takes the focus for row `row` itself in a treegrid.
    pub(crate) fn row(&self, row: usize) -> Id {
        self.base.with(("row", self.row_key(row)))
    }

    /// The widget that takes the focus for the cell, or the treegrid row, at
    /// `pos`.
    pub(crate) fn target(&self, pos: Pos) -> Id {
        if self.row_focus && pos.col == 0 {
            self.row(pos.row)
        } else if pos.row == 0 && self.column(pos.col).is_some_and(|c| c.sort_key.is_some()) {
            self.sort(pos.col)
        } else {
            self.control(pos).unwrap_or_else(|| self.cell(pos))
        }
    }

    /// The position of a remembered cell, if its row is still shown.
    pub(crate) fn remembered_pos(&self, remembered: Option<(Option<Id>, usize)>) -> Option<Pos> {
        let (row, col) = remembered?;
        let row = match row {
            None => 0,
            Some(id) => self.rows.iter().position(|row| *row == id)? + 1,
        };
        let shown = self.column(col).is_some() || (self.row_focus && col == 0 && row > 0);
        shown.then_some(Pos { row, col })
    }
}

/// The grid's focus this frame.
#[derive(Debug, Default)]
pub(crate) struct GridFocus {
    pub(crate) grid: bool,
    /// The cell that had the focus at the start of the frame.
    pub(crate) focused: Option<Pos>,
    /// The cell the keys moved the focus to.
    pub(crate) moved: Option<Pos>,
    /// Whether the move selects the row it lands on.
    pub(crate) selects: bool,
    /// The cell clicked this frame.
    pub(crate) clicked: Option<Pos>,
    /// The cell that has the focus at the end of the frame.
    pub(crate) holds: Option<Pos>,
    /// The single Tab stop.
    pub(crate) tab_stop: Option<Pos>,
    /// Tab or Shift+Tab is taking the focus out of the grid.
    pub(crate) leaving: Option<egui::FocusDirection>,
    /// The focus is in the table: on a cell, on a control in one, or on a
    /// plain table's scroll region.
    pub(crate) within: bool,
}

impl GridFocus {
    /// The grid's focus at the start of the frame, after this frame's keys,
    /// which `step` turns into moves from a cell.
    pub(crate) fn read(
        ui: &Ui,
        ids: &GridIds<'_>,
        last: Pos,
        entry: Pos,
        step: &mut dyn FnMut(Pos, Key, Modifiers) -> Option<Pos>,
    ) -> Self {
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
            if let Some(to) = step(at, key, modifiers) {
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
    pub(crate) fn current(&self) -> Option<Pos> {
        if self.leaving.is_some() {
            return None;
        }
        self.moved.or(self.focused)
    }

    /// Whether drawing `row` matters to the focus, so it is drawn even when
    /// scrolled out of view.
    pub(crate) fn involves(&self, row: usize) -> bool {
        self.current().is_some_and(|at| at.row == row)
    }

    /// The sense of the focus target at `pos`: focusable only at the Tab stop.
    pub(crate) fn sense(&self, pos: Pos) -> Sense {
        if self.grid && self.tab_stop == Some(pos) {
            Sense::click()
        } else {
            Sense::CLICK
        }
    }

    pub(crate) fn track(&mut self, response: &Response, pos: Pos) {
        if response.has_focus() {
            self.holds = Some(pos);
        }
        if response.clicked() {
            self.holds = Some(pos);
        }
    }

    /// Finish the focus target `response`, which fills `rect` at `pos`: note
    /// whether it holds the focus, draw its ring, and scroll it into view
    /// when the keys moved the focus to it.
    pub(crate) fn settle(
        &mut self,
        ui: &Ui,
        response: &Response,
        pos: Pos,
        rect: Rect,
        p: Palette,
    ) {
        self.track(response, pos);
        ring_inside(ui, response, rect, p);
        if self.moved == Some(pos) {
            response.scroll_to_me(None);
        }
    }

    /// Whether `response`, at `pos`, was clicked. The click gives it the
    /// focus, unless a control fills the cell and takes the focus instead.
    pub(crate) fn take_click(&mut self, response: &Response, pos: Pos, has_control: bool) -> bool {
        if !response.clicked() {
            return false;
        }
        if !has_control {
            response.request_focus();
        }
        self.clicked = Some(pos);
        true
    }

    /// Remember the focused cell, and finish moving the focus out of the
    /// grid on Tab.
    pub(crate) fn write(&self, ui: &Ui, ids: &GridIds<'_>) {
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

/// A table's or treegrid's caption, above it in emphasis base text: a line
/// of Armature's line height with `SPACE_3` around it, measured from the
/// table's edges inside the focus inset that follows.
pub(crate) fn caption(ui: &mut Ui, words: &str) {
    let inset = foundations::FOCUS_WIDTH + foundations::FOCUS_OFFSET;
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    ui.add_space(foundations::SPACE_3);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), line), Sense::hover());
    let text = rect.with_min_x(rect.left() + inset + foundations::SPACE_3);
    let builder = egui::UiBuilder::new()
        .max_rect(text)
        .layout(egui::Layout::left_to_right(egui::Align::Center));
    ui.scope_builder(builder, |ui| {
        ui.label(
            egui::RichText::new(words).font(foundations::emphasis(ui, foundations::TEXT_BASE)),
        );
    });
    ui.add_space(foundations::SPACE_3 - inset);
}

/// What decides how a body row looks. The header row always looks the same.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct RowState {
    pub(crate) selected: bool,
    /// Whether the row is under the pointer or holding the focus.
    pub(crate) active: bool,
    /// Whether the table stripes every second row.
    pub(crate) striped: bool,
}

/// Paint row `row`'s surface, selection cue and bottom border: the header
/// row's canvas; a selected row's surface and accent cue; the hover surface
/// on an active row; else, when striped, the stripe on every second row.
pub(crate) fn paint_row(
    painter: &egui::Painter,
    rect: Rect,
    row: usize,
    state: RowState,
    p: Palette,
) {
    let fill = if row == 0 {
        Some(p.canvas)
    } else if state.selected {
        Some(p.selected)
    } else if state.active {
        Some(p.hover)
    } else if state.striped && row.is_multiple_of(2) {
        Some(p.stripe)
    } else {
        None
    };
    if let Some(fill) = fill {
        painter.rect_filled(rect, 0.0, fill);
    }
    if row > 0 && state.selected {
        let cue = Rect::from_min_size(
            rect.min,
            egui::vec2(foundations::CUE_WIDTH, rect.height() - foundations::BORDER_WIDTH),
        );
        painter.rect_filled(cue, 0.0, p.accent);
    }
    painter.line_segment(
        [
            rect.left_bottom() - egui::vec2(0.0, foundations::BORDER_WIDTH / 2.0),
            rect.right_bottom() - egui::vec2(0.0, foundations::BORDER_WIDTH / 2.0),
        ],
        Stroke::new(foundations::BORDER_WIDTH, p.line),
    );
}

/// The widget of the cell at `cell_place`, which senses `sense`, and its node: a
/// `role` in row `row_index` as assistive technology counts rows.
///
/// The cell is a widget of its row before its node is written, so the node
/// is the row's child; a node written first would hang from the root of the
/// tree. egui gives only a focusable widget its bounds, so the node takes
/// the cell's rectangle here.
pub(crate) fn cell_widget(
    ui: &Ui,
    ids: &GridIds<'_>,
    cell_place: CellPlace,
    sense: Sense,
    role: Role,
    row_index: usize,
) -> Response {
    let CellPlace { pos, rect, .. } = cell_place;
    let response = ui.interact(rect, ids.cell(pos), sense);
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_bounds(crate::a11y::bounds(rect));
        node.set_role(role);
        node.set_row_index(row_index);
        if let Some(index) = ids.column_index(pos) {
            node.set_column_index(index);
        }
    });
    response
}

/// Where a body cell is and how its content is set.
pub(crate) struct BodyCell {
    pub(crate) place: CellPlace,
    pub(crate) role: Role,
    /// The row as assistive technology counts them, with any open details.
    pub(crate) row_index: usize,
    pub(crate) numeric: bool,
    pub(crate) density: Density,
    pub(crate) font: FontId,
}

/// What drawing a body cell produced.
pub(crate) struct DrawnBody {
    /// The content's size this frame.
    pub(crate) size: Vec2,
    /// The control that fills the cell, if one does.
    pub(crate) control: Option<Response>,
    /// Whether the cell itself was clicked, in a grid.
    pub(crate) clicked: bool,
}

/// Draw a body cell: the content `draw` draws, with the cell's grid
/// behaviour. `draw` returns the control that fills the cell, if one does;
/// the control then takes the focus in place of the cell. Outside a grid the
/// cell takes neither the focus nor clicks.
pub(crate) fn body_cell(
    ui: &mut Ui,
    ids: &GridIds<'_>,
    cell: BodyCell,
    focus: &mut GridFocus,
    draw: impl FnOnce(&mut Ui) -> Option<Response>,
) -> DrawnBody {
    let BodyCell {
        place: cell_place,
        role,
        row_index,
        numeric,
        density,
        font,
    } = cell;
    let CellPlace { pos, rect, size } = cell_place;
    let p = foundations::palette(ui);
    let has_control = ids.control(pos).is_some();
    let sense = if !focus.grid {
        Sense::hover()
    } else if has_control {
        Sense::CLICK
    } else {
        focus.sense(pos)
    };
    let response = cell_widget(ui, ids, cell_place, sense, role, row_index);
    let strip = place(rect, cell_padding(density), size);
    let mut content = content_ui(ui, response.id, strip, numeric, font);
    let control = draw(&mut content);
    if let Some(control) = &control {
        focus.track(control, pos);
        if focus.moved == Some(pos) {
            control.scroll_to_me(None);
        }
    }
    // The focus target comes from the previous frame's controls, so in the
    // frame a control appears or disappears the cell may still be it.
    if focus.grid && (!has_control || control.is_none()) {
        focus.settle(ui, &response, pos, rect, p);
    }
    DrawnBody {
        size: content.min_rect().size(),
        control,
        clicked: focus.grid && focus.take_click(&response, pos, has_control),
    }
}

/// Column `column`'s heading at `cell_place`: its words, or a sort button named
/// by `sort_label` when the column sorts, showing `sorted`.
pub(crate) fn heading<'a>(
    ui: &mut Ui,
    ids: &GridIds<'_>,
    column: Column<'a>,
    sorted: Option<SortDirection>,
    sort_label: &dyn Fn(&str) -> String,
    cell_place: CellPlace,
    focus: &mut GridFocus,
) -> Drawn<'a> {
    let CellPlace { pos, rect, size } = cell_place;
    let p = foundations::palette(ui);
    let cell_id = ids.cell(pos);
    let focusable = focus.grid && column.sort_key.is_none();
    let sense = if focusable {
        focus.sense(pos)
    } else {
        Sense::hover()
    };
    let cell_response = cell_widget(ui, ids, cell_place, sense, Role::ColumnHeader, 0);
    ui.ctx().accesskit_node_builder(cell_id, |node| {
        node.set_label(column.label);
        if let Some(direction) = sorted {
            node.set_sort_direction(match direction {
                SortDirection::Ascending => accesskit::SortDirection::Ascending,
                SortDirection::Descending => accesskit::SortDirection::Descending,
            });
        }
    });
    let font = foundations::emphasis(ui, foundations::TEXT_MICRO);
    let pad = egui::vec2(foundations::SPACE_4, foundations::SPACE_DETAIL);
    let strip = place(rect, pad, size);
    let Some(key) = column.sort_key else {
        if focusable {
            focus.settle(ui, &cell_response, pos, rect, p);
        }
        let words = ui.painter().layout_no_wrap(column.label.to_owned(), font, p.muted);
        let line = foundations::TEXT_MICRO * foundations::LINE_HEIGHT;
        let size = egui::vec2(words.size().x, line);
        let at = egui::pos2(
            start(strip, size.x, column.numeric),
            strip.center().y - words.size().y / 2.0,
        );
        ui.painter().galley(at, words, p.muted);
        return Drawn::sized(size);
    };
    // The sort button belongs to its column heading in the
    // accessibility tree.
    let inside = egui::UiBuilder::new()
        .id_salt(("heading", pos.col))
        .max_rect(rect)
        .accessibility_parent(cell_id);
    let mut ui = ui.new_child(inside);
    let ui = &mut ui;
    let icon = foundations::TEXT_SMALL;
    let colour = if sorted.is_some() { p.ink } else { p.muted };
    let words = ui.painter().layout_no_wrap(column.label.to_owned(), font, colour);
    let button_size = egui::vec2(
        words.size().x + foundations::SPACE_CONTROL + icon + foundations::SPACE_1 * 2.0,
        foundations::target_size(ui),
    );
    let button_rect = Rect::from_min_size(
        egui::pos2(
            start(strip, button_size.x, column.numeric),
            strip.center().y - button_size.y / 2.0,
        ),
        button_size,
    );
    let sense = if focus.grid {
        focus.sense(pos)
    } else {
        Sense::click()
    };
    let response = ui.interact(button_rect, ids.sort(pos.col), sense);
    let name = sort_label(column.label);
    response.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, &name));
    focus.track(&response, pos);
    if response.hovered() {
        ui.painter().rect_filled(button_rect, foundations::RADIUS_BASE, p.hover);
    }
    let text_at = button_rect.left_center() + egui::vec2(foundations::SPACE_1, 0.0);
    let text_height = words.size().y;
    ui.painter().galley(text_at - egui::vec2(0.0, text_height / 2.0), words, colour);
    let icon_rect = Rect::from_center_size(
        button_rect.right_center() - egui::vec2(foundations::SPACE_1 + icon / 2.0, 0.0),
        Vec2::splat(icon),
    );
    let faint = sorted.is_none() && !response.hovered();
    let icon_colour = if faint {
        colour.gamma_multiply(foundations::SORT_OPACITY)
    } else {
        colour
    };
    let glyph = match sorted {
        Some(SortDirection::Ascending) => Icon::ArrowUp,
        Some(SortDirection::Descending) => Icon::ArrowDown,
        None => Icon::ArrowUpDown,
    };
    icons::paint(ui.painter(), icon_rect, glyph, icon_colour);
    atoms::focus_ring(ui, &response, p);
    let mut drawn = Drawn::sized(button_size);
    if response.clicked() {
        response.request_focus();
        drawn.clicked = Some(Clicked::Sort(key));
    }
    if focus.moved == Some(pos) {
        response.scroll_to_me(None);
    }
    drawn
}

/// What a click on the table asked for.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Clicked<'a> {
    Sort(&'a str),
    Row(usize),
}

/// What drawing one cell produced.
pub(crate) struct Drawn<'a> {
    pub(crate) size: Vec2,
    pub(crate) control: Option<Id>,
    pub(crate) clicked: Option<Clicked<'a>>,
}

impl Drawn<'_> {
    pub(crate) fn sized(size: Vec2) -> Self {
        Self {
            size,
            control: None,
            clicked: None,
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
