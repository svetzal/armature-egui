//! Shared rendering for native tables and keyboard grids.
use crate::a11y::BoundedScope as _;
use crate::foundations::{self, Palette};
use crate::keys;
use egui::{
    AsIdSalt, Color32, FontId, Id, IdSalt, Key, Rect, Response, RichText, Role, Sense, Stroke, Ui,
    Vec2,
};
pub(crate) mod grid;
use grid::{
    CellSizes, Clicked, Drawn, Geometry, GridFocus, GridIds, Placement, Pos, paint_row, place,
    ring_inside,
};

/// A [`TableFrame`] heading, also available as [`crate::molecules::TableHeading`].
/// The same column describes a [`DataTable`] or treegrid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "pass the heading to a table"]
pub struct Column<'a> {
    label: &'a str,
    pub(crate) numeric: bool,
    pub(crate) sort_key: Option<&'a str>,
    row_label: bool,
}

impl<'a> Column<'a> {
    /// A column headed `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            numeric: false,
            sort_key: None,
            row_label: false,
        }
    }

    /// Align the column's heading and cells to the trailing edge, for numbers,
    /// and set the cells' text in [`foundations::tabular`] figures.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    /// Make the heading a sort button that asks to sort by `key`.
    pub fn sort_key(mut self, key: &'a str) -> Self {
        self.sort_key = Some(key);
        self
    }

    /// Mark the column that names each row. A native [`TableFrame`] exposes it
    /// as a row header. In a selectable table its cells
    /// are emphasised, each holds a button named by its words, which the grid
    /// focuses in place of the cell and which selects the row, and Tab lands
    /// on it in the selected row.
    pub fn row_label(mut self) -> Self {
        self.row_label = true;
        self
    }
}

/// The order of a sorted column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortDirection {
    /// Smallest first.
    #[default]
    Ascending,
    /// Largest first.
    Descending,
}

/// How much room a [`DataTable`]'s cells take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    /// Rows at least 44 points tall, with 12 points above and below the text.
    #[default]
    Default,
    /// Rows at least 34 points tall, with 6 points above and below the text.
    Compact,
}

/// What the person asked a [`DataTable`] to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataTableIntent<K> {
    /// Sort by the column with this sort key. The application decides the
    /// direction, usually the opposite of the current one.
    Sort(String),
    /// Select the row with this key.
    Selected(K),
}

/// A sort button's name as a function of the column label.
pub(crate) type SortLabel<'a> = Box<dyn Fn(&str) -> String + 'a>;

/// Content drawn in place of an empty table's words.
type EmptyContent<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// A table of records with sortable headings and selectable rows: Armature's
/// `data_table`.
///
/// The application owns the rows, their order and the selection. Each frame
/// it passes them in, and [`DataTable::show`] returns what the person asked
/// for. A cell closure draws each cell's content; draw text with
/// [`cell_text`] and a muted second line with [`cell_detail`].
///
/// A table with a sortable column or selectable rows is a grid, and one Tab
/// stop. Tab lands on the cell focused last, else a cell in the selected row,
/// else the first data cell. The arrow keys move one cell, Up and Down by row
/// and Left and Right by column, without wrapping. Home and End go to the
/// first and last cell in the row; Ctrl+Home and Ctrl+End to the first cell
/// in the grid (in the header row) and the last. The header row is part of
/// the grid: Enter or Space on a sort heading returns
/// [`DataTableIntent::Sort`], and the focus stays on the heading. In a
/// selectable table, moving to another body row with Up, Down, Ctrl+Home or
/// Ctrl+End selects it; Left, Right, Home, End and the header row leave the
/// selection alone, and Enter, Space or a click selects. A cell whose only
/// content is one control takes the focus on the control itself, as the
/// row-label cell's button does in a selectable table. The focused
/// cell scrolls into view and keeps the focus across redraws.
///
/// A table with neither is a plain table, with no keyboard behaviour of its
/// own.
///
/// The headings stay in view at the top of the table's scroll region while
/// the rows scroll beneath them, and the rows take no pointer input there.
/// While the focus is in the table the headings scroll with the rows, so
/// they never cover the focused cell.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{Column, DataTable, DataTableIntent, cell_text};
///
/// let trees = [(1, "Alder", 12), (2, "Birch", 30)];
/// let mut selected = None;
/// let columns = [Column::new("Name").row_label().sort_key("name"), Column::new("Age").numeric()];
/// let keys: Vec<_> = trees.iter().map(|(key, ..)| *key).collect();
/// let intent = DataTable::new("trees", "Trees", &columns).selectable().show(
///     ui,
///     &keys,
///     selected.as_ref(),
///     |ui, key, column| {
///         let (_, name, age) = trees.iter().find(|(k, ..)| k == key).unwrap();
///         match column {
///             0 => cell_text(ui, name),
///             _ => cell_text(ui, &age.to_string()),
///         }
///     },
/// );
/// if let Some(DataTableIntent::Selected(key)) = intent {
///     selected = Some(key);
/// }
/// # });
/// ```
#[must_use = "draw the table with `show`"]
pub struct DataTable<'a> {
    frame: TableFrame<'a>,
    selectable: bool,
}

