//! Complete workflows and the application frame, composed from organisms,
//! molecules and atoms.

use crate::a11y::BoundedScope as _;
use crate::atoms::{self, ButtonVariant};
use crate::foundations;
use crate::keys;
use crate::layouts;
use crate::molecules::{
    ListRow, PageHeading, Pagination, PaginationIntent, announce, empty_state, expose_heading,
    group_digits, page_heading_title, pagination,
};
use crate::organisms::{
    self, Column, DataTable, DataTableIntent, Density, RailLayout, SideNav, SideNavResponse,
    SortDirection, SortLabel,
};
use egui::{
    Align, AsIdSalt, FontId, IdSalt, Layout, Rect, RichText, Role, Sense, Stroke, Ui, Vec2,
    WidgetInfo,
};

/// One record a [`ListInspector`] lists. The application builds these from
/// its own data, already filtered by the query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListItem<'a, K> {
    /// The application's identifier for the record. It names the selection
    /// and keeps the row's focus with the record when the list changes.
    pub key: K,
    /// The record's name: the row's label and accessible name.
    pub label: &'a str,
    /// A muted second line that describes the row.
    pub secondary: Option<&'a str>,
}

/// What the person asked a [`ListInspector`] to do. The application applies
/// it to the state it owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListInspectorIntent<K> {
    /// The search text is now this. Filter the records again.
    QueryChanged(String),
    /// Select the record with this key.
    Selected(K),
    /// Clear the search text. The search field has the focus again.
    ClearSearch,
}

/// A searchable list of records beside the details of the selected one.
///
/// It is Armature's `list_inspector`, drawn on a paper panel. A toolbar holds
/// the search and a count of the results. The search is named "Search
/// records" for assistive technology, with no visible label, and shows a
/// search icon and, while the query is not empty, a clear button. Below the
/// toolbar is a list box named by the list label, with one [`ListRow`]
/// option per record, an [`empty_state`] when a search finds nothing, or
/// plain words when there are no records at all.
///
/// The list box is one Tab stop: Tab lands on the selected row, or the first
/// when none is selected, and Shift+Tab leaves it. Up and Down move to the
/// previous and next row, Home and End to the first and last, without
/// wrapping. The selection follows the focus; Enter and Space also select.
/// The focused row scrolls into view and keeps the focus across redraws. The
/// details region, named by its heading, sits beside the list when the
/// template is at least 704 points wide and below it when it is not.
///
/// The no-results empty state names the query and offers a "Clear search"
/// action. Both clear actions clear the query, return the focus to the search
/// and leave the selection alone. The result count and the selection status
/// ("No record selected." by default) are polite live regions for assistive
/// technology; the selection status is not drawn.
///
/// The application owns the records, the query, the filtering and the
/// selection. Each frame it passes them in, and [`ListInspector::show`]
/// returns what the person asked for. Selection is keyed by record, so it
/// survives searches that hide and show the selected record.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::templates::{ListInspector, ListInspectorIntent, ListItem};
///
/// let records = [(1, "Alder"), (2, "Birch")];
/// let mut query = String::new();
/// let mut selected = None;
///
/// let needle = query.to_lowercase();
/// let items: Vec<_> = records
///     .iter()
///     .filter(|(_, name)| name.to_lowercase().contains(&needle))
///     .map(|&(key, label)| ListItem { key, label, secondary: None })
///     .collect();
/// let intent = ListInspector::new("trees", "Trees").inspector_title("Tree details").show(
///     ui,
///     &query,
///     &items,
///     selected.as_ref(),
///     |ui| {
///         ui.label("Select a tree to see its details.");
///     },
/// );
/// match intent {
///     Some(ListInspectorIntent::QueryChanged(text)) => query = text,
///     Some(ListInspectorIntent::Selected(key)) => selected = Some(key),
///     Some(ListInspectorIntent::ClearSearch) => query.clear(),
///     None => {}
/// }
/// # });
/// ```
#[must_use = "draw the template with `show`"]
pub struct ListInspector<'a> {
    workflow: Workflow<'a>,
    list_label: &'a str,
    empty_label: &'a str,
}

/// The words and parts the inspector templates share: the panel, the
/// toolbar's search and count, the no-results empty state and the details
/// region. Armature's `inspector_workflow`.
struct Workflow<'a> {
    id_salt: IdSalt,
    inspector_title: &'a str,
    skip_label: Option<&'a str>,
    selection_label: &'a str,
    search_label: &'a str,
    clear_label: &'a str,
    no_results_title: &'a str,
    no_results_label: Box<dyn Fn(&str) -> String + 'a>,
    count_label: Box<dyn Fn(usize) -> String + 'a>,
    /// The toolbar's actions, drawn once.
    actions: std::cell::Cell<Option<ToolbarActions<'a>>>,
}

/// What draws an inspector template's toolbar actions.
type ToolbarActions<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// What the person asked the shared search to do.
enum SearchIntent {
    QueryChanged(String),
    Clear,
}

