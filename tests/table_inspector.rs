//! The table inspector, observed through the accessibility tree and driven
//! as a person would: search, sort, select, page.

#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::molecules::Pagination;
use armature_egui::organisms::{Column, SortDirection, cell_text};
use armature_egui::templates::{TableInspector, TableInspectorIntent};
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

const NAMES: [&str; 12] = [
    "Alder",
    "Birch",
    "Cedar",
    "Douglas fir",
    "Elm",
    "Fir",
    "Ginkgo",
    "Hemlock",
    "Ironwood",
    "Juniper",
    "Katsura",
    "Larch",
];

struct Bench {
    query: String,
    selected: Option<usize>,
    sort: SortDirection,
    page: usize,
    page_size: usize,
    intents: Vec<TableInspectorIntent<usize>>,
}

impl Default for Bench {
    fn default() -> Self {
        Self {
            query: String::new(),
            selected: None,
            sort: SortDirection::Ascending,
            page: 1,
            page_size: 5,
            intents: vec![],
        }
    }
}

fn draw(ui: &mut egui::Ui, bench: &mut Bench) {
    let needle = bench.query.to_lowercase();
    let mut found: Vec<usize> = (0..NAMES.len())
        .filter(|index| NAMES[*index].to_lowercase().contains(&needle))
        .collect();
    if bench.sort == SortDirection::Descending {
        found.reverse();
    }
    let total = found.len();
    let pages = total.div_ceil(bench.page_size).max(1);
    let first = (bench.page - 1) * bench.page_size;
    let rows: Vec<usize> = found.iter().skip(first).take(bench.page_size).copied().collect();
    let shown_first = if total == 0 { 0 } else { first + 1 };
    let paging = Pagination::new(bench.page, pages, shown_first, first + rows.len(), total)
        .page_sizes(&[5, 10], bench.page_size);
    let columns = [Column::new("Name").row_label().sort_key("name")];
    let status = bench.selected.map(|index| format!("{} selected.", NAMES[index]));
    let mut inspector = TableInspector::new("trees", "Trees", &columns, paging)
        .sort("name", bench.sort)
        .count_label(|total| format!("{total} trees"));
    if let Some(status) = &status {
        inspector = inspector.selection_label(status);
    }
    let intent = inspector.show(
        ui,
        &bench.query,
        &rows,
        bench.selected.as_ref(),
        |ui, index, _| cell_text(ui, NAMES[*index]),
        |ui| {
            ui.label("Details go here.");
        },
    );
    if let Some(intent) = intent {
        match &intent {
            TableInspectorIntent::QueryChanged(query) => {
                bench.query.clone_from(query);
                bench.page = 1;
            }
            TableInspectorIntent::ClearSearch => bench.query.clear(),
            TableInspectorIntent::Selected(index) => bench.selected = Some(*index),
            TableInspectorIntent::Sort(_) => {
                bench.sort = match bench.sort {
                    SortDirection::Ascending => SortDirection::Descending,
                    SortDirection::Descending => SortDirection::Ascending,
                };
            }
            TableInspectorIntent::Page(page) => bench.page = *page,
            TableInspectorIntent::PageSize(size) => {
                bench.page_size = *size;
                bench.page = 1;
            }
        }
        bench.intents.push(intent);
    }
}

fn bench_harness(bench: Bench) -> Harness<'static, Bench> {
    harness().with_size(egui::vec2(900.0, 700.0)).build_ui_state(draw, bench)
}

fn search<'h>(harness: &'h Harness<'_, Bench>) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::TextInput, "Search records")
}

#[test]
fn the_toolbar_counts_every_page_and_the_grid_shows_one() {
    let harness = bench_harness(Bench::default());
    search(&harness);
    harness.get_by_role_and_label(Role::Status, "12 trees");
    harness.get_by_role_and_label(Role::Status, "1–5 of 12");
    harness.get_by_role_and_label(Role::Grid, "Trees");
    assert_eq!(harness.query_all_by_role(Role::GridCell).count(), 5);
    harness.get_by_role_and_label(Role::Navigation, "Table pages");
    harness.get_by_role_and_label(Role::Heading, "Record details");
    harness.get_by_role_and_label(Role::Status, "No record selected.");
}

#[test]
fn tab_moves_from_the_search_to_the_grid_and_then_to_the_page_controls() {
    let mut harness = bench_harness(Bench::default());
    search(&harness).focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    let alder = harness.get_by_role_and_label(Role::Label, "Alder").accesskit_node();
    let button = alder.parent().expect("the row-label button");
    assert_eq!(button.role(), Role::Button);
    let cell = button.parent().and_then(|content| content.parent()).expect("a cell");
    assert_eq!(cell.role(), Role::GridCell);
    let button = button.id();
    let button_focused = |harness: &Harness<'_, Bench>| {
        harness
            .root()
            .query_all(egui_kittest::kittest::By::new())
            .any(|node| node.is_focused() && node.accesskit_node().id() == button)
    };
    assert!(button_focused(&harness), "the first data cell's row-label button");
    keys::press(&mut harness, Key::Tab);
    assert!(
        harness.get_by_role(Role::ComboBox).is_focused(),
        "past the grid, to the page size"
    );
    keys::press(&mut harness, Key::Tab);
    assert!(
        harness.get_by_role_and_label(Role::Button, "Next").is_focused(),
        "Previous is disabled"
    );
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(button_focused(&harness), "Shift+Tab returns to the grid's Tab stop");
}