impl<'a> DataTable<'a> {
    /// A table named by `caption`, with these columns.
    pub fn new(id_salt: impl AsIdSalt, caption: &'a str, columns: &'a [Column<'a>]) -> Self {
        Self {
            frame: TableFrame::new(id_salt, caption, columns),
            selectable: false,
        }
    }

    /// Name the table with its caption without drawing it.
    pub fn caption_hidden(mut self) -> Self {
        self.frame = self.frame.caption_hidden();
        self
    }

    /// Whether every second row takes the `stripe` surface. Default `true`.
    pub fn striped(mut self, striped: bool) -> Self {
        self.frame = self.frame.striped(striped);
        self
    }

    /// The room the cells take. Default [`Density::Default`].
    pub fn density(mut self, density: Density) -> Self {
        self.frame = self.frame.density(density);
        self
    }

    /// The rows are sorted by the column with this sort key, in this order.
    pub fn sort(mut self, key: &'a str, direction: SortDirection) -> Self {
        self.frame = self.frame.sort(key, direction);
        self
    }

    /// A sort button's name, as a function of the column label, so a
    /// translation controls the word order. Default "Sort by Name".
    pub fn sort_label(mut self, label: impl Fn(&str) -> String + 'a) -> Self {
        self.frame = self.frame.sort_label(label);
        self
    }

    /// The words shown when there are no rows. Default "No records to
    /// display.".
    pub fn empty_label(mut self, label: &'a str) -> Self {
        self.frame = self.frame.empty_label(label);
        self
    }

    /// Draw this in place of the empty words when there are no rows, such as
    /// an [`crate::molecules::empty_state`].
    pub fn empty(mut self, empty: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.frame = self.frame.empty(empty);
        self
    }

    /// Let the person select a row.
    pub fn selectable(mut self) -> Self {
        self.selectable = true;
        self
    }

    /// Draw the table for `rows`, keyed by the application, with the
    /// `selected` row. `cell` draws the content of one cell, given the row
    /// and the column index. When the cell's only content is one control,
    /// return that control's response so the grid can focus it; otherwise
    /// return `None`.
    pub fn show<K: Clone + PartialEq + AsIdSalt>(
        self,
        ui: &mut Ui,
        rows: &[K],
        selected: Option<&K>,
        mut cell: impl FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> Option<DataTableIntent<K>> {
        let grid = self.selectable || self.frame.columns.iter().any(|c| c.sort_key.is_some());
        self.frame.render(
            ui,
            rows,
            selected,
            &mut Body {
                grid,
                selectable: self.selectable,
                row_header: None,
                details: Vec::new(),
                cell: &mut |ui, key, col, _| cell(ui, key, col),
                detail: &mut |_, _| {},
            },
        )
    }
}

/// The disclosure target for a record in a [`TableFrame`]. The application
/// decides which rows have one and owns the expanded state.
#[derive(Clone, Copy, Debug)]
pub struct TableDetail {
    id: Id,
    expanded: bool,
}

impl TableDetail {
    /// Draw a disclosure linked to this record's detail. Toggle the record
    /// in the application's expanded set when the response is clicked.
    pub fn disclosure(self, ui: &mut Ui, label: &str) -> Response {
        let font = foundations::emphasis(ui, foundations::TEXT_CONTROL);
        let words =
            ui.painter()
                .layout_no_wrap(label.to_owned(), font, foundations::palette(ui).ink);
        ui.set_width(words.size().x + crate::atoms::DISCLOSURE_INDENT + foundations::SPACE_2);
        let response = crate::atoms::disclosure(ui, label, self.expanded, self.id);
        if response.clicked() {
            response.request_focus();
        }
        response
    }

    fn show(
        self,
        ui: &mut Ui,
        index: usize,
        rect: Rect,
        clip: Rect,
        frame: &TableFrame<'_>,
        draw: impl FnOnce(&mut Ui),
    ) -> f32 {
        let mut row = ui.new_child(
            egui::UiBuilder::new()
                .scope_id(self.id)
                .max_rect(rect)
                .accessibility_role(Role::Row),
        );
        row.set_clip_rect(clip);
        row.ctx().accesskit_node_builder(self.id, |node| {
            node.set_bounds(crate::a11y::bounds(rect));
            node.set_row_index(index);
        });
        let pad = grid::cell_padding(frame.density);
        // Anchor the content to the viewport while the row scrolls horizontally.
        let mut inner = rect;
        inner.min.x = rect.left().max(clip.left());
        inner.max.x = rect.right().min(clip.right()).max(inner.min.x + 2.0 * pad.x);
        let mut cell = row.new_child(
            egui::UiBuilder::new()
                .scope_id(self.id.with("content"))
                .max_rect(inner.shrink2(pad))
                .accessibility_role(Role::Cell),
        );
        cell.ctx().accesskit_node_builder(cell.unique_id(), |node| {
            node.set_bounds(crate::a11y::bounds(rect));
            node.set_row_index(index);
            node.set_column_index(0);
            node.set_column_span(frame.columns.len());
        });
        cell.spacing_mut().item_spacing.y = foundations::SPACE_2;
        cell.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        draw(&mut cell);
        cell.min_rect().height() + 2.0 * pad.y + foundations::BORDER_WIDTH
    }
}

type CellContent<'a, K> =
    dyn FnMut(&mut Ui, &K, usize, Option<TableDetail>) -> Option<Response> + 'a;
struct Body<'a, K> {
    grid: bool,
    selectable: bool,
    row_header: Option<usize>,
    details: Vec<Option<TableDetail>>,
    cell: &'a mut CellContent<'a, K>,
    detail: &'a mut dyn FnMut(&mut Ui, &K),
}

impl<K> Body<'_, K> {
    fn add_details(&self, geometry: &mut Geometry, measured: &[Vec2], density: Density) {
        let min_height = match density {
            Density::Default => foundations::ROW_HEIGHT,
            Density::Compact => foundations::ROW_HEIGHT_COMPACT,
        };
        // Spanning rows add height, never width. Record cells keep their
        // logical indices for stable keys when a preceding detail opens.
        if !measured.is_empty() {
            let mut heights = Vec::with_capacity(geometry.heights.len() + measured.len());
            let mut measured = measured.iter();
            for (index, height) in geometry.heights.iter().enumerate() {
                heights.push(*height);
                if self.open_at(index).is_some() {
                    heights.push(measured.next().unwrap().y.max(min_height));
                }
            }
            geometry.heights = heights;
        }
    }