/// Below this width the details stack beneath the list: Armature's `44rem`
/// container query on the inspector workflow.
const STACK_BELOW: f32 = 704.0;

impl<'a> ListInspector<'a> {
    /// A list inspector whose list of records is named `list_label` for
    /// assistive technology, such as "Trees". The other words are Armature's
    /// defaults.
    pub fn new(id_salt: impl AsIdSalt, list_label: &'a str) -> Self {
        Self {
            workflow: Workflow::new(id_salt),
            list_label,
            empty_label: "No records to display.",
        }
    }

    /// The heading that names the details region. Default "Record details".
    pub fn inspector_title(mut self, title: &'a str) -> Self {
        self.workflow.inspector_title = title;
        self
    }

    /// The words of the skip link to the details region. Default "Skip to "
    /// and the inspector title, "Skip to Record details".
    pub fn skip_label(mut self, label: &'a str) -> Self {
        self.workflow.skip_label = Some(label);
        self
    }

    /// Controls at the toolbar's trailing end, after the search and the
    /// count, such as a button that adds a record. `actions` draws them; they
    /// move to a line of their own under the search when they do not fit.
    pub fn actions(self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.workflow.actions.set(Some(Box::new(actions)));
        self
    }

    /// The selection status assistive technology announces when it changes,
    /// such as "Birch selected.". Default "No record selected.".
    pub fn selection_label(mut self, label: &'a str) -> Self {
        self.workflow.selection_label = label;
        self
    }

    /// The search's accessible name. Default "Search records".
    pub fn search_label(mut self, label: &'a str) -> Self {
        self.workflow.search_label = label;
        self
    }

    /// The name of both actions that clear the search. Default "Clear search".
    pub fn clear_label(mut self, label: &'a str) -> Self {
        self.workflow.clear_label = label;
        self
    }

    /// The plain words shown when there are no records and no query.
    /// Default "No records to display.".
    pub fn empty_label(mut self, label: &'a str) -> Self {
        self.empty_label = label;
        self
    }

    /// The title of the empty state shown when a search finds nothing.
    /// Default "No matching records".
    pub fn no_results_title(mut self, title: &'a str) -> Self {
        self.workflow.no_results_title = title;
        self
    }

    /// The explanation shown when a search finds nothing, as a function of
    /// the query, so a translation controls the word order. Default
    /// "No records match “query”.".
    pub fn no_results_label(mut self, label: impl Fn(&str) -> String + 'a) -> Self {
        self.workflow.no_results_label = Box::new(label);
        self
    }

    /// The result count, as a function of the number of items. Default
    /// "1,234 results", with digits grouped in threes.
    pub fn count_label(mut self, label: impl Fn(usize) -> String + 'a) -> Self {
        self.workflow.count_label = Box::new(label);
        self
    }

    /// Draw the list for `query`, the `items` that match it and the
    /// `selected` key; `details` draws the details region's content.
    pub fn show<K: Clone + PartialEq + AsIdSalt>(
        self,
        ui: &mut Ui,
        query: &str,
        items: &[ListItem<'_, K>],
        selected: Option<&K>,
        details: impl FnOnce(&mut Ui),
    ) -> Option<ListInspectorIntent<K>> {
        self.workflow.panel(ui, |ui| self.list(ui, query, items, selected), details)
    }

    fn list<K: Clone + PartialEq + AsIdSalt>(
        &self,
        ui: &mut Ui,
        query: &str,
        items: &[ListItem<'_, K>],
        selected: Option<&K>,
    ) -> Option<ListInspectorIntent<K>> {
        ui.spacing_mut().item_spacing.y = 0.0;
        let width = ui.available_width();
        let (search, searched) = self.workflow.toolbar(ui, query, items.len());
        let mut intent = searched.map(|searched| match searched {
            SearchIntent::QueryChanged(text) => ListInspectorIntent::QueryChanged(text),
            SearchIntent::Clear => ListInspectorIntent::ClearSearch,
        });
        let inset = foundations::FOCUS_WIDTH + foundations::FOCUS_OFFSET;
        egui::Frame::new().inner_margin(foundations::margin(inset)).show(ui, |ui| {
            ui.set_width(width - inset * 2.0);
            if items.is_empty() && query.is_empty() {
                ui.add_space(foundations::SPACE_3);
                ui.add(egui::Label::new(
                    RichText::new(self.empty_label)
                        .size(foundations::TEXT_BASE)
                        .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT)),
                ));
                ui.add_space(foundations::SPACE_3);
            } else if items.is_empty() {
                if self.workflow.no_results(ui, query, search) {
                    intent = Some(ListInspectorIntent::ClearSearch);
                }
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("rows")
                    .max_height(foundations::CONTROL_HEIGHT * 12.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        let listbox = egui::UiBuilder::new()
                            .accessibility_role(egui::accesskit::Role::ListBox)
                            .accessibility_label(self.list_label);
                        let chosen = ui.scope_with_bounds(listbox, |ui| rows(ui, items, selected));
                        if let Some(key) = chosen.inner {
                            intent = Some(ListInspectorIntent::Selected(key));
                        }
                    });
            }
        });
        intent
    }
}