#[test]
fn arrows_select_rows_and_the_selection_status_follows() {
    let mut harness = bench_harness(Bench::default());
    search(&harness).focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    keys::press(&mut harness, Key::ArrowDown);
    assert_eq!(harness.state().selected, Some(1));
    harness.get_by_role_and_label(Role::Status, "Birch selected.");
    keys::press(&mut harness, Key::ArrowUp);
    keys::press(&mut harness, Key::ArrowUp);
    assert!(harness.get_by_label("Sort by Name").is_focused());
    keys::press(&mut harness, Key::Enter);
    assert_eq!(harness.state().sort, SortDirection::Descending);
    assert!(
        harness.get_by_label("Sort by Name").is_focused(),
        "the focus stays on the heading"
    );
    assert_eq!(harness.state().selected, Some(0), "the header row leaves the selection");
}

#[test]
fn next_pages_through_the_records_and_keeps_the_focus_on_the_last_page() {
    let mut harness = bench_harness(Bench::default());
    harness.get_by_role_and_label(Role::Button, "Next").focus();
    harness.run();
    keys::press(&mut harness, Key::Enter);
    harness.get_by_role_and_label(Role::Status, "6–10 of 12");
    keys::press(&mut harness, Key::Enter);
    harness.get_by_role_and_label(Role::Status, "11–12 of 12");
    let next = harness.get_by_role_and_label(Role::Button, "Next");
    assert!(next.is_focused());
    assert!(next.accesskit_node().is_disabled());
    assert_eq!(
        harness.state().intents,
        vec![TableInspectorIntent::Page(2), TableInspectorIntent::Page(3)]
    );
}

#[test]
fn a_search_that_finds_nothing_offers_to_clear_it_and_returns_the_focus() {
    let mut harness = bench_harness(Bench::default());
    search(&harness).focus();
    search(&harness).type_text("zz");
    harness.run();
    harness.get_by_label("No matching records");
    harness.get_by_label("No records match “zz”.");
    assert!(harness.query_by_role(Role::Grid).is_none());
    harness.get_by_role_and_label(Role::Status, "0–0 of 0");
    let clear = harness
        .query_all_by_role_and_label(Role::Button, "Clear search")
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("the empty state's clear action");
    clear.click();
    harness.run();
    assert_eq!(harness.state().query, "");
    assert!(search(&harness).is_focused());
    assert_eq!(harness.state().intents.last(), Some(&TableInspectorIntent::ClearSearch));
}

#[test]
fn choosing_a_page_size_reports_it() {
    let mut harness = bench_harness(Bench::default());
    harness.get_by_role(Role::ComboBox).focus();
    harness.run();
    keys::press(&mut harness, Key::ArrowDown);
    keys::press(&mut harness, Key::ArrowDown);
    keys::press(&mut harness, Key::Enter);
    assert_eq!(harness.state().intents, vec![TableInspectorIntent::PageSize(10)]);
    harness.get_by_role_and_label(Role::Status, "1–10 of 12");
}

#[test]
fn every_word_follows_its_translation() {
    let empty = harness().with_size(egui::vec2(900.0, 700.0)).build_ui(|ui| {
        let columns = [Column::new("Nom").sort_key("name")];
        let paging = Pagination::new(1, 1, 0, 0, 0);
        let _ = TableInspector::new("arbres", "Arbres", &columns, paging)
            .inspector_title("Détails de l'arbre")
            .selection_label("Aucun arbre choisi.")
            .search_label("Chercher des arbres")
            .clear_label("Effacer la recherche")
            .empty_label("Aucun arbre à afficher.")
            .no_results_title("Aucun arbre trouvé")
            .no_results_label(|query| format!("Aucun arbre ne correspond à « {query} »."))
            .count_label(|total| format!("{total} arbres"))
            .density(armature_egui::organisms::Density::Compact)
            .sort_label(|label| format!("Trier par {label}"))
            .show(ui, "", &[] as &[usize], None, |_, _, _| None, |_| ());
    });
    empty.get_by_role_and_label(Role::Heading, "Détails de l'arbre");
    empty.get_by_role_and_label(Role::Status, "Aucun arbre choisi.");
    empty.get_by_role_and_label(Role::TextInput, "Chercher des arbres");
    empty.get_by_role_and_label(Role::Status, "0 arbres");
    empty.get_by_label("Aucun arbre à afficher.");
    let searched = harness().with_size(egui::vec2(900.0, 700.0)).build_ui(|ui| {
        let columns = [Column::new("Nom").sort_key("name")];
        let paging = Pagination::new(1, 1, 1, 1, 1);
        let _ = TableInspector::new("arbres", "Arbres", &columns, paging)
            .clear_label("Effacer la recherche")
            .no_results_title("Aucun arbre trouvé")
            .no_results_label(|query| format!("Aucun arbre ne correspond à « {query} »."))
            .sort_label(|label| format!("Trier par {label}"))
            .show(ui, "zz", &[] as &[usize], None, |_, _, _| None, |_| ());
        let _ = TableInspector::new("plus", "Plus", &columns, Pagination::new(1, 1, 1, 1, 1))
            .sort_label(|label| format!("Trier par {label}"))
            .show(ui, "", &[0_usize], None, |ui, _, _| cell_text(ui, "Aulne"), |_| ());
    });
    searched.get_by_label("Aucun arbre trouvé");
    searched.get_by_label("Aucun arbre ne correspond à « zz ».");
    assert_eq!(
        searched
            .query_all_by_role_and_label(Role::Button, "Effacer la recherche")
            .count(),
        2
    );
    searched.get_by_role_and_label(Role::Button, "Trier par Nom");
}