    fn open_count(&self) -> usize {
        self.details.iter().flatten().filter(|detail| detail.expanded).count()
    }

    fn open_at(&self, row: usize) -> Option<TableDetail> {
        self.details
            .get(row.checked_sub(1)?)
            .copied()
            .flatten()
            .filter(|detail| detail.expanded)
    }
}

// A form may contain arbitrarily nested controls. Walk widget parents
// without reading responses, which would process clicks.
fn descendant_rect(widgets: &egui::WidgetRects, table: Id, focused: Id) -> Option<Rect> {
    let mut widget = widgets.get(focused)?;
    let rect = widget.rect;
    while widget.parent_id != table {
        if widget.parent_id == widget.id {
            return None;
        }
        widget = widgets.get(widget.parent_id)?;
    }
    Some(rect)
}

fn focus_inside(ui: &Ui) -> bool {
    let Some(focused) = ui.memory(egui::Memory::focused) else {
        return false;
    };
    ui.ctx()
        .viewport(|v| descendant_rect(&v.prev_pass.widgets, ui.unique_id(), focused).is_some())
}

// Scroll only on focus entry so manual scrolling remains possible.
fn reveal_control(ui: &Ui) {
    let Some(id) = ui.memory(|m| m.focused().filter(|id| !m.had_focus_last_frame(*id))) else {
        return;
    };
    if let Some(rect) =
        ui.ctx().viewport(|v| descendant_rect(&v.this_pass.widgets, ui.unique_id(), id))
    {
        ui.scroll_to_rect(rect.expand(foundations::FOCUS_OFFSET + foundations::FOCUS_WIDTH), None);
    }
}