/// What the person asked a [`TableInspector`] to do. The application applies
/// it to the state it owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableInspectorIntent<K> {
    /// The search text is now this. Filter the records again.
    QueryChanged(String),
    /// Clear the search text. The search field has the focus again.
    ClearSearch,
    /// Sort by the column with this sort key.
    Sort(String),
    /// Select the record with this key.
    Selected(K),
    /// Show this page.
    Page(usize),
    /// Show this many records on each page.
    PageSize(usize),
}

/// A searchable, sortable, paged table of records beside the details of the
/// selected one: Armature's `table_inspector`.
///
/// It is built from the same parts as [`ListInspector`]: the paper panel,
/// the toolbar with its search and count, the no-results empty state and the
/// details region. Between the toolbar and the details it draws a selectable
/// [`DataTable`] and, below it, [`pagination`]. The count is the total
/// across every page. The table is a grid and one Tab stop, with the keys
/// [`DataTable`] describes; the page controls are Tab stops of their own,
/// after the grid.
///
/// The application owns the records, the query, the filtering, the sort, the
/// page and the selection, and passes the page's rows in each frame.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::Pagination;
/// use armature_egui::organisms::{Column, cell_text};
/// use armature_egui::templates::{TableInspector, TableInspectorIntent};
///
/// let columns = [Column::new("Name").row_label().sort_key("name")];
/// let names = ["Alder", "Birch"];
/// let keys = [0_usize, 1];
/// let paging = Pagination::new(1, 1, 1, 2, 2);
/// let intent = TableInspector::new("trees", "Trees", &columns, paging).show(
///     ui,
///     "",
///     &keys,
///     None,
///     |ui, key, _| cell_text(ui, names[*key]),
///     |ui| {
///         ui.label("Select a tree to see its details.");
///     },
/// );
/// if let Some(TableInspectorIntent::Selected(key)) = intent {
///     println!("{} selected", names[key]);
/// }
/// # });
/// ```
#[must_use = "draw the template with `show`"]
pub struct TableInspector<'a> {
    workflow: Workflow<'a>,
    caption: &'a str,
    columns: &'a [Column<'a>],
    pagination: Pagination<'a>,
    density: Density,
    sort: Option<(&'a str, SortDirection)>,
    sort_label: Option<SortLabel<'a>>,
    empty_label: &'a str,
}

