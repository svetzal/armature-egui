//! Armature's treegrid: a grid whose rows form a tree, as the APG Treegrid,
//! with rows and cells that both take the focus.

use super::grid::{
    self, Clicked, Geometry, GridFocus, GridIds, Pos, paint_row, place, ring_inside, sticky_lift,
};
use super::tree::{self, Row, TreeNode, TreeState, node_id};
use super::{Column, Density, SortDirection, SortLabel};
use crate::a11y::BoundedScope as _;
use crate::atoms::paint_ring;
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use egui::{
    Align, AsIdSalt, FontId, Id, IdSalt, Key, Layout, Modifiers, Rect, Response, RichText, Role,
    Sense, Stroke, Ui, Vec2,
};
use std::hash::Hash;

/// What a [`TreeGrid`] reports after a frame.
#[derive(Debug)]
pub struct TreeGridOutput<K> {
    /// The parents expanded this frame whose children are
    /// [`super::Children::NotLoaded`]: load their children. Each row stays
    /// busy until they arrive.
    pub load: Vec<K>,
    /// The sort key of the heading the person asked to sort by. Sort the
    /// rows within each parent, so children stay under their parent row.
    pub sort: Option<String>,
    /// Whether the selected row changed this frame.
    pub selection_changed: bool,
}

/// A grid whose rows form a tree: Armature's `tree_grid` organism, the APG
/// Treegrid.
///
/// The first column names each row: it shows the node's words, indented a
/// level at a time, after a chevron that expands or collapses a parent. The
/// application draws the other columns' cells, as for a
/// [`super::DataTable`].
///
/// Rows and cells both take the focus. The treegrid is one Tab stop: Tab
/// lands on the row or cell focused last, else the selected row, else the
/// first row. On a row, Down and Up move between visible rows, Right
/// expands a collapsed parent or moves to the row's first cell, Left
/// collapses an expanded parent or moves to the parent row, and Home and End
/// go to the first and last row. In a cell the grid's keys move one cell,
/// Home and End stay in the row, Ctrl+Home goes to the first heading and
/// Ctrl+End to the last cell; Left in the first cell returns to the row.
/// Enter or Space on a row or in a cell selects the row; selection never
/// follows the focus. A click on a parent's chevron column expands or
/// collapses it; a click elsewhere focuses the cell and selects the row.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{Column, TreeGrid, TreeNode, TreeState, cell_text};
///
/// let roots = vec![TreeNode::parent(1, "Conifers", vec![TreeNode::end(2, "Pine")])];
/// let columns = [Column::new("Name"), Column::new("Count").numeric()];
/// let mut state = TreeState::default();
/// let output = TreeGrid::new("trees", "Trees", &columns).show(ui, &roots, &mut state, |ui, key, _| {
///     cell_text(ui, if *key == 1 { "40" } else { "12" })
/// });
/// if let Some(key) = output.sort {
///     // Sort the rows within each parent by `key`.
/// }
/// # });
/// ```
#[must_use = "draw the treegrid with `show`"]
pub struct TreeGrid<'a> {
    id_salt: IdSalt,
    label: &'a str,
    columns: &'a [Column<'a>],
    density: Density,
    striped: bool,
    sort: Option<(&'a str, SortDirection)>,
    sort_label: SortLabel<'a>,
    loading: &'a str,
    empty: &'a str,
    no_records: &'a str,
}

/// The rows a [`TreeGrid`] shows this frame, and the ids of their widgets.
struct Shown<'n, 'c, K> {
    rows: Vec<Row<'n, K>>,
    ids: GridIds<'c>,
}