/// A captioned table with independently focusable controls, including its
/// sortable headings. The application supplies the headings and draws each
/// cell. Tab visits controls in reading order. Arrow keys scroll the focused
/// region. For a single Tab stop with cell navigation use [`DataTable`].
#[must_use = "show the table with show or show_with_details"]
pub struct TableFrame<'a> {
    id_salt: IdSalt,
    caption: &'a str,
    columns: &'a [Column<'a>],
    caption_hidden: bool,
    striped: bool,
    density: Density,
    sort: Option<(&'a str, SortDirection)>,
    sort_label: SortLabel<'a>,
    empty_label: &'a str,
    empty: Option<EmptyContent<'a>>,
}

impl<'a> TableFrame<'a> {
    /// A table named by `caption`, with these columns.
    pub fn new(id_salt: impl AsIdSalt, caption: &'a str, columns: &'a [Column<'a>]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            caption,
            columns,
            caption_hidden: false,
            striped: true,
            density: Density::Default,
            sort: None,
            sort_label: Box::new(|label| format!("Sort by {label}")),
            empty_label: "No records to display.",
            empty: None,
        }
    }

    /// Name the table with its caption without drawing it.
    pub fn caption_hidden(mut self) -> Self {
        self.caption_hidden = true;
        self
    }

    /// Whether every second row takes the `stripe` surface. Default `true`.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// The room the cells take. Default [`Density::Default`].
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// The rows are sorted by the column with this sort key, in this order.
    pub fn sort(mut self, key: &'a str, direction: SortDirection) -> Self {
        self.sort = Some((key, direction));
        self
    }

    /// A sort button's name, as a function of the column label, so a
    /// translation controls the word order. Default "Sort by Name".
    pub fn sort_label(mut self, label: impl Fn(&str) -> String + 'a) -> Self {
        self.sort_label = Box::new(label);
        self
    }

    /// The words shown when there are no rows. Default "No records to
    /// display.".
    pub fn empty_label(mut self, label: &'a str) -> Self {
        self.empty_label = label;
        self
    }

    /// Draw this in place of the empty words when there are no rows, such as
    /// an [`crate::molecules::empty_state`].
    pub fn empty(mut self, empty: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.empty = Some(Box::new(empty));
        self
    }

    /// Draw native cells. Returns the key of the requested sort, if any.
    pub fn show<K: Clone + PartialEq + AsIdSalt>(
        self,
        ui: &mut Ui,
        rows: &[K],
        mut cell: impl FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> Option<String> {
        self.show_with_details(ui, rows, |_| None, |ui, key, col, _| cell(ui, key, col), |_, _| {})
    }

    /// Draw each record followed by its open detail, returning the requested sort key.
    /// `expansion` supplies `None` for a record without a disclosure and
    /// `Some(open)` otherwise. In the action cell call [`TableDetail::disclosure`].
    /// Draw ordinary fields in `detail`, with drafts keyed by record in the application.
    /// Only expanded records call `detail`. Keys must be unique and stable.
    pub fn show_with_details<K: Clone + PartialEq + AsIdSalt>(
        self,
        ui: &mut Ui,
        rows: &[K],
        expansion: impl Fn(&K) -> Option<bool>,
        mut cell: impl FnMut(&mut Ui, &K, usize, Option<TableDetail>) -> Option<Response>,
        mut detail: impl FnMut(&mut Ui, &K),
    ) -> Option<String> {
        let base = ui.make_persistent_id((self.id_salt, "detail"));
        let details = rows
            .iter()
            .map(|key| {
                expansion(key).map(|expanded| TableDetail {
                    id: base.with(key),
                    expanded,
                })
            })
            .collect();
        let row_header = self.columns.iter().position(|column| column.row_label);
        match self.render(
            ui,
            rows,
            None,
            &mut Body {
                grid: false,
                selectable: false,
                row_header,
                details,
                cell: &mut cell,
                detail: &mut detail,
            },
        ) {
            Some(DataTableIntent::Sort(key)) => Some(key),
            _ => None,
        }
    }

    fn render<K: Clone + PartialEq + AsIdSalt>(
        self,
        ui: &mut Ui,
        rows: &[K],
        selected: Option<&K>,
        body: &mut Body<'_, K>,
    ) -> Option<DataTableIntent<K>> {
        let p = foundations::palette(ui);
        ui.push_id(self.id_salt, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if !self.caption_hidden && !rows.is_empty() {
                grid::caption(ui, self.caption);
            }
            let inset = foundations::FOCUS_WIDTH + foundations::FOCUS_OFFSET;
            let width = ui.available_width();
            egui::Frame::new()
                .inner_margin(foundations::margin(inset))
                .show(ui, |ui| {
                    ui.set_width(width - inset * 2.0);
                    if rows.is_empty() {
                        self.draw_empty(ui, p);
                        return None;
                    }
                    if body.grid {
                        return egui::ScrollArea::both()
                            .id_salt("cells")
                            .max_height(foundations::CONTROL_HEIGHT * 12.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| self.grid(ui, rows, selected, false, body))
                            .inner;
                    }
                    self.scroll_region(ui, p, |ui, focused| {
                        self.grid(ui, rows, selected, focused, body)
                    })
                })
                .inner
        })
        .inner
    }