impl<'a> TableInspector<'a> {
    /// A table inspector whose table is named `caption`, with these columns
    /// and page state. The other words are Armature's defaults.
    pub fn new(
        id_salt: impl AsIdSalt,
        caption: &'a str,
        columns: &'a [Column<'a>],
        pagination: Pagination<'a>,
    ) -> Self {
        Self {
            workflow: Workflow::new(id_salt),
            caption,
            columns,
            pagination,
            density: Density::Default,
            sort: None,
            sort_label: None,
            empty_label: "No records to display.",
        }
    }

    /// The heading that names the details region. Default "Record details".
    pub fn inspector_title(mut self, title: &'a str) -> Self {
        self.workflow.inspector_title = title;
        self
    }

    /// The words of the skip link to the details region. Default "Skip to "
    /// and the inspector title, "Skip to Record details".
    pub fn skip_label(mut self, label: &'a str) -> Self {
        self.workflow.skip_label = Some(label);
        self
    }

    /// Controls at the toolbar's trailing end, after the search and the
    /// count, such as a button that adds a record. `actions` draws them; they
    /// move to a line of their own under the search when they do not fit.
    pub fn actions(self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.workflow.actions.set(Some(Box::new(actions)));
        self
    }

    /// The selection status assistive technology announces when it changes.
    /// Default "No record selected.".
    pub fn selection_label(mut self, label: &'a str) -> Self {
        self.workflow.selection_label = label;
        self
    }

    /// The search's accessible name. Default "Search records".
    pub fn search_label(mut self, label: &'a str) -> Self {
        self.workflow.search_label = label;
        self
    }

    /// The name of both actions that clear the search. Default "Clear search".
    pub fn clear_label(mut self, label: &'a str) -> Self {
        self.workflow.clear_label = label;
        self
    }

    /// The table's words when there are no records and no query. Default
    /// "No records to display.".
    pub fn empty_label(mut self, label: &'a str) -> Self {
        self.empty_label = label;
        self
    }

    /// The title of the empty state shown when a search finds nothing.
    /// Default "No matching records".
    pub fn no_results_title(mut self, title: &'a str) -> Self {
        self.workflow.no_results_title = title;
        self
    }

    /// The explanation shown when a search finds nothing, as a function of
    /// the query. Default "No records match “query”.".
    pub fn no_results_label(mut self, label: impl Fn(&str) -> String + 'a) -> Self {
        self.workflow.no_results_label = Box::new(label);
        self
    }

    /// The result count, as a function of the total. Default "1,234
    /// results".
    pub fn count_label(mut self, label: impl Fn(usize) -> String + 'a) -> Self {
        self.workflow.count_label = Box::new(label);
        self
    }

    /// The room the table's cells take. Default [`Density::Default`].
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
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
        self.sort_label = Some(Box::new(label));
        self
    }

    /// Draw the inspector for `query` and this page's `rows`, with the
    /// `selected` row. `cell` draws a cell's content, as for
    /// [`DataTable::show`]; `details` draws the details region's content.
    pub fn show<K: Clone + PartialEq + AsIdSalt>(
        self,
        ui: &mut Ui,
        query: &str,
        rows: &[K],
        selected: Option<&K>,
        cell: impl FnMut(&mut Ui, &K, usize) -> Option<egui::Response>,
        details: impl FnOnce(&mut Ui),
    ) -> Option<TableInspectorIntent<K>> {
        let Self {
            workflow,
            caption,
            columns,
            pagination: paging,
            density,
            sort,
            sort_label,
            empty_label,
        } = self;
        workflow.panel(
            ui,
            |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let (search, searched) = workflow.toolbar(ui, query, paging.total());
                let mut intent = searched.map(|searched| match searched {
                    SearchIntent::QueryChanged(text) => TableInspectorIntent::QueryChanged(text),
                    SearchIntent::Clear => TableInspectorIntent::ClearSearch,
                });
                let cleared = std::cell::Cell::new(false);
                let mut table = DataTable::new("table", caption, columns)
                    .density(density)
                    .selectable()
                    .empty_label(empty_label);
                if let Some((key, direction)) = sort {
                    table = table.sort(key, direction);
                }
                if let Some(label) = sort_label {
                    table = table.sort_label(label);
                }
                if !query.is_empty() {
                    table = table.empty(|ui| cleared.set(workflow.no_results(ui, query, search)));
                }
                match table.show(ui, rows, selected, cell) {
                    Some(DataTableIntent::Sort(key)) => {
                        intent = Some(TableInspectorIntent::Sort(key));
                    }
                    Some(DataTableIntent::Selected(key)) => {
                        intent = Some(TableInspectorIntent::Selected(key));
                    }
                    None => {}
                }
                if cleared.get() {
                    intent = Some(TableInspectorIntent::ClearSearch);
                }
                match pagination(ui, &paging) {
                    Some(PaginationIntent::Page(page)) => {
                        intent = Some(TableInspectorIntent::Page(page));
                    }
                    Some(PaginationIntent::PageSize(size)) => {
                        intent = Some(TableInspectorIntent::PageSize(size));
                    }
                    None => {}
                }
                intent
            },
            details,
        )
    }
}