impl<'a> TreeGrid<'a> {
    /// A treegrid named `label`, with these columns. The first column names
    /// each row.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str, columns: &'a [Column<'a>]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            columns,
            density: Density::Default,
            striped: true,
            sort: None,
            sort_label: Box::new(|label| format!("Sort by {label}")),
            loading: "Loading",
            empty: "Empty",
            no_records: "No records to display.",
        }
    }

    /// The room the cells take. Default [`Density::Default`].
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Whether every second row takes the `stripe` surface. Default `true`.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// The rows are sorted by the column with this sort key, in this order.
    pub fn sort(mut self, key: &'a str, direction: SortDirection) -> Self {
        self.sort = Some((key, direction));
        self
    }

    /// A sort button's name, as a function of the column label. Default
    /// "Sort by Name".
    pub fn sort_label(mut self, label: impl Fn(&str) -> String + 'a) -> Self {
        self.sort_label = Box::new(label);
        self
    }

    /// The words that describe a busy row. Default "Loading".
    pub fn loading_label(mut self, words: &'a str) -> Self {
        self.loading = words;
        self
    }

    /// The words under an expanded row with no children. Default "Empty".
    pub fn empty_label(mut self, words: &'a str) -> Self {
        self.empty = words;
        self
    }

    /// The words in place of a treegrid with no rows. Default "No records to
    /// display.".
    pub fn no_records_label(mut self, words: &'a str) -> Self {
        self.no_records = words;
        self
    }

    /// Draw the treegrid of `roots`, expanded and selected as `state` says.
    /// `cell` draws the content of the cell in a row and a column after the
    /// first; when the cell's only content is one control, return that
    /// control's response so the grid can focus it, otherwise `None`.
    pub fn show<K: Clone + Eq + Hash>(
        self,
        ui: &mut Ui,
        roots: &[TreeNode<K>],
        state: &mut TreeState<K>,
        mut cell: impl FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> TreeGridOutput<K> {
        let p = foundations::palette(ui);
        let mut output = TreeGridOutput {
            load: Vec::new(),
            sort: None,
            selection_changed: false,
        };
        ui.push_id(self.id_salt, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let inset = foundations::FOCUS_WIDTH + foundations::FOCUS_OFFSET;
            let width = ui.available_width();
            egui::Frame::new().inner_margin(foundations::margin(inset)).show(ui, |ui| {
                ui.set_width(width - inset * 2.0);
                if roots.is_empty() {
                    ui.add_space(foundations::SPACE_3);
                    ui.add(egui::Label::new(
                        RichText::new(self.no_records).size(foundations::TEXT_BASE).color(p.ink),
                    ));
                    ui.add_space(foundations::SPACE_3);
                    return;
                }
                egui::ScrollArea::both()
                    .id_salt("cells")
                    .max_height(foundations::CONTROL_HEIGHT * 12.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| self.grid(ui, roots, state, &mut cell, &mut output));
            });
        });
        output
    }

    fn shown<'n, K: Eq + Hash>(
        &self,
        ui: &Ui,
        base: Id,
        roots: &'n [TreeNode<K>],
        state: &TreeState<K>,
    ) -> Shown<'n, 'a, K> {
        let rows = tree::rows(roots, &state.expanded);
        let ids = GridIds {
            base,
            rows: rows.iter().map(|row| node_id(base, row.key())).collect(),
            controls: ui.data(|data| data.get_temp(base.with("controls"))).unwrap_or_default(),
            columns: self.columns,
            row_focus: true,
        };
        Shown { rows, ids }
    }

    fn grid<K: Clone + Eq + Hash>(
        &self,
        ui: &mut Ui,
        roots: &[TreeNode<K>],
        state: &mut TreeState<K>,
        cell: &mut dyn FnMut(&mut Ui, &K, usize) -> Option<Response>,
        output: &mut TreeGridOutput<K>,
    ) {
        let base = ui.make_persistent_id("grid");
        let shown = self.shown(ui, base, roots, state);
        let last = Pos {
            row: shown.rows.len(),
            col: self.columns.len(),
        };
        let entry = shown.rows.iter().position(|row| state.selected.contains(row.key())).map_or(
            Pos { row: 1, col: 0 },
            |index| Pos {
                row: index + 1,
                col: 0,
            },
        );
        // A click surrenders the focus; a chevron click gives it back.
        let held = ui.memory(egui::Memory::focused);
        let mut toggles = Vec::new();
        let mut focus = GridFocus::read(ui, &shown.ids, last, entry, &mut |at, key, modifiers| {
            let moved = step(at, key, modifiers, &shown.rows, last)?;
            toggles.extend(moved.toggle);
            Some(moved.to)
        });
        let before = state.selected.clone();
        for toggle in toggles {
            apply(toggle, &shown.rows, state, &mut output.load);
        }
        let shown = self.shown(ui, base, roots, state);
        focus.within = focus.current().is_some()
            || ui.memory(|memory| shown.ids.controls.iter().any(|(.., id)| memory.has_focus(*id)));
        let table = egui::UiBuilder::new()
            .accessibility_role(Role::TreeGrid)
            .accessibility_label(self.label);
        let clicked = ui
            .scope_with_bounds(table, |ui| {
                let node = ui.unique_id();
                ui.ctx().accesskit_node_builder(node, |node| {
                    node.set_row_count(shown.rows.len() + 1);
                    node.set_column_count(self.columns.len());
                    node.set_size_of_set(roots.len());
                });
                self.cells(ui, &shown, state, &mut focus, cell)
            })
            .inner;
        let clicked_toggle = match clicked {
            Some(GridClick::Sort(key)) => {
                output.sort = Some(key.to_owned());
                None
            }
            Some(GridClick::Select(row)) => {
                state.selected.clear();
                state.selected.insert(shown.rows[row - 1].key().clone());
                None
            }
            Some(GridClick::Chevron(row)) => Some(row),
            None => None,
        };
        if let Some(row) = clicked_toggle {
            let toggle = if shown.rows[row - 1].expanded {
                Toggle::Collapse(row)
            } else {
                Toggle::Expand(row)
            };
            if let (Toggle::Collapse(_), Some(at)) = (toggle, focus.focused) {
                let parent = shown.rows[row - 1].key();
                let inside = at.row > 0
                    && tree::is_inside(&shown.rows, shown.rows[at.row - 1].key(), parent);
                if inside {
                    let to = Pos { row, col: 0 };
                    ui.memory_mut(|memory| memory.request_focus(shown.ids.target(to)));
                    focus.clicked = Some(to);
                }
            }
            if focus.clicked.is_none()
                && let Some(id) = held.filter(|_| focus.within)
            {
                ui.memory_mut(|memory| memory.request_focus(id));
            }
            apply(toggle, &shown.rows, state, &mut output.load);
            ui.ctx().request_repaint();
        }
        output.selection_changed = state.selected != before;
        focus.write(ui, &shown.ids);
    }

    fn cells<K: Clone + Eq + Hash>(
        &self,
        ui: &mut Ui,
        shown: &Shown<'_, '_, K>,
        state: &TreeState<K>,
        focus: &mut GridFocus,
        cell: &mut dyn FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> Option<GridClick<'a>> {
        let p = foundations::palette(ui);
        let columns = self.columns.len();
        let ids = &shown.ids;
        let sizes_id = ids.base.with("sizes");
        let stored: Vec<Vec2> = ui.data(|data| data.get_temp(sizes_id)).unwrap_or_default();
        let count = (shown.rows.len() + 1) * columns;
        let sizes = if stored.len() == count {
            stored
        } else {
            vec![Vec2::ZERO; count]
        };
        let geometry = Geometry::measure(
            &sizes,
            shown.rows.len(),
            columns,
            ui.available_width(),
            self.density,
        );
        let (rect, _) = ui.allocate_exact_size(geometry.size(), Sense::hover());
        let mut measured = vec![Vec2::ZERO; count];
        let mut controls = Vec::new();
        let heading_rect = geometry.row_rect(rect, 0);
        let lift = sticky_lift(ui, rect, heading_rect.height(), focus.within);
        let mut body_clip = ui.clip_rect();
        body_clip.min.y = body_clip.min.y.max(heading_rect.bottom() + lift);
        let place_cell = |row: usize, col: usize| {
            let cell_rect = geometry.cell_rect(rect, Pos { row, col });
            if row == 0 {
                cell_rect.translate(egui::vec2(0.0, lift))
            } else {
                cell_rect
            }
        };

        let header = heading_rect.translate(egui::vec2(0.0, lift));
        let mut clicked =
            self.header_row(ui, ids, header, (&sizes, &mut measured), focus, &place_cell, p);

        for (index, row) in shown.rows.iter().enumerate() {
            let number = index + 1;
            let row_rect = geometry.row_rect(rect, number);
            let painter = ui.painter().with_clip_rect(body_clip);
            let selected = state.selected.contains(row.key());
            let active = ui.rect_contains_pointer(row_rect) || focus.involves(number);
            paint_row(&painter, row_rect, number, (selected, active, self.striped), p);
            let drawn = self.body_row(
                ui,
                shown,
                (row, number),
                (selected, row_rect, body_clip),
                focus,
                (&sizes, &mut measured, &mut controls),
                &place_cell,
                cell,
            );
            if drawn.is_some() {
                clicked = drawn;
            }
        }
        let changed =
            measured.iter().zip(&sizes).any(|(now, before)| (*now - *before).length() > 0.5);
        if changed {
            ui.data_mut(|data| data.insert_temp(sizes_id, measured));
            ui.ctx().request_discard("treegrid cells measured");
        }
        ui.data_mut(|data| data.insert_temp(ids.base.with("controls"), controls));
        clicked
    }

    /// Draw the header row: a heading for each column, sticky at the top.
    #[allow(clippy::too_many_arguments)]
    fn header_row(
        &self,
        ui: &mut Ui,
        ids: &GridIds<'_>,
        header: Rect,
        (sizes, measured): (&[Vec2], &mut [Vec2]),
        focus: &mut GridFocus,
        place_cell: &dyn Fn(usize, usize) -> Rect,
        p: Palette,
    ) -> Option<GridClick<'a>> {
        let columns = self.columns.len();
        let mut clicked = None;
        paint_row(ui.painter(), header, 0, (false, false, false), p);
        let builder = egui::UiBuilder::new()
            .id_salt(("row", 0))
            .max_rect(header)
            .accessibility_role(Role::Row);
        ui.scope_builder(builder, |ui| {
            let node = ui.unique_id();
            ui.ctx().accesskit_node_builder(node, |node| {
                node.set_bounds(crate::a11y::bounds(header));
                node.set_row_index(0);
            });
            for col in 0..columns {
                let column = self.columns[col];
                let sorted = self
                    .sort
                    .filter(|(key, _)| column.sort_key == Some(*key))
                    .map(|(_, direction)| direction);
                let pos = Pos {
                    row: 0,
                    col: col + 1,
                };
                let drawn = grid::heading(
                    ui,
                    ids,
                    (column, sorted),
                    &self.sort_label,
                    pos,
                    place_cell(0, col),
                    sizes[col],
                    focus,
                    p,
                );
                measured[col] = drawn.size;
                if let Some(Clicked::Sort(key)) = drawn.clicked {
                    clicked = Some(GridClick::Sort(key));
                }
            }
        });
        clicked
    }

    /// Draw one body row: the row itself, its first cell and the
    /// application's cells.
    #[allow(clippy::too_many_arguments)]
    fn body_row<K: Clone + Eq + Hash>(
        &self,
        ui: &mut Ui,
        shown: &Shown<'_, '_, K>,
        (row, number): (&Row<'_, K>, usize),
        (selected, row_rect, clip): (bool, Rect, Rect),
        focus: &mut GridFocus,
        (sizes, measured, controls): (&[Vec2], &mut [Vec2], &mut Controls),
        place_cell: &dyn Fn(usize, usize) -> Rect,
        cell: &mut dyn FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> Option<GridClick<'a>> {
        let p = foundations::palette(ui);
        let ids = &shown.ids;
        let columns = self.columns.len();
        let at = Pos {
            row: number,
            col: 0,
        };
        let row_response = ui.interact(row_rect, ids.target(at), focus.sense(at));
        let node = row.node;
        let expanded = row.expanded;
        let busy = node.is_busy(expanded);
        let empty = node.shows_empty(expanded);
        ui.ctx().accesskit_node_builder(row_response.id, |item| {
            item.set_role(Role::Row);
            item.set_label(node.words.as_str());
            item.set_bounds(crate::a11y::bounds(row_rect));
            item.set_row_index(number);
            item.set_level(row.level);
            item.set_position_in_set(row.position);
            item.set_size_of_set(row.set_size);
            item.set_selected(selected);
            if node.is_parent() {
                item.set_expanded(expanded);
            }
            if busy {
                item.set_busy();
                item.set_description(self.loading);
            } else if empty {
                item.set_description(self.empty);
            }
        });
        focus.track(&row_response, at);
        if focus.moved == Some(at) {
            row_response.scroll_to_me(None);
        }
        let mut clicked = row_response.clicked().then_some(GridClick::Select(number));
        let builder = egui::UiBuilder::new()
            .id_salt(("row", ids.row_key(number)))
            .max_rect(row_rect)
            .accessibility_parent(row_response.id);
        ui.scope_builder(builder, |ui| {
            ui.set_clip_rect(clip);
            for col in 0..columns {
                let pos = Pos {
                    row: number,
                    col: col + 1,
                };
                let rect = place_cell(number, col);
                let size = sizes[number * columns + col];
                let (size, click) = if col == 0 {
                    self.row_header(ui, ids, row, (pos, rect, size), focus, p)
                } else {
                    let (size, click, control) =
                        self.body_cell(ui, ids, row.key(), (pos, rect, size), focus, cell);
                    if let Some(control) = control {
                        controls.push((ids.row_key(number), pos.col, control));
                    }
                    (size, click)
                };
                measured[number * columns + col] = size;
                if click.is_some() {
                    clicked = click;
                }
            }
        });
        if row_response.has_focus() {
            ui.painter().with_clip_rect(clip).rect_stroke(
                row_rect,
                0.0,
                Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                egui::StrokeKind::Inside,
            );
        }
        clicked
    }

    /// The first cell of a row, which names it: the node's words after its
    /// level's indent and the chevron column, and "Empty" below them.
    fn row_header<K: Clone + Eq + Hash>(
        &self,
        ui: &mut Ui,
        ids: &GridIds<'_>,
        row: &Row<'_, K>,
        (pos, rect, size): (Pos, Rect, Vec2),
        focus: &mut GridFocus,
        p: Palette,
    ) -> (Vec2, Option<GridClick<'a>>) {
        let node = row.node;
        let response = ui.interact(rect, ids.target(pos), focus.sense(pos));
        ui.ctx().accesskit_node_builder(response.id, |cell| {
            cell.set_role(Role::RowHeader);
            cell.set_label(node.words.as_str());
            cell.set_bounds(crate::a11y::bounds(rect));
            cell.set_row_index(pos.row);
            cell.set_column_index(0);
        });
        focus.track(&response, pos);
        let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
        let small = foundations::TEXT_SMALL * foundations::LINE_HEIGHT;
        let galley = ui.painter().layout_no_wrap(
            node.words.clone(),
            FontId::proportional(foundations::TEXT_CONTROL),
            p.ink,
        );
        let empty = node.shows_empty(row.expanded);
        let words_at = words_start(row.level);
        let measured =
            egui::vec2(words_at + galley.size().x, if empty { line + small } else { line });
        let strip = place(rect, self.padding(), size);
        let painter = ui.painter().clone();
        let glyph = Rect::from_center_size(
            egui::pos2(
                strip.left() + indent(row.level) + foundations::TEXT_SMALL / 2.0,
                strip.top() + line / 2.0,
            ),
            Vec2::splat(foundations::TEXT_SMALL),
        );
        if node.is_busy(row.expanded) {
            paint_ring(ui, &painter, glyph.center(), foundations::TEXT_SMALL, p.muted);
        } else if node.is_parent() {
            let chevron = if row.expanded {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            };
            icons::paint(&painter, glyph, chevron, p.muted);
        }
        let top = strip.top() + (line - galley.size().y) / 2.0;
        painter.galley(egui::pos2(strip.left() + words_at, top), galley, p.ink);
        if empty {
            let words = painter.layout_no_wrap(
                self.empty.to_owned(),
                FontId::proportional(foundations::TEXT_SMALL),
                p.muted,
            );
            let top = strip.top() + line + (small - words.size().y) / 2.0;
            let left = strip.left() + words_start(row.level + 1);
            painter.galley(egui::pos2(left, top), words, p.muted);
        }
        ring_inside(ui, &response, rect, p);
        if focus.moved == Some(pos) {
            response.scroll_to_me(None);
        }
        let on_chevron = response.clicked_by(egui::PointerButton::Primary)
            && node.is_parent()
            && response.interact_pointer_pos().is_some_and(|at| at.x < strip.left() + words_at);
        let click = if on_chevron {
            Some(GridClick::Chevron(pos.row))
        } else if response.clicked() {
            response.request_focus();
            focus.clicked = Some(pos);
            Some(GridClick::Select(pos.row))
        } else {
            None
        };
        (measured, click)
    }

    /// A cell the application draws, with the cell's grid behaviour. Returns
    /// the content's size, the click, and the control that fills the cell.
    fn body_cell<K>(
        &self,
        ui: &mut Ui,
        ids: &GridIds<'_>,
        key: &K,
        (pos, rect, size): (Pos, Rect, Vec2),
        focus: &mut GridFocus,
        cell: &mut dyn FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> (Vec2, Option<GridClick<'a>>, Option<Id>) {
        let p = foundations::palette(ui);
        let col = pos.col - 1;
        let column = self.columns[col];
        let cell_id = ids.cell(pos);
        let has_control = ids.control(pos).is_some();
        let sense = if has_control {
            Sense::CLICK
        } else {
            focus.sense(pos)
        };
        let response = ui.interact(rect, cell_id, sense);
        ui.ctx().accesskit_node_builder(cell_id, |node| {
            node.set_bounds(crate::a11y::bounds(rect));
            node.set_role(Role::GridCell);
            node.set_column_index(col);
            node.set_row_index(pos.row);
        });
        let layout = if column.numeric {
            Layout::top_down(Align::Max)
        } else {
            Layout::top_down(Align::Min)
        };
        // Keyed by the row, so the application's widgets keep their ids,
        // and their focus, when rows above them open or close.
        let builder = egui::UiBuilder::new()
            .scope_id(cell_id.with("content"))
            .max_rect(place(rect, self.padding(), size))
            .layout(layout)
            .accessibility_parent(cell_id);
        let mut content = ui.new_child(builder);
        content.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        content.style_mut().interaction.selectable_labels = false;
        content.spacing_mut().item_spacing.y = 0.0;
        let font = FontId::proportional(foundations::TEXT_CONTROL);
        content.style_mut().override_font_id = Some(if column.numeric {
            foundations::tabular(ui, font)
        } else {
            font
        });
        let control = cell(&mut content, key, col);
        let size = content.min_rect().size();
        if let Some(control) = &control {
            focus.track(control, pos);
            if focus.moved == Some(pos) {
                control.scroll_to_me(None);
            }
        } else {
            focus.track(&response, pos);
            ring_inside(ui, &response, rect, p);
            if focus.moved == Some(pos) {
                response.scroll_to_me(None);
            }
        }
        let click = response.clicked().then(|| {
            if !has_control {
                response.request_focus();
            }
            focus.clicked = Some(pos);
            GridClick::Select(pos.row)
        });
        (size, click, control.map(|control| control.id))
    }

    /// The padding inside a body cell, by density.
    fn padding(&self) -> Vec2 {
        egui::vec2(
            foundations::SPACE_4,
            match self.density {
                Density::Default => foundations::SPACE_3,
                Density::Compact => foundations::SPACE_CONTROL,
            },
        )
    }
}

/// How the first cell's contents indent at `level`: one
/// [`foundations::SPACE_4`] a level.
#[allow(clippy::cast_precision_loss)]
fn indent(level: usize) -> f32 {
    // A tree is never deep enough for a level to lose precision as a float.
    level as f32 * foundations::SPACE_4
}

/// Where the words start in the first cell's contents at `level`, after the
/// chevron column.
fn words_start(level: usize) -> f32 {
    indent(level) + foundations::TEXT_SMALL + foundations::SPACE_2
}

/// The control that fills a cell, by row id and grid column, as
/// [`GridIds::controls`] holds them.
type Controls = Vec<(Option<Id>, usize, Id)>;

/// What a click on the treegrid asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GridClick<'a> {
    Sort(&'a str),
    /// Select the body row with this number.
    Select(usize),
    /// Expand or collapse the body row with this number.
    Chevron(usize),
}

/// A change to which rows are expanded, by body row number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Toggle {
    Expand(usize),
    Collapse(usize),
}