    /// A plain table's scroll region: one Tab stop, named by the caption,
    /// whose arrow keys scroll it, as a browser scrolls Armature's focusable
    /// table region. `draw` learns whether the region has the focus.
    fn scroll_region<R>(
        &self,
        ui: &mut Ui,
        p: Palette,
        draw: impl FnOnce(&mut Ui, bool) -> R,
    ) -> R {
        const STEP: f32 = 40.0;
        let id = ui.make_persistent_id("region");
        let rect_id = id.with("rect");
        let last = ui.data(|data| data.get_temp::<Rect>(rect_id)).unwrap_or(Rect::NOTHING);
        let region = ui.interact(last, id, Sense::focusable_noninteractive());
        region.widget_info(|| egui::WidgetInfo::labeled(Role::ScrollView, true, self.caption));
        let mut delta = Vec2::ZERO;
        if region.has_focus() {
            for key in keys::pressed_alone(ui) {
                let step = match key {
                    Key::ArrowUp => egui::vec2(0.0, STEP),
                    Key::ArrowDown => egui::vec2(0.0, -STEP),
                    Key::ArrowLeft => egui::vec2(STEP, 0.0),
                    Key::ArrowRight => egui::vec2(-STEP, 0.0),
                    _ => continue,
                };
                keys::hold_focus(ui);
                delta += step;
            }
        }
        let shown = egui::ScrollArea::both()
            .id_salt("cells")
            .max_height(foundations::CONTROL_HEIGHT * 12.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if delta != Vec2::ZERO {
                    ui.scroll_with_delta(delta);
                }
                draw(ui, region.has_focus())
            });
        let rect = shown.inner_rect;
        if rect != last {
            ui.data_mut(|data| data.insert_temp(rect_id, rect));
        }
        if region.has_focus() {
            ui.painter().rect_stroke(
                rect.expand(foundations::FOCUS_OFFSET + foundations::FOCUS_WIDTH),
                foundations::RADIUS_BASE,
                Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                egui::StrokeKind::Inside,
            );
        }
        shown.inner
    }

    fn draw_empty(self, ui: &mut Ui, p: Palette) {
        if let Some(empty) = self.empty {
            empty(ui);
            return;
        }
        ui.add_space(foundations::SPACE_3);
        ui.add(egui::Label::new(
            RichText::new(self.empty_label)
                .size(foundations::TEXT_BASE)
                .color(p.ink)
                .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT)),
        ));
        ui.add_space(foundations::SPACE_3);
    }

    fn grid<K: Clone + PartialEq + AsIdSalt>(
        &self,
        ui: &mut Ui,
        rows: &[K],
        selected: Option<&K>,
        region_focused: bool,
        body: &mut Body<'_, K>,
    ) -> Option<DataTableIntent<K>> {
        let base = ui.make_persistent_id("grid");
        let row_ids: Vec<Id> = rows.iter().map(|row| base.with(("row", row))).collect();
        let ids = GridIds {
            base,
            rows: row_ids,
            controls: GridIds::stored_controls(ui, base),
            columns: self.columns,
            row_focus: false,
        };
        let grid = body.grid;
        let last = Pos {
            row: rows.len(),
            col: self.columns.len().saturating_sub(1),
        };
        let selected_row = selected.and_then(|key| rows.iter().position(|row| row == key));
        let mut focus = if grid {
            GridFocus::read(ui, &ids, last, self.entry(selected_row), &mut |at, key, modifiers| {
                grid::navigate(at, key, modifiers, last)
            })
        } else {
            GridFocus::default()
        };
        focus.within = region_focused
            || focus.current().is_some()
            || ui.memory(|memory| ids.controls.iter().any(|(.., id)| memory.has_focus(*id)));
        let mut intent = None;
        if let Some(to) = focus.moved {
            let from = focus.focused.map_or(0, |at| at.row);
            if body.selectable && to.row > 0 && to.row != from && focus.selects {
                intent = Some(DataTableIntent::Selected(rows[to.row - 1].clone()));
            }
        }

        let role = if grid { Role::Grid } else { Role::Table };
        let table = egui::UiBuilder::new()
            .accessibility_role(role)
            .accessibility_label(self.caption);
        let drawn = ui.scope_with_bounds(table, |ui| {
            let node = ui.unique_id();
            ui.ctx().accesskit_node_builder(node, |node| {
                node.set_row_count(rows.len() + 1 + body.open_count());
                node.set_column_count(self.columns.len());
            });
            if !grid && !focus.within {
                focus.within = focus_inside(ui);
            }
            let clicked = self.cells(ui, &ids, rows, selected_row, &mut focus, body);
            if !grid {
                reveal_control(ui);
            }
            clicked
        });
        if let Some(clicked) = drawn.inner {
            intent = Some(match clicked {
                Clicked::Sort(key) => DataTableIntent::Sort(key.to_owned()),
                Clicked::Row(row) => DataTableIntent::Selected(rows[row].clone()),
            });
        }
        if grid {
            focus.write(ui, &ids);
        }
        intent
    }

    /// Where Tab enters the grid when no cell in it was focused before: a
    /// cell in the selected row, else the first data cell.
    fn entry(&self, selected_row: Option<usize>) -> Pos {
        let label = self.columns.iter().position(|column| column.row_label).unwrap_or(0);
        match selected_row {
            Some(row) => Pos {
                row: row + 1,
                col: label,
            },
            None => Pos { row: 1, col: 0 },
        }
    }

    fn cells<K: AsIdSalt>(
        &self,
        ui: &mut Ui,
        ids: &GridIds<'_>,
        rows: &[K],
        selected_row: Option<usize>,
        focus: &mut GridFocus,
        body: &mut Body<'_, K>,
    ) -> Option<Clicked<'a>> {
        let p = foundations::palette(ui);
        let count = (rows.len() + 1) * self.columns.len();
        let mut sizes = CellSizes::read(ui, ids.base, count + body.open_count());
        let mut geometry = Geometry::measure(
            sizes.stored(),
            rows.len(),
            self.columns.len(),
            ui.available_width(),
            self.density,
        );
        body.add_details(&mut geometry, &sizes.stored()[count..], self.density);
        let (rect, _) = ui.allocate_exact_size(geometry.size(), Sense::hover());
        let mut controls = Vec::new();
        let mut clicked = None;
        let placement = Placement::new(ui, &geometry, rect, focus.within);
        let mut opened = 0;
        for row in 0..=rows.len() {
            let physical = row + opened;
            let row_rect = placement.row_rect(physical);
            let clip = placement.clip(row);
            let painter = ui.painter().with_clip_rect(clip);
            if clip.intersects(row_rect) || focus.involves(row) {
                let selected = row > 0 && selected_row == Some(row - 1);
                let active = ui.rect_contains_pointer(row_rect) || focus.involves(row);
                paint_row(&painter, row_rect, physical, (selected, active, self.striped), p);
            }
            let builder = egui::UiBuilder::new()
                .id_salt(("row", row))
                .max_rect(row_rect)
                .accessibility_role(Role::Row);
            // The cells take no room in the row's `Ui`, so the row's bounds
            // are its rectangle rather than the room its scope used.
            ui.scope_builder(builder, |ui| {
                ui.set_clip_rect(clip);
                let node = ui.unique_id();
                ui.ctx().accesskit_node_builder(node, |node| {
                    node.set_bounds(crate::a11y::bounds(row_rect));
                    node.set_row_index(physical);
                    if body.selectable && row > 0 {
                        node.set_selected(selected_row == Some(row - 1));
                    }
                });
                for col in 0..self.columns.len() {
                    let pos = Pos { row, col };
                    let cell_rect = placement.cell_rect(physical, col);
                    let index = row * self.columns.len() + col;
                    let size = sizes.stored()[index];
                    let drawn = if row == 0 {
                        self.heading(ui, ids, pos, cell_rect, size, focus, p)
                    } else {
                        self.body_cell(
                            ui,
                            ids,
                            &rows[row - 1],
                            pos,
                            physical,
                            cell_rect,
                            size,
                            focus,
                            body,
                        )
                    };
                    sizes.record(index, drawn.size);
                    if let Some(control) = drawn.control {
                        controls.push((ids.row_key(row), col, control));
                    }
                    if drawn.clicked.is_some() {
                        clicked = drawn.clicked;
                    }
                }
            });
            // A selectable row with the focus in it draws Armature's focus
            // ring inside its edges, over the selection cue.
            if body.selectable && row > 0 && focus.involves(row) {
                painter.rect_stroke(
                    row_rect,
                    0.0,
                    Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                    egui::StrokeKind::Inside,
                );
            }
            if let Some(detail) = body.open_at(row) {
                let index = physical + 1;
                let rect = placement.row_rect(index);
                paint_row(
                    &painter,
                    rect,
                    index,
                    (false, ui.rect_contains_pointer(rect), self.striped),
                    p,
                );
                let height = detail.show(ui, index, rect, clip, self, |ui| {
                    (body.detail)(ui, &rows[row - 1]);
                });
                sizes.record(count + opened, egui::vec2(0.0, height));
                opened += 1;
            }
        }
        sizes.finish(ui, "table cells measured");
        ids.store_controls(ui, controls);
        clicked
    }

    /// A column heading, sorted as the table is.
    // The shared grid renderer takes separate geometry and focus inputs.
    #[allow(clippy::too_many_arguments)]
    fn heading(
        &self,
        ui: &mut Ui,
        ids: &GridIds<'_>,
        pos: Pos,
        rect: Rect,
        size: Vec2,
        focus: &mut GridFocus,
        p: Palette,
    ) -> Drawn<'a> {
        let column = self.columns[pos.col];
        let sorted = self
            .sort
            .filter(|(key, _)| column.sort_key == Some(*key))
            .map(|(_, direction)| direction);
        grid::heading(ui, ids, (column, sorted), &self.sort_label, pos, rect, size, focus, p)
    }

    /// A body cell: the caller's content, with the cell's grid behaviour.
    // The logical position drives focus and the physical row includes open details.
    #[allow(clippy::too_many_arguments)]
    fn body_cell<K>(
        &self,
        ui: &mut Ui,
        ids: &GridIds<'_>,
        row: &K,
        pos: Pos,
        physical: usize,
        rect: Rect,
        size: Vec2,
        focus: &mut GridFocus,
        body: &mut Body<'_, K>,
    ) -> Drawn<'a> {
        let p = foundations::palette(ui);
        let column = self.columns[pos.col];
        let detail = body.details.get(pos.row - 1).copied().flatten();
        let cell_id = ids.cell(pos);
        let has_control = ids.control(pos).is_some();
        // The cell is a widget of its row before its node is written, so the
        // node is the row's child, and it takes the cell's rectangle as its
        // bounds whether or not it can take the focus.
        let sense = if !focus.grid {
            Sense::hover()
        } else if has_control {
            Sense::CLICK
        } else {
            focus.sense(pos)
        };
        let cell_response = ui.interact(rect, cell_id, sense);
        ui.ctx().accesskit_node_builder(cell_id, |node| {
            node.set_bounds(crate::a11y::bounds(rect));
            node.set_role(if focus.grid {
                Role::GridCell
            } else if body.row_header == Some(pos.col) {
                Role::RowHeader
            } else {
                Role::Cell
            });
            node.set_column_index(pos.col);
            node.set_row_index(physical);
        });
        let response = focus.grid.then_some(cell_response);
        let strip = place(rect, grid::cell_padding(self.density), size);
        let font = if body.selectable && column.row_label {
            foundations::emphasis(ui, foundations::TEXT_CONTROL)
        } else {
            FontId::proportional(foundations::TEXT_CONTROL)
        };
        let mut content_ui = grid::content_ui(ui, cell_id, strip, column.numeric, font);
        // A selectable row's label is a button, as Armature's is: the grid
        // focuses the button, which is named by the words inside it.
        let row_button = body.selectable && column.row_label && focus.grid;
        let control = if row_button {
            Some(row_label_button(&mut content_ui, focus.sense(pos), |ui| {
                (body.cell)(ui, row, pos.col, detail);
            }))
        } else {
            (body.cell)(&mut content_ui, row, pos.col, detail)
        };
        let mut size = content_ui.min_rect().size();
        if body.selectable && column.row_label {
            // The row label is the row's target, as Armature's row button is.
            size.y = size.y.max(foundations::target_size(ui));
        }
        let mut drawn = Drawn::sized(size);
        if let Some(control) = control {
            focus.track(&control, pos);
            if focus.moved == Some(pos) {
                control.scroll_to_me(None);
            }
            if row_button {
                ring_inside(ui, &control, rect, p);
                drawn.clicked = row_chosen(&control, pos, focus);
            }
            drawn.control = Some(control.id);
        }
        if let Some(response) = response {
            if !has_control {
                focus.track(&response, pos);
                ring_inside(ui, &response, rect, p);
            }
            if response.clicked() {
                if !has_control {
                    response.request_focus();
                }
                focus.clicked = Some(pos);
                if body.selectable {
                    drawn.clicked = Some(Clicked::Row(pos.row - 1));
                }
            }
            if focus.moved == Some(pos) && !has_control {
                response.scroll_to_me(None);
            }
        }
        drawn
    }
}