impl Workflow<'_> {
    fn new(id_salt: impl AsIdSalt) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            inspector_title: "Record details",
            skip_label: None,
            selection_label: "No record selected.",
            search_label: "Search records",
            clear_label: "Clear search",
            no_results_title: "No matching records",
            no_results_label: Box::new(|query| format!("No records match “{query}”.")),
            count_label: Box::new(|total| format!("{} results", group_digits(total))),
            actions: std::cell::Cell::new(None),
        }
    }

    /// The paper panel: `primary` beside the details region when the panel
    /// is at least 704 points wide, above it when it is not, with the
    /// selection status for assistive technology.
    fn panel<R>(
        &self,
        ui: &mut Ui,
        primary: impl FnOnce(&mut Ui) -> R,
        details: impl FnOnce(&mut Ui),
    ) -> R {
        let p = foundations::palette(ui);
        ui.push_id(self.id_salt, |ui| {
            let words = self
                .skip_label
                .map_or_else(|| format!("Skip to {}", self.inspector_title), str::to_owned);
            let area = ui.available_rect_before_wrap();
            let skip = skip_link(ui, ui.make_persistent_id("skip"), &words, area, p);
            let status = ui.make_persistent_id("selection-status");
            ui.ctx().accesskit_node_builder(status, |node| {
                announce(node, self.selection_label);
            });
            egui::Frame::new()
                .fill(p.paper)
                .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
                .corner_radius(foundations::RADIUS_PANEL)
                .show(ui, |ui| {
                    let width = ui.available_width();
                    if width >= STACK_BELOW {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            let main = ui.allocate_ui_with_layout(
                                egui::vec2(
                                    width - foundations::INSPECTOR_WIDTH,
                                    ui.available_height(),
                                ),
                                Layout::top_down(Align::Min),
                                primary,
                            );
                            let height = main.response.rect.height();
                            ui.allocate_ui_with_layout(
                                egui::vec2(foundations::INSPECTOR_WIDTH, height),
                                Layout::top_down(Align::Min),
                                |ui| self.inspector(ui, details, height, true, skip),
                            );
                            main.inner
                        })
                        .inner
                    } else {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let inner = primary(ui);
                        self.inspector(ui, details, 0.0, false, skip);
                        inner
                    }
                })
                .inner
        })
        .inner
    }

    /// The toolbar: the search and the result count, divided from what is
    /// below. Returns the search's id and what the person asked of it.
    fn toolbar(&self, ui: &mut Ui, query: &str, count: usize) -> (egui::Id, Option<SearchIntent>) {
        let p = foundations::palette(ui);
        let mut intent = None;
        let toolbar = egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(
                foundations::margin(foundations::SPACE_4),
                foundations::margin(foundations::SPACE_2),
            ))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let mut actions = self.actions.take();
                let measured = ui.make_persistent_id("toolbar-actions");
                let last: f32 = ui.data(|data| data.get_temp(measured)).unwrap_or_default();
                let mut width = None;
                // The actions keep to the trailing end, beside the count or,
                // when they do not fit there, on a line of their own.
                let mut trailing = |ui: &mut Ui, draw: ToolbarActions<'_>| {
                    ui.add_space((ui.available_width() - last).max(0.0));
                    let drawn = ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = foundations::SPACE_3;
                        draw(ui);
                    });
                    width = Some(drawn.response.rect.width());
                };
                let search = ui
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = foundations::SPACE_3;
                        let search = self.search(ui, query, &mut intent);
                        let count = (self.count_label)(count);
                        let font = FontId::proportional(foundations::TEXT_SMALL);
                        let shown = ui.label(
                            RichText::new(&count)
                                .font(foundations::tabular(ui, font))
                                .color(p.muted),
                        );
                        ui.ctx().accesskit_node_builder(shown.id, |node| announce(node, &count));
                        if last <= ui.available_width()
                            && let Some(draw) = actions.take()
                        {
                            trailing(ui, draw);
                        }
                        search
                    })
                    .inner;
                if let Some(draw) = actions.take() {
                    ui.add_space(foundations::SPACE_3 - ui.spacing().item_spacing.y);
                    ui.horizontal(|ui| trailing(ui, draw));
                }
                if let Some(width) = width.filter(|width| (width - last).abs() > f32::EPSILON) {
                    ui.data_mut(|data| data.insert_temp(measured, width));
                    ui.ctx().request_discard("inspector toolbar measured its actions");
                }
                search
            });
        let edge = toolbar.response.rect;
        ui.painter().line_segment(
            [edge.left_bottom(), edge.right_bottom()],
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
        ui.add_space(foundations::BORDER_WIDTH);
        (toolbar.inner, intent)
    }

    /// The empty state shown when a search for `query` finds nothing. Its
    /// clear action returns the focus to the search; returns whether it was
    /// pressed.
    fn no_results(&self, ui: &mut Ui, query: &str, search: egui::Id) -> bool {
        let explanation = (self.no_results_label)(query);
        let cleared = empty_state(ui, self.no_results_title, &explanation, |actions| {
            actions
                .add(|ui| atoms::button(ui, self.clear_label, ButtonVariant::Secondary))
                .clicked()
        });
        if cleared {
            ui.memory_mut(|memory| memory.request_focus(search));
        }
        cleared
    }

    /// The toolbar's search: an input with a leading search icon and, while
    /// the query is not empty, a trailing clear button. Returns the input's id.
    fn search(&self, ui: &mut Ui, query: &str, intent: &mut Option<SearchIntent>) -> egui::Id {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id("search");
        let size = egui::vec2(
            foundations::SEARCH_WIDTH.min(ui.available_width()),
            foundations::compact_control(ui),
        );
        let mut text = query.to_owned();
        let input = ui
            .allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                let inline = foundations::margin(foundations::compact_control(ui));
                ui.add(
                    egui::TextEdit::singleline(&mut text)
                        .id(id)
                        .font(FontId::proportional(foundations::TEXT_CONTROL))
                        .desired_width(f32::INFINITY)
                        .min_size(size)
                        .align(egui::Align2::LEFT_CENTER)
                        .margin(egui::Margin {
                            left: inline,
                            right: inline,
                            top: foundations::margin(foundations::SPACE_1),
                            bottom: foundations::margin(foundations::SPACE_1),
                        }),
                )
            })
            .inner;
        ui.ctx()
            .accesskit_node_builder(input.id, |node| node.set_label(self.search_label));
        if input.changed() {
            *intent = Some(SearchIntent::QueryChanged(text));
        }
        let rect = input.rect;
        let icon = egui::Vec2::splat(foundations::TEXT_LARGE);
        crate::icons::paint(
            ui.painter(),
            Rect::from_min_size(
                egui::pos2(rect.left() + foundations::SPACE_DETAIL, rect.center().y - icon.y / 2.0),
                icon,
            ),
            crate::icons::Icon::Search,
            p.muted,
        );
        atoms::focus_ring(ui, &input, p);
        if !query.is_empty() {
            let target = egui::Vec2::splat(foundations::target_size(ui));
            let clear_rect = Rect::from_min_size(
                egui::pos2(
                    rect.right() - foundations::BORDER_WIDTH - target.x,
                    rect.center().y - target.y / 2.0,
                ),
                target,
            );
            let clear = ui.interact(clear_rect, id.with("clear"), Sense::click());
            clear.widget_info(|| {
                WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), self.clear_label)
            });
            if clear.hovered() {
                ui.painter().rect_stroke(
                    clear_rect,
                    foundations::RADIUS_BASE,
                    Stroke::new(foundations::BORDER_WIDTH, p.control_border),
                    egui::StrokeKind::Inside,
                );
            }
            crate::icons::paint(
                ui.painter(),
                Rect::from_center_size(clear_rect.center(), icon),
                crate::icons::Icon::X,
                p.muted,
            );
            atoms::focus_ring(ui, &clear, p);
            if clear.clicked() {
                ui.memory_mut(|memory| memory.request_focus(id));
                *intent = Some(SearchIntent::Clear);
            }
        }
        id
    }

    /// The details region on the canvas surface, divided from the list along
    /// its leading edge when it sits beside the list and along its top edge
    /// when it sits below. Beside the list it is at least `min_height` tall.
    ///
    /// It is a complementary landmark named by its heading. It takes the
    /// focus when `focus` asks, as the skip link does, and is then focusable
    /// until the focus moves on, with Tab going on to the details; otherwise
    /// it is no Tab stop.
    fn inspector(
        &self,
        ui: &mut Ui,
        details: impl FnOnce(&mut Ui),
        min_height: f32,
        beside: bool,
        focus: bool,
    ) {
        let p = foundations::palette(ui);
        let inset = foundations::margin(foundations::SPACE_PANEL);
        // The panel's border sits outside this region, so its corners round
        // one border width less than the panel's.
        let round = foundations::margin(foundations::RADIUS_PANEL - foundations::BORDER_WIDTH);
        #[allow(clippy::cast_sign_loss)]
        let round = round as u8;
        let corners = if beside {
            egui::CornerRadius {
                nw: 0,
                ne: round,
                sw: 0,
                se: round,
            }
        } else {
            egui::CornerRadius {
                nw: 0,
                ne: 0,
                sw: round,
                se: round,
            }
        };
        let id = ui.make_persistent_id("inspector");
        let focused = ui.memory(|memory| memory.has_focus(id));
        let landmark = egui::UiBuilder::new()
            .scope_id(id)
            .accessibility_role(egui::Role::Complementary)
            .sense(if focused {
                Sense::FOCUSABLE
            } else {
                Sense::hover()
            });
        let region = ui.scope_with_bounds(landmark, |ui| {
            if focus {
                ui.response().request_focus();
            }
            egui::Frame::new()
                .fill(p.canvas)
                .corner_radius(corners)
                .inner_margin(inset)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let padding = f32::from(inset) * 2.0;
                    ui.set_min_height((min_height - padding).max(0.0));
                    let heading = ui.label(
                        RichText::new(self.inspector_title)
                            .font(foundations::emphasis(ui, foundations::TEXT_BASE)),
                    );
                    expose_heading(ui, &heading, self.inspector_title, 2);
                    ui.ctx().accesskit_node_builder(id, |node| {
                        node.push_labelled_by(heading.id.accesskit_id());
                    });
                    crate::molecules::inspector_details(ui, details);
                })
        });
        let rect = region.response.rect;
        if focused {
            atoms::focus_outline(ui, rect, 0.0, p.focus);
        }
        let edge = if beside {
            [rect.left_top(), rect.left_bottom()]
        } else {
            [rect.left_top(), rect.right_top()]
        };
        ui.painter().line_segment(edge, Stroke::new(foundations::BORDER_WIDTH, p.line));
    }
}