#[test]
fn the_toolbar_clear_button_clears_the_search() {
    let bench = Bench {
        query: "al".into(),
        ..Bench::default()
    };
    let mut harness = bench_harness(bench);
    harness.get_by_role_and_label(Role::Button, "Clear search").click();
    harness.run();
    assert_eq!(harness.state().query, "");
    assert!(search(&harness).is_focused());
    assert_eq!(harness.state().intents, vec![TableInspectorIntent::ClearSearch]);
}

#[test]
fn the_skip_link_comes_first_and_moves_the_focus_to_the_details_region() {
    let mut harness = bench_harness(Bench::default());
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::Link, "Skip to Record details").is_focused());
    keys::press(&mut harness, Key::Enter);
    assert!(harness.get_by_role(Role::Complementary).is_focused());
}

#[test]
fn toolbar_actions_sit_on_the_search_line_and_come_after_it_in_the_tab_order() {
    let mut harness = harness().with_size(egui::vec2(900.0, 700.0)).build_ui(|ui| {
        let columns = [Column::new("Name").row_label()];
        let paging = Pagination::new(1, 1, 1, 2, 2);
        let _ = TableInspector::new("trees", "Trees", &columns, paging)
            .actions(|ui| {
                let _ = armature_egui::atoms::button(
                    ui,
                    "Add tree",
                    armature_egui::atoms::ButtonVariant::Primary,
                );
            })
            .show(
                ui,
                "",
                &[0_usize, 1],
                None,
                |ui, index, _| cell_text(ui, NAMES[*index]),
                |ui| {
                    ui.label("Details go here.");
                },
            );
    });
    let search = harness.get_by_role_and_label(Role::TextInput, "Search records").rect();
    let add = harness.get_by_role_and_label(Role::Button, "Add tree").rect();
    assert!((add.center().y - search.center().y).abs() < 1.0);
    harness.get_by_role_and_label(Role::TextInput, "Search records").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Add tree").is_focused());
}

#[test]
fn a_focused_body_cell_keeps_the_focus_when_a_sort_moves_its_row() {
    let mut harness = bench_harness(Bench {
        page_size: 10,
        ..Bench::default()
    });
    search(&harness).focus();
    harness.run();
    for key in [Key::Tab, Key::ArrowDown, Key::ArrowDown] {
        keys::press(&mut harness, key);
    }
    assert!(harness.get_by_role_and_label(Role::Button, "Cedar").is_focused());
    harness.state_mut().sort = SortDirection::Descending;
    harness.run();
    harness.run();
    assert!(
        harness.get_by_role_and_label(Role::Button, "Cedar").is_focused(),
        "Cedar, now the last row, keeps the focus"
    );
    keys::press(&mut harness, Key::ArrowUp);
    assert!(harness.get_by_role_and_label(Role::Button, "Douglas fir").is_focused());
}

#[test]
fn a_table_inspector_reports_the_limited_query_after_the_search_delay() {
    let mut h = harness().with_step_dt(0.025).build_ui_state(
        |ui, query: &mut String| {
            let columns = [Column::new("Name").row_label()];
            let inspector =
                TableInspector::new("trees", "Trees", &columns, Pagination::new(1, 1, 1, 1, 1))
                    .search_placeholder("Name or group")
                    .search_maxlength(3)
                    .search_debounce(std::time::Duration::from_millis(250));
            if let Some(TableInspectorIntent::QueryChanged(value)) =
                inspector.show(ui, query, &[1], None, |ui, _, _| cell_text(ui, "Alder"), |_| {})
            {
                *query = value;
            }
        },
        String::new(),
    );
    let search = h.get_by_role(Role::TextInput);
    assert_eq!(search.accesskit_node().placeholder(), Some("Name or group"));
    search.focus();
    search.type_text("Alder");
    h.run_steps(4);
    assert_eq!(h.state(), "");
    h.run_steps(12);
    assert_eq!(h.state(), "Ald");
}