/// A selectable row's label: what `draw` draws, inside a button named by
/// those words, which senses `sense`.
fn row_label_button(ui: &mut Ui, sense: Sense, draw: impl FnOnce(&mut Ui)) -> Response {
    let button = egui::UiBuilder::new()
        .id_salt("row-button")
        .accessibility_role(Role::Button)
        .sense(sense);
    ui.scope_with_bounds(button, draw).response
}

/// The row a click on the row-label `button` at `pos` selects, if it was
/// clicked; the button keeps the focus.
fn row_chosen<'a>(button: &Response, pos: Pos, focus: &mut GridFocus) -> Option<Clicked<'a>> {
    if !button.clicked() {
        return None;
    }
    button.request_focus();
    focus.clicked = Some(pos);
    Some(Clicked::Row(pos.row - 1))
}

/// Text in a table cell, at the cell's size with Armature's 1.5 line
/// height. Returns `None`, as a cell closure does for content that is not a
/// control.
pub fn cell_text(ui: &mut Ui, text: &str) -> Option<Response> {
    let p = foundations::palette(ui);
    let font = ui
        .style()
        .override_font_id
        .clone()
        .unwrap_or_else(|| FontId::proportional(foundations::TEXT_CONTROL));
    line(ui, text, font, p.ink);
    None
}