/// One [`ListRow`] per item, as a single Tab stop with arrow-key movement.
///
/// The Tab stop is the focused row, else the selected row, else the first.
/// Up and Down move the focus one row, Home and End to the first and last,
/// without wrapping, and the selection follows the focus. Several presses in
/// one frame apply in order. Returns the key the person selected, by pointer,
/// Enter, Space or a movement key.
fn rows<K: Clone + PartialEq + AsIdSalt>(
    ui: &mut Ui,
    items: &[ListItem<'_, K>],
    selected: Option<&K>,
) -> Option<K> {
    let salt = |item: &ListItem<'_, K>| IdSalt::new(("row", &item.key));
    // A row's id is its persistent id for the salt it is given.
    let ids: Vec<_> = items
        .iter()
        .map(|item| ui.make_persistent_id(IdSalt::new(salt(item))))
        .collect();
    let focused = ui.memory(|memory| ids.iter().position(|id| memory.has_focus(*id)));
    let moved = focused.and_then(|from| moved_to(ui, from, items.len() - 1));
    if let Some(to) = moved {
        keys::hold_focus(ui);
        ui.memory_mut(|memory| memory.request_focus(ids[to]));
    }
    let tab_stop = moved
        .or(focused)
        .or_else(|| items.iter().position(|item| selected == Some(&item.key)))
        .unwrap_or(0);
    let mut chosen = moved.filter(|to| Some(*to) != focused);
    for (index, item) in items.iter().enumerate() {
        let mut row = ListRow::new(salt(item), item.label)
            .selected(selected == Some(&item.key))
            .tab_stop(index == tab_stop);
        if let Some(secondary) = item.secondary {
            row = row.secondary(secondary);
        }
        let response = ui.add(row);
        if response.clicked() {
            response.request_focus();
            chosen = Some(index);
        }
        if moved == Some(index) {
            response.scroll_to_me(None);
        }
    }
    chosen.map(|index| items[index].key.clone())
}

/// The row the movement keys pressed this frame lead to from row `from`,
/// in a list whose last row is `last`, or `None` when none was pressed.
fn moved_to(ui: &Ui, from: usize, last: usize) -> Option<usize> {
    keys::pressed_alone(ui).into_iter().fold(None, |at, key| {
        let here = at.unwrap_or(from);
        match key {
            egui::Key::ArrowUp => Some(here.saturating_sub(1)),
            egui::Key::ArrowDown => Some((here + 1).min(last)),
            egui::Key::Home => Some(0),
            egui::Key::End => Some(last),
            _ => at,
        }
    })
}

/// A part of the page that an [`AppShell`] asks the application to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellPart {
    /// The actions at the trailing end of the top bar.
    TopActions,
    /// The actions beside the page heading.
    HeadingActions,
    /// The page's content, under the heading.
    Content,
}