/// Where a key moves the focus, and the row it expands or collapses.
#[derive(Debug, PartialEq, Eq)]
struct Step {
    to: Pos,
    toggle: Option<Toggle>,
}

impl From<Pos> for Step {
    fn from(to: Pos) -> Self {
        Self { to, toggle: None }
    }
}

/// Apply `toggle` to `state`, asking for the children of a parent expanded
/// before they are loaded.
fn apply<K: Clone + Eq + Hash>(
    toggle: Toggle,
    rows: &[Row<'_, K>],
    state: &mut TreeState<K>,
    load: &mut Vec<K>,
) {
    match toggle {
        Toggle::Expand(number) => tree::expand(state, rows[number - 1].node, load),
        Toggle::Collapse(number) => {
            state.expanded.remove(rows[number - 1].key());
        }
    }
}

/// Where one key press moves the focus from `at` in a treegrid of `rows`,
/// whose last cell is `last`; or `None` for a key it does not move with.
/// Column 0 is the row itself; the cells are columns 1 to `last.col`.
fn step<K>(
    at: Pos,
    key: Key,
    modifiers: Modifiers,
    rows: &[Row<'_, K>],
    last: Pos,
) -> Option<Step> {
    let control = (modifiers.ctrl || modifiers.command) && !modifiers.shift && !modifiers.alt;
    if !control && !modifiers.is_none() {
        return None;
    }
    if at.col == 0 && at.row > 0 {
        let to_row = |row: usize| Step::from(Pos { row, col: 0 });
        let row = &rows[at.row - 1];
        return match key {
            Key::Home => Some(to_row(1)),
            Key::End => Some(to_row(last.row)),
            _ if control => None,
            Key::ArrowDown => Some(to_row((at.row + 1).min(last.row))),
            Key::ArrowUp => Some(to_row(at.row.saturating_sub(1).max(1))),
            Key::ArrowRight if row.node.is_parent() && !row.expanded => Some(Step {
                to: at,
                toggle: Some(Toggle::Expand(at.row)),
            }),
            Key::ArrowRight if row.node.is_busy(row.expanded) => Some(Step::from(at)),
            Key::ArrowRight => Some(Step::from(Pos {
                row: at.row,
                col: 1,
            })),
            Key::ArrowLeft if row.expanded => Some(Step {
                to: at,
                toggle: Some(Toggle::Collapse(at.row)),
            }),
            Key::ArrowLeft => Some(row.parent.map_or(Step::from(at), |parent| to_row(parent + 1))),
            _ => None,
        };
    }
    let to = grid::navigate(at, key, modifiers, last)?;
    let to = match key {
        Key::Home if control => Pos { row: 0, col: 1 },
        Key::Home => Pos {
            row: to.row,
            col: 1,
        },
        // The header row has no row of its own to return to.
        _ if to.col == 0 && to.row == 0 => Pos { row: 0, col: 1 },
        _ => to,
    };
    Some(Step::from(to))
}

#[cfg(test)]
mod tests {
    use super::{Pos, Step, Toggle, step};
    use crate::organisms::tree::{self, TreeNode};
    use egui::{Key, Modifiers};
    use std::collections::HashSet;

    /// Fruit (Apple), Grain (not loaded), Nut; two cells a row.
    fn roots() -> Vec<TreeNode<u32>> {
        vec![
            TreeNode::parent(1, "Fruit", vec![TreeNode::end(2, "Apple")]),
            TreeNode::not_loaded(3, "Grain"),
            TreeNode::end(4, "Nut"),
        ]
    }

    fn at(row: usize, col: usize) -> Pos {
        Pos { row, col }
    }

    /// The step from `from` with `key`, in the tree with `expanded` open.
    fn moved(expanded: &[u32], from: Pos, key: Key, modifiers: Modifiers) -> Option<Step> {
        let roots = roots();
        let expanded: HashSet<u32> = expanded.iter().copied().collect();
        let rows = tree::rows(&roots, &expanded);
        let last = at(rows.len(), 2);
        step(from, key, modifiers, &rows, last)
    }

    fn to(expanded: &[u32], from: Pos, key: Key) -> Option<Pos> {
        moved(expanded, from, key, Modifiers::NONE).map(|step| step.to)
    }

    #[test]
    fn on_a_row_down_and_up_move_between_rows_without_wrapping() {
        assert_eq!(to(&[1], at(1, 0), Key::ArrowDown), Some(at(2, 0)));
        assert_eq!(to(&[1], at(4, 0), Key::ArrowDown), Some(at(4, 0)));
        assert_eq!(to(&[1], at(1, 0), Key::ArrowUp), Some(at(1, 0)), "not into the header");
        assert_eq!(to(&[1], at(3, 0), Key::Home), Some(at(1, 0)));
        assert_eq!(to(&[1], at(1, 0), Key::End), Some(at(4, 0)));
        let ctrl = |key| moved(&[1], at(2, 0), key, Modifiers::CTRL).map(|step| step.to);
        assert_eq!(ctrl(Key::Home), Some(at(1, 0)));
        assert_eq!(ctrl(Key::End), Some(at(4, 0)));
    }

    #[test]
    fn on_a_row_right_expands_then_enters_the_first_cell() {
        let expand = moved(&[], at(1, 0), Key::ArrowRight, Modifiers::NONE);
        assert_eq!(
            expand,
            Some(Step {
                to: at(1, 0),
                toggle: Some(Toggle::Expand(1))
            })
        );
        assert_eq!(to(&[1], at(1, 0), Key::ArrowRight), Some(at(1, 1)));
        assert_eq!(to(&[1], at(2, 0), Key::ArrowRight), Some(at(2, 1)), "an end row");
        assert_eq!(to(&[3], at(2, 0), Key::ArrowRight), Some(at(2, 0)), "busy: it waits");
    }

    #[test]
    fn on_a_row_left_collapses_then_moves_to_the_parent() {
        let collapse = moved(&[1], at(1, 0), Key::ArrowLeft, Modifiers::NONE);
        assert_eq!(collapse.and_then(|step| step.toggle), Some(Toggle::Collapse(1)));
        assert_eq!(to(&[1], at(2, 0), Key::ArrowLeft), Some(at(1, 0)));
        assert_eq!(to(&[1], at(4, 0), Key::ArrowLeft), Some(at(4, 0)), "a top-level end row");
    }

    #[test]
    fn in_a_cell_the_grid_keys_move_and_left_from_the_first_returns_to_the_row() {
        assert_eq!(to(&[1], at(2, 1), Key::ArrowLeft), Some(at(2, 0)));
        assert_eq!(to(&[1], at(2, 1), Key::ArrowRight), Some(at(2, 2)));
        assert_eq!(to(&[1], at(2, 2), Key::ArrowRight), Some(at(2, 2)));
        assert_eq!(to(&[1], at(2, 2), Key::ArrowDown), Some(at(3, 2)));
        assert_eq!(to(&[1], at(1, 2), Key::ArrowUp), Some(at(0, 2)), "into the header");
        assert_eq!(to(&[1], at(0, 1), Key::ArrowLeft), Some(at(0, 1)), "the header has no row");
        assert_eq!(to(&[1], at(2, 2), Key::Home), Some(at(2, 1)));
        assert_eq!(to(&[1], at(2, 1), Key::End), Some(at(2, 2)));
        let ctrl = |key| moved(&[1], at(2, 2), key, Modifiers::CTRL).map(|step| step.to);
        assert_eq!(ctrl(Key::Home), Some(at(0, 1)));
        assert_eq!(ctrl(Key::End), Some(at(4, 2)));
    }

    #[test]
    fn other_keys_and_modifiers_do_not_move() {
        assert_eq!(to(&[], at(1, 0), Key::Enter), None);
        assert_eq!(moved(&[], at(1, 0), Key::ArrowDown, Modifiers::SHIFT), None);
        assert_eq!(to(&[], at(1, 1), Key::PageDown), None);
    }
}