/// A muted second line in a table cell, at Armature's micro size: the
/// `<small>` in Armature's cells. In the row-label column of a selectable
/// table it is emphasised, like the label. Returns `None`, like
/// [`cell_text`].
pub fn cell_detail(ui: &mut Ui, text: &str) -> Option<Response> {
    let p = foundations::palette(ui);
    // In a row-label cell the second line shares the label's weight, as
    // Armature's row-label button gives it.
    let emphasis = foundations::emphasis(ui, foundations::TEXT_MICRO);
    let emphasised = ui
        .style()
        .override_font_id
        .as_ref()
        .is_some_and(|font| font.family == emphasis.family);
    let font = if emphasised {
        emphasis
    } else {
        FontId::proportional(foundations::TEXT_MICRO)
    };
    line(ui, text, font, p.muted);
    None
}

/// One line of text exactly 1.5 times its size tall, as a browser lays it
/// out; egui would round the line to whole points.
fn line(ui: &mut Ui, text: &str, font: FontId, colour: Color32) {
    let height = font.size * foundations::LINE_HEIGHT;
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, colour);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(galley.size().x, height), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(Role::Label, true, text));
    let at = rect.left_center() - egui::vec2(0.0, galley.size().y / 2.0);
    ui.painter().galley(at, galley, colour);
}