/// The application's frame: a skip link, the side navigation, the top bar,
/// and a main region with the page heading over the content. Armature's
/// `app_shell` template.
///
/// The skip link is the first Tab stop and shows only while it has the
/// focus. Enter or a click on it moves the focus to the page heading, so a
/// keyboard reaches the page without passing every link in the rail. The
/// main region is a main landmark named by the page heading.
///
/// [`AppShell::show`] fills the available space with the canvas colour. The
/// rail is 210 points wide; when the shell is narrower than 800 points it
/// is 155 points wide and the brand title steps down to three quarters of
/// its size; when the shell is narrower than 520 points the rail becomes a
/// wrapping row across the top, without its subtitle, caption or footnote.
/// The content area is a [`crate::layouts::nav_layout`].
///
/// `part` draws each [`ShellPart`] in turn. The application owns the
/// current page, the navigation and the theme.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::PageHeading;
/// use armature_egui::organisms::SideNav;
/// use armature_egui::templates::{AppShell, ShellPart};
///
/// let mut current = 0;
/// let nav = SideNav::new("rail", &["Overview", "Guidance"]).title("Library").current(current);
/// let chosen = AppShell::new("shell", nav, "Library / Examples", PageHeading::new("Overview"))
///     .show(ui, |ui, part| {
///         if part == ShellPart::Content {
///             ui.label("Synthetic content");
///         }
///     })
///     .chosen;
/// if let Some(chosen) = chosen {
///     current = chosen;
/// }
/// # });
/// ```
#[must_use = "show the shell with `AppShell::show`"]
pub struct AppShell<'a> {
    id_salt: IdSalt,
    nav: SideNav<'a>,
    context: &'a str,
    heading: PageHeading<'a>,
    skip_label: &'a str,
    focus_heading: bool,
}

/// Below this shell width the rail narrows.
const RAIL_NARROW_BELOW: f32 = 800.0;
/// Below this shell width the rail becomes a row across the top.
const RAIL_ROW_BELOW: f32 = 520.0;
/// `--armature-rail-width`: the rail's width.
const RAIL_WIDTH: f32 = 210.0;
/// `--armature-rail-width-narrow`: the rail's width in a narrow shell.
const RAIL_WIDTH_NARROW: f32 = 155.0;

impl<'a> AppShell<'a> {
    /// A shell with the side navigation `nav`, the top bar's `context`, and
    /// the page's `heading`.
    pub fn new(
        id_salt: impl AsIdSalt,
        nav: SideNav<'a>,
        context: &'a str,
        heading: PageHeading<'a>,
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            nav,
            context,
            heading,
            skip_label: "Skip to main content",
            focus_heading: false,
        }
    }

    /// The skip link's words, instead of "Skip to main content".
    pub fn skip_label(mut self, label: &'a str) -> Self {
        self.skip_label = label;
        self
    }

    /// Move the focus to the page heading in this frame, as the skip link
    /// does. Ask for it in the frame after the rail changed the page, so a
    /// keyboard or screen reader starts on the new page rather than back in
    /// the rail, as Armature's `heading_rest` focus command does after
    /// navigation. Shift+Tab then returns to the top bar's actions.
    pub fn focus_heading(mut self) -> Self {
        self.focus_heading = true;
        self
    }

    /// Draw the shell across the available space, asking `part` for each
    /// [`ShellPart`]. Returns what the side navigation reported.
    pub fn show(self, ui: &mut Ui, mut part: impl FnMut(&mut Ui, ShellPart)) -> SideNavResponse {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        let area = ui.available_rect_before_wrap();
        ui.painter().rect_filled(area, 0.0, p.canvas);
        let skip = skip_link(ui, id.with("skip"), self.skip_label, area, p);
        let width = area.width();
        let layout = if width < RAIL_ROW_BELOW {
            RailLayout::Row
        } else if width < RAIL_NARROW_BELOW {
            RailLayout::Narrow
        } else {
            RailLayout::Column
        };
        let nav = self.nav.layout(layout);
        let main = Main {
            context: self.context,
            heading: &self.heading,
            skip: skip || self.focus_heading,
            spacing: ui.spacing().item_spacing,
        };
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            if layout == RailLayout::Row {
                let chosen = nav.show(ui);
                main.show(ui, foundations::SPACE_4, &mut part);
                return chosen;
            }
            let rail = if layout == RailLayout::Narrow {
                RAIL_WIDTH_NARROW
            } else {
                RAIL_WIDTH
            };
            ui.horizontal_top(|ui| {
                let column = |width: f32| Vec2::new(width, area.height());
                let top_down = Layout::top_down(Align::Min);
                let chosen = ui
                    .allocate_ui_with_layout(column(rail), top_down, |ui| {
                        ui.set_width(rail);
                        nav.fill_height().show(ui)
                    })
                    .inner;
                let rest = ui.available_width();
                ui.allocate_ui_with_layout(column(rest), top_down, |ui| {
                    ui.set_width(rest);
                    main.show(ui, foundations::SPACE_SHELL, &mut part);
                });
                chosen
            })
            .inner
        })
        .inner
    }
}

/// The shell's main column: the top bar, then the main landmark with the
/// page heading over the content.
struct Main<'a> {
    context: &'a str,
    heading: &'a PageHeading<'a>,
    /// Whether the skip link was activated this frame.
    skip: bool,
    /// The caller's spacing, which the content keeps.
    spacing: Vec2,
}

impl Main<'_> {
    /// Draw the column with its parts standing `inline` in from its edges.
    fn show(&self, ui: &mut Ui, inline: f32, part: &mut impl FnMut(&mut Ui, ShellPart)) {
        // The shell's own parts sit flush; what the application draws keeps
        // the caller's spacing.
        let mut draw = |ui: &mut Ui, which: ShellPart| {
            ui.spacing_mut().item_spacing = self.spacing;
            part(ui, which);
        };
        organisms::top_bar_inset(ui, self.context, inline, |ui| draw(ui, ShellPart::TopActions));
        let main = egui::UiBuilder::new().accessibility_role(Role::Main);
        ui.scope_with_bounds(main, |ui| {
            let region = ui.unique_id();
            let side = foundations::margin(inline);
            let heading = egui::Frame::new().inner_margin(egui::Margin {
                left: side,
                right: side,
                top: foundations::margin(foundations::SPACE_6),
                bottom: foundations::margin(foundations::SPACE_4),
            });
            let title = heading
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    page_heading_title(ui, self.heading, |ui| draw(ui, ShellPart::HeadingActions)).0
                })
                .inner;
            ui.ctx().accesskit_node_builder(region, |node| {
                node.push_labelled_by(title.id.accesskit_id());
            });
            if self.skip {
                title.request_focus();
            }
            let content = egui::Frame::new().inner_margin(egui::Margin {
                left: side,
                right: side,
                top: 0,
                bottom: foundations::margin(foundations::SPACE_SHELL),
            });
            content.show(ui, |ui| {
                ui.set_width(ui.available_width());
                layouts::nav_layout(ui, |ui| draw(ui, ShellPart::Content));
            });
        });
    }
}

/// The shell's skip link at its top-left corner, shown only while it has
/// the focus. Returns whether it was activated.
fn skip_link(ui: &mut Ui, id: egui::Id, words: &str, area: Rect, p: foundations::Palette) -> bool {
    let format = egui::TextFormat {
        font_id: FontId::proportional(foundations::TEXT_BASE),
        color: p.ink,
        underline: Stroke::new(foundations::BORDER_WIDTH, p.ink),
        line_height: Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT),
        ..Default::default()
    };
    let galley = ui
        .painter()
        .layout_job(egui::text::LayoutJob::single_section(words.to_owned(), format));
    let padding = Vec2::splat(foundations::SPACE_3);
    let rect = Rect::from_min_size(
        area.min + Vec2::splat(foundations::SPACE_4),
        galley.size() + padding * 2.0,
    );
    // Hidden, it is a Tab stop and nothing more, so a click on what lies
    // beneath it reaches that.
    let sense = if ui.memory(|memory| memory.has_focus(id)) {
        Sense::click()
    } else {
        Sense::FOCUSABLE
    };
    let mut response = ui.interact(rect, id, sense);
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Link, ui.is_enabled(), words));
    atoms::activate_as_link(ui, &mut response);
    if response.has_focus() {
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, id));
        painter.rect_filled(rect, 0.0, p.paper);
        painter.galley(rect.min + padding, galley, p.ink);
        painter.rect_stroke(
            rect.expand(foundations::FOCUS_OFFSET),
            0.0,
            Stroke::new(foundations::FOCUS_WIDTH, p.focus),
            egui::StrokeKind::Outside,
        );
    }
    response.clicked()
}
