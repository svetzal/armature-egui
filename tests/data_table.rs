//! The data table, observed through the accessibility tree and driven by
//! keys and clicks as a person would.

#[path = "support/focus.rs"]
mod focus;
#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::organisms::{
    Column, DataTable, DataTableIntent, Density, SortDirection, cell_detail, cell_text,
};
use egui::accesskit;
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use keys::press;
use support::harness;

#[derive(Clone)]
struct Tree {
    key: u32,
    name: &'static str,
    group: &'static str,
    height: u32,
}

const TREES: [Tree; 4] = [
    Tree {
        key: 1,
        name: "Alder",
        group: "Birch family",
        height: 12,
    },
    Tree {
        key: 2,
        name: "Birch",
        group: "Birch family",
        height: 30,
    },
    Tree {
        key: 3,
        name: "Cedar",
        group: "Cypress family",
        height: 60,
    },
    Tree {
        key: 4,
        name: "Douglas fir",
        group: "Pine family",
        height: 100,
    },
];

struct Bench {
    trees: Vec<Tree>,
    selectable: bool,
    sortable: bool,
    sort: Option<(&'static str, SortDirection)>,
    selected: Option<u32>,
    intents: Vec<DataTableIntent<u32>>,
    density: Density,
    with_actions: bool,
    actions: Vec<u32>,
}

impl Bench {
    fn grid() -> Self {
        Self {
            trees: TREES.to_vec(),
            selectable: true,
            sortable: true,
            sort: Some(("name", SortDirection::Ascending)),
            selected: None,
            intents: vec![],
            density: Density::Default,
            with_actions: false,
            actions: vec![],
        }
    }

    fn plain() -> Self {
        Self {
            selectable: false,
            sortable: false,
            sort: None,
            ..Self::grid()
        }
    }
}

fn draw(ui: &mut egui::Ui, bench: &mut Bench) {
    atoms::button(ui, "Before", ButtonVariant::Secondary);
    let mut columns = vec![
        Column::new("Identifier"),
        Column::new("Name").row_label(),
        Column::new("Height").numeric(),
    ];
    if bench.sortable {
        columns = vec![
            columns[0].sort_key("id"),
            columns[1].sort_key("name"),
            columns[2].sort_key("height"),
        ];
    }
    if bench.with_actions {
        columns.push(Column::new("Actions"));
    }
    let mut table = DataTable::new("trees", "Trees", &columns).density(bench.density);
    if let Some((key, direction)) = bench.sort {
        table = table.sort(key, direction);
    }
    if bench.selectable {
        table = table.selectable();
    }
    let keys: Vec<u32> = bench.trees.iter().map(|tree| tree.key).collect();
    let trees = bench.trees.clone();
    let mut pressed = None;
    let intent = table.show(ui, &keys, bench.selected.as_ref(), |ui, key, column| {
        let tree = trees.iter().find(|tree| tree.key == *key).expect("a shown tree");
        match column {
            0 => cell_text(ui, &format!("T-{}", tree.key)),
            1 => {
                cell_text(ui, tree.name);
                cell_detail(ui, tree.group)
            }
            2 => cell_text(ui, &format!("{} m", tree.height)),
            _ => {
                let button =
                    atoms::button(ui, &format!("Edit {}", tree.name), ButtonVariant::Secondary);
                if button.clicked() {
                    pressed = Some(tree.key);
                }
                Some(button)
            }
        }
    });
    bench.actions.extend(pressed);
    atoms::button(ui, "After", ButtonVariant::Secondary);
    if let Some(intent) = intent {
        match &intent {
            DataTableIntent::Selected(key) => bench.selected = Some(*key),
            DataTableIntent::Sort(key) => {
                let key: &'static str = match key.as_str() {
                    "id" => "id",
                    "height" => "height",
                    _ => "name",
                };
                let direction = match bench.sort {
                    Some((current, SortDirection::Ascending)) if current == key => {
                        SortDirection::Descending
                    }
                    _ => SortDirection::Ascending,
                };
                bench.sort = Some((key, direction));
                bench.trees.sort_by_key(|tree| match key {
                    "id" => tree.key,
                    "height" => tree.height,
                    _ => u32::from(tree.name.as_bytes()[0]),
                });
                if direction == SortDirection::Descending {
                    bench.trees.reverse();
                }
            }
        }
        bench.intents.push(intent);
    }
}

fn bench_harness(bench: Bench) -> Harness<'static, Bench> {
    harness().build_ui_state(draw, bench)
}

/// The grid position of the focused cell: its row index (0 for the header
/// row) and column index.
fn focused_cell(harness: &Harness<'_, Bench>) -> Option<(usize, usize)> {
    let focused = focus::focused(harness)?;
    let mut node = Some(focused.accesskit_node());
    while let Some(current) = node {
        if matches!(current.role(), Role::GridCell | Role::ColumnHeader) {
            return Some((current.data().row_index()?, current.data().column_index()?));
        }
        node = current.parent();
    }
    None
}

fn tab_into_the_grid(harness: &mut Harness<'_, Bench>) {
    harness.get_by_label("Before").focus();
    harness.run();
    press(harness, Key::Tab);
}

#[test]
fn a_sortable_selectable_table_is_a_named_grid_of_headers_rows_and_cells() {
    let mut bench = Bench::grid();
    bench.selected = Some(2);
    let harness = bench_harness(bench);
    let grid = harness.get_by_role_and_label(Role::Grid, "Trees");
    assert_eq!(grid.accesskit_node().data().row_count(), Some(5));
    assert_eq!(grid.accesskit_node().data().column_count(), Some(3));
    let headers: Vec<_> = harness.query_all_by_role(Role::ColumnHeader).collect();
    assert_eq!(headers.len(), 3);
    let name = harness.get_by_role_and_label(Role::ColumnHeader, "Name");
    assert_eq!(
        name.accesskit_node().data().sort_direction(),
        Some(accesskit::SortDirection::Ascending)
    );
    let height = harness.get_by_role_and_label(Role::ColumnHeader, "Height");
    assert_eq!(height.accesskit_node().data().sort_direction(), None);
    harness.get_by_role_and_label(Role::Button, "Sort by Name");
    let rows: Vec<_> = harness.query_all_by_role(Role::Row).collect();
    assert_eq!(rows.len(), 5, "a header row and four body rows");
    let selected: Vec<_> = rows
        .iter()
        .filter(|row| row.accesskit_node().is_selected() == Some(true))
        .map(|row| row.accesskit_node().data().row_index())
        .collect();
    assert_eq!(selected, vec![Some(2)]);
    assert_eq!(harness.query_all_by_role(Role::GridCell).count(), 12);
    let birch = harness.get_by_role_and_label(Role::Label, "Birch").accesskit_node();
    let button = birch.parent().expect("the row button");
    assert_eq!(button.role(), Role::Button);
    assert!(
        button.label().is_some_and(|name| name.starts_with("Birch")),
        "named by its words"
    );
    let cell = button.parent().and_then(|content| content.parent()).expect("a cell");
    assert_eq!(cell.role(), Role::GridCell);
    assert_eq!(cell.data().row_index(), Some(2));
    assert_eq!(cell.data().column_index(), Some(1));
}

#[test]
fn the_grid_is_one_tab_stop_that_lands_on_the_first_data_cell() {
    let mut harness = bench_harness(Bench::grid());
    tab_into_the_grid(&mut harness);
    assert_eq!(focused_cell(&harness), Some((1, 0)));
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused());
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_cell(&harness), Some((1, 0)));
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(harness.get_by_label("Before").is_focused());
}

#[test]
fn tab_lands_on_the_selected_rows_label_and_then_the_cell_focused_last() {
    let mut bench = Bench::grid();
    bench.selected = Some(3);
    let mut harness = bench_harness(bench);
    tab_into_the_grid(&mut harness);
    assert_eq!(focused_cell(&harness), Some((3, 1)), "the selected row's label cell");
    press(&mut harness, Key::ArrowRight);
    assert_eq!(focused_cell(&harness), Some((3, 2)));
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused());
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_cell(&harness), Some((3, 2)), "the cell focused last");
}

#[test]
fn arrows_move_cell_by_cell_without_wrapping_and_up_and_down_select() {
    let mut harness = bench_harness(Bench::grid());
    tab_into_the_grid(&mut harness);
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(focused_cell(&harness), Some((1, 0)), "no wrap at the start of a row");
    press(&mut harness, Key::ArrowRight);
    assert_eq!(focused_cell(&harness), Some((1, 1)));
    assert_eq!(harness.state().selected, None, "Left and Right leave the selection");
    press(&mut harness, Key::ArrowDown);
    assert_eq!(focused_cell(&harness), Some((2, 1)));
    assert_eq!(harness.state().selected, Some(2), "Down selects the row it reaches");
    press(&mut harness, Key::End);
    assert_eq!(focused_cell(&harness), Some((2, 2)));
    press(&mut harness, Key::ArrowRight);
    assert_eq!(focused_cell(&harness), Some((2, 2)), "no wrap at the end of a row");
    press(&mut harness, Key::Home);
    assert_eq!(focused_cell(&harness), Some((2, 0)));
    assert_eq!(harness.state().selected, Some(2), "Home and End leave the selection");
    for _ in 0..5 {
        press(&mut harness, Key::ArrowDown);
    }
    assert_eq!(focused_cell(&harness), Some((4, 0)), "no wrap past the last row");
    assert_eq!(harness.state().selected, Some(4));
    assert_eq!(
        harness.state().intents,
        vec![
            DataTableIntent::Selected(2),
            DataTableIntent::Selected(3),
            DataTableIntent::Selected(4),
        ],
        "one intent for each row reached"
    );
}

#[test]
fn the_header_row_is_reached_with_the_arrows_without_selecting() {
    let mut harness = bench_harness(Bench::grid());
    tab_into_the_grid(&mut harness);
    press(&mut harness, Key::ArrowUp);
    assert_eq!(focused_cell(&harness), Some((0, 0)));
    assert!(
        harness.get_by_label("Sort by Identifier").is_focused(),
        "the sort button takes the focus"
    );
    press(&mut harness, Key::ArrowUp);
    assert_eq!(focused_cell(&harness), Some((0, 0)), "no wrap above the header row");
    press(&mut harness, Key::ArrowRight);
    assert!(harness.get_by_label("Sort by Name").is_focused());
    assert_eq!(harness.state().intents, vec![]);
}

#[test]
fn enter_or_space_on_a_sort_heading_asks_to_sort_and_keeps_the_focus_there() {
    for key in [Key::Enter, Key::Space] {
        let mut harness = bench_harness(Bench::grid());
        tab_into_the_grid(&mut harness);
        press(&mut harness, Key::ArrowUp);
        press(&mut harness, Key::End);
        press(&mut harness, key);
        assert_eq!(
            harness.state().intents,
            vec![DataTableIntent::Sort("height".into())],
            "{key:?}"
        );
        assert!(harness.get_by_label("Sort by Height").is_focused(), "{key:?}");
        let height = harness.get_by_role_and_label(Role::ColumnHeader, "Height");
        assert_eq!(
            height.accesskit_node().data().sort_direction(),
            Some(accesskit::SortDirection::Ascending)
        );
    }
}

#[test]
fn control_home_and_end_go_to_the_first_and_last_cell_in_the_grid() {
    let mut harness = bench_harness(Bench::grid());
    tab_into_the_grid(&mut harness);
    keys::press_with(&mut harness, Modifiers::COMMAND, Key::End);
    assert_eq!(focused_cell(&harness), Some((4, 2)));
    assert_eq!(harness.state().selected, Some(4), "Ctrl+End selects the last row");
    keys::press_with(&mut harness, Modifiers::COMMAND, Key::Home);
    assert_eq!(focused_cell(&harness), Some((0, 0)));
    assert_eq!(harness.state().selected, Some(4), "the header row leaves the selection");
}

#[test]
fn enter_space_and_clicks_select_the_focused_or_clicked_row() {
    for key in [Key::Enter, Key::Space] {
        let mut harness = bench_harness(Bench::grid());
        tab_into_the_grid(&mut harness);
        press(&mut harness, key);
        assert_eq!(harness.state().selected, Some(1), "{key:?}");
        assert_eq!(focused_cell(&harness), Some((1, 0)));
    }
    let mut harness = bench_harness(Bench::grid());
    harness.get_by_label("30 m").click();
    harness.run();
    assert_eq!(harness.state().selected, Some(2));
    assert_eq!(focused_cell(&harness), Some((2, 2)), "a click focuses the cell");
}

#[test]
fn several_presses_in_one_frame_apply_in_order() {
    let mut harness = bench_harness(Bench::grid());
    tab_into_the_grid(&mut harness);
    for key in [Key::ArrowDown, Key::ArrowDown, Key::ArrowRight] {
        harness.input_mut().events.push(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run();
    assert_eq!(focused_cell(&harness), Some((3, 1)));
    assert_eq!(harness.state().selected, Some(3));
}

#[test]
fn the_focus_stays_with_its_record_across_redraws_and_sorting() {
    let mut harness = bench_harness(Bench::grid());
    tab_into_the_grid(&mut harness);
    press(&mut harness, Key::ArrowDown);
    harness.run();
    harness.run();
    assert_eq!(focused_cell(&harness), Some((2, 0)));
    harness.state_mut().trees.reverse();
    harness.run();
    let focused = harness.get_by_label("T-2").accesskit_node();
    let cell = focused.parent().and_then(|content| content.parent()).expect("a cell");
    assert!(harness.root().query_all(egui_kittest::kittest::By::new()).any(
        |node| node.is_focused()
            && node.accesskit_node().data().row_index() == cell.data().row_index()
            && node.accesskit_node().role() == Role::GridCell
    ));
}

#[test]
fn the_focused_cell_scrolls_into_view() {
    let mut bench = Bench::grid();
    bench.trees = (1..=40)
        .map(|key| Tree {
            key,
            name: "Alder",
            group: "Birch family",
            height: key,
        })
        .collect();
    let mut harness = bench_harness(bench);
    tab_into_the_grid(&mut harness);
    keys::press_with(&mut harness, Modifiers::COMMAND, Key::End);
    let last = harness.get_by_label("40 m").rect();
    assert!(last.bottom() < 520.0, "the last row is in view, at {}", last.bottom());
}

#[test]
fn control_home_scrolls_an_unsortable_heading_into_view() {
    let mut harness = harness().build_ui(|ui| {
        atoms::button(ui, "Before", ButtonVariant::Secondary);
        let columns = [
            Column::new("Number"),
            Column::new("Square").sort_key("square"),
        ];
        let rows: Vec<u32> = (1..=60).collect();
        let _ = DataTable::new("long", "Numbers", &columns).selectable().show(
            ui,
            &rows,
            None,
            |ui, row, _| cell_text(ui, &row.to_string()),
        );
    });
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    keys::press_with(&mut harness, Modifiers::COMMAND, Key::End);
    let top = |harness: &Harness<'_>| {
        harness.get_by_role_and_label(Role::ColumnHeader, "Number").rect().top()
    };
    assert!(top(&harness) < 0.0, "the headings scrolled away, to {}", top(&harness));
    keys::press_with(&mut harness, Modifiers::COMMAND, Key::Home);
    assert!(harness.get_by_role_and_label(Role::ColumnHeader, "Number").is_focused());
    let above = harness.get_by_label("Before").rect().bottom();
    assert!(top(&harness) >= above, "the heading is in view, at {}", top(&harness));
}

#[test]
fn a_table_with_nothing_to_sort_or_select_is_a_plain_table() {
    let mut bench = Bench::plain();
    bench.with_actions = true;
    let mut harness = bench_harness(bench);
    harness.get_by_role_and_label(Role::Table, "Trees");
    assert!(harness.query_by_role(Role::Grid).is_none());
    assert_eq!(harness.query_all_by_role(Role::GridCell).count(), 0);
    assert_eq!(harness.query_all_by_role(Role::Cell).count(), 16);
    tab_into_the_grid(&mut harness);
    let region = harness.get_by_role_and_label(Role::ScrollView, "Trees");
    assert!(region.is_focused(), "the scroll region is a Tab stop");
    press(&mut harness, Key::Tab);
    assert!(
        harness.get_by_label("Edit Alder").is_focused(),
        "controls are ordinary Tab stops"
    );
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Edit Birch").is_focused());
}

#[test]
fn the_arrow_keys_scroll_a_plain_tables_focused_region() {
    let mut bench = Bench::plain();
    bench.trees = (1..=40)
        .map(|key| Tree {
            key,
            name: "Alder",
            group: "Birch family",
            height: key,
        })
        .collect();
    let mut harness = bench_harness(bench);
    tab_into_the_grid(&mut harness);
    let before = harness.get_by_label("T-1").rect().top();
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::ArrowDown);
    let after = harness.get_by_label("T-1").rect().top();
    assert!(after < before - 40.0, "scrolled from {before} to {after}");
    press(&mut harness, Key::ArrowUp);
    let back = harness.get_by_label("T-1").rect().top();
    assert!(back > after, "Up scrolls back, from {after} to {back}");
    assert!(harness.get_by_role(Role::ScrollView).is_focused(), "the region keeps the focus");
}

#[test]
fn a_cell_whose_only_content_is_a_control_focuses_the_control() {
    let mut bench = Bench::grid();
    bench.with_actions = true;
    let mut harness = bench_harness(bench);
    tab_into_the_grid(&mut harness);
    assert_eq!(focused_cell(&harness), Some((1, 0)), "Tab skips the controls in other cells");
    press(&mut harness, Key::End);
    assert!(harness.get_by_label("Edit Alder").is_focused());
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().actions, vec![1]);
    press(&mut harness, Key::ArrowDown);
    assert!(harness.get_by_label("Edit Birch").is_focused());
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(focused_cell(&harness), Some((2, 2)));
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused(), "Tab leaves past the controls");
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_cell(&harness), Some((2, 2)), "Shift+Tab returns to the Tab stop");
}

#[test]
fn rows_are_at_least_the_row_height_and_grow_with_their_content() {
    let harness = bench_harness(Bench::grid());
    let alder = harness.get_by_label("T-1").rect();
    let birch = harness.get_by_label("T-2").rect();
    let two_lines = 13.0 * 1.5 + 11.0 * 1.5 + 24.0 + 1.0;
    assert!(
        (birch.top() - alder.top() - two_lines).abs() < 0.5,
        "row is {}",
        birch.top() - alder.top()
    );
    let mut bench = Bench::grid();
    bench.density = Density::Compact;
    let compact = bench_harness(bench);
    let alder = compact.get_by_label("T-1").rect();
    let birch = compact.get_by_label("T-2").rect();
    let two_lines = 13.0 * 1.5 + 11.0 * 1.5 + 12.0 + 1.0;
    assert!(
        (birch.top() - alder.top() - two_lines).abs() < 0.5,
        "compact row is {}",
        birch.top() - alder.top()
    );
}

#[test]
fn numeric_columns_end_at_the_trailing_edge() {
    let harness = bench_harness(Bench::grid());
    let short = harness.get_by_label("12 m").rect();
    let long = harness.get_by_label("100 m").rect();
    assert!((short.right() - long.right()).abs() < 0.5);
    assert!(long.left() < short.left());
}

#[test]
fn an_empty_table_shows_its_words_or_its_empty_content() {
    let plain = harness().build_ui(|ui| {
        let columns = [Column::new("Name")];
        let keys: [u32; 0] = [];
        let _ = DataTable::new("trees", "Trees", &columns).show(ui, &keys, None, |_, _, _| None);
    });
    plain.get_by_label("No records to display.");
    assert!(plain.query_by_role(Role::Table).is_none());
    let custom = harness().build_ui(|ui| {
        let columns = [Column::new("Name")];
        let keys: [u32; 0] = [];
        let _ = DataTable::new("trees", "Trees", &columns)
            .empty_label("Nothing planted yet.")
            .show(ui, &keys, None, |_, _, _| None);
        let _ = DataTable::new("more", "More trees", &columns)
            .empty(|ui| {
                ui.label("Plant a tree.");
            })
            .show(ui, &keys, None, |_, _, _| None);
    });
    custom.get_by_label("Nothing planted yet.");
    custom.get_by_label("Plant a tree.");
}

#[test]
fn the_caption_is_drawn_unless_hidden_and_always_names_the_table() {
    let shown = bench_harness(Bench::plain());
    assert_eq!(
        shown.query_all_by_label("Trees").count(),
        3,
        "the caption, the table and its scroll region"
    );
    let hidden = harness().build_ui(|ui| {
        let columns = [Column::new("Name")];
        let _ = DataTable::new("trees", "Trees", &columns).caption_hidden().show(
            ui,
            &[1_u32],
            None,
            |ui, _, _| cell_text(ui, "Aulne"),
        );
    });
    assert_eq!(hidden.query_all_by_label("Trees").count(), 2, "the table and its region");
    hidden.get_by_role_and_label(Role::Table, "Trees");
}

#[test]
fn sort_labels_follow_their_translation() {
    let harness = harness().build_ui(|ui| {
        let columns = [Column::new("Nom").sort_key("name")];
        let _ = DataTable::new("trees", "Arbres", &columns)
            .sort_label(|label| format!("Trier par {label}"))
            .sort("name", SortDirection::Descending)
            .show(ui, &[1_u32], None, |ui, _, _| cell_text(ui, "Aulne"));
    });
    harness.get_by_role_and_label(Role::Button, "Trier par Nom");
    let header = harness.get_by_role_and_label(Role::ColumnHeader, "Nom");
    assert_eq!(
        header.accesskit_node().data().sort_direction(),
        Some(accesskit::SortDirection::Descending)
    );
}

#[test]
fn every_cell_and_heading_sits_inside_its_row_where_it_is_drawn() {
    for bench in [Bench::grid(), Bench::plain()] {
        let harness = bench_harness(bench);
        let cells: Vec<_> = harness
            .root()
            .query_all(egui_kittest::kittest::By::new())
            .map(|node| node.accesskit_node())
            .filter(|node| matches!(node.role(), Role::GridCell | Role::Cell | Role::ColumnHeader))
            .collect();
        assert_eq!(cells.len(), 15, "three headings and twelve cells");
        for cell in cells {
            let row = cell.parent().expect("a parent");
            assert_eq!(row.role(), Role::Row, "{:?} at {:?}", cell.role(), cell.label());
            assert_eq!(row.data().row_index(), cell.data().row_index());
            let bounds = cell.data().bounds().expect("a cell has bounds");
            assert!(bounds.x1 > bounds.x0 && bounds.y1 > bounds.y0, "{bounds:?}");
            let around = row.data().bounds().expect("a row has bounds");
            assert!(around.y0 <= bounds.y0 && bounds.y1 <= around.y1, "{around:?}");
        }
    }
}

/// The role of the node that has the focus.
fn focused_role<State>(harness: &Harness<'_, State>) -> Option<Role> {
    focus::focused(harness).map(|node| node.accesskit_node().role())
}

#[test]
fn the_grid_focuses_a_selectable_rows_label_button_and_enter_selects_the_row() {
    let mut harness = bench_harness(Bench::grid());
    tab_into_the_grid(&mut harness);
    assert_eq!(focused_role(&harness), Some(Role::GridCell), "an ordinary cell");
    press(&mut harness, Key::ArrowRight);
    assert_eq!(focused_cell(&harness), Some((1, 1)));
    assert_eq!(focused_role(&harness), Some(Role::Button), "the row-label cell's button");
    assert_eq!(harness.state().selected, None);
    press(&mut harness, Key::Enter);
    let first = harness.state().trees[0].key;
    assert_eq!(harness.state().selected, Some(first));
    assert_eq!(focused_role(&harness), Some(Role::Button), "the focus stays on the button");
}

#[test]
fn a_click_on_a_rows_label_button_selects_the_row_and_focuses_the_button() {
    let mut harness = bench_harness(Bench::grid());
    let birch = harness.get_by_role_and_label(Role::Label, "Birch").accesskit_node();
    let button = birch.parent().expect("the row button").id();
    harness
        .root()
        .query_all(egui_kittest::kittest::By::new())
        .find(|node| node.accesskit_node().id() == button)
        .expect("the button")
        .click();
    harness.run();
    let birch_key = harness
        .state()
        .trees
        .iter()
        .find(|tree| tree.name == "Birch")
        .map(|tree| tree.key);
    assert_eq!(harness.state().selected, birch_key);
    assert_eq!(focused_role(&harness), Some(Role::Button));
}

#[test]
fn a_table_that_only_sorts_has_no_row_buttons() {
    let mut bench = Bench::grid();
    bench.selectable = false;
    let harness = bench_harness(bench);
    let birch = harness.get_by_role_and_label(Role::Label, "Birch").accesskit_node();
    assert_ne!(birch.parent().map(|node| node.role()), Some(Role::Button));
}

/// A plain table, or a sortable and selectable one, of 40 numbered rows,
/// taller than its scroll region, with a "Before" button above it. The
/// state keeps what the table reported.
fn long_table(grid: bool) -> Harness<'static, Vec<DataTableIntent<u32>>> {
    harness().build_ui_state(
        move |ui, intents: &mut Vec<DataTableIntent<u32>>| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let name = if grid {
                Column::new("Number").sort_key("number").row_label()
            } else {
                Column::new("Number")
            };
            let columns = [name, Column::new("Square").numeric()];
            let rows: Vec<u32> = (1..=40).collect();
            let mut table = DataTable::new("long", "Numbers", &columns);
            if grid {
                table = table.selectable();
            }
            let intent = table.show(ui, &rows, None, |ui, row, col| {
                let words = if col == 0 {
                    format!("Row {row}")
                } else {
                    (row * row).to_string()
                };
                cell_text(ui, &words)
            });
            intents.extend(intent);
        },
        vec![],
    )
}

type Long = Harness<'static, Vec<DataTableIntent<u32>>>;

/// Scroll the table's region down by `points` with the mouse wheel.
fn wheel(harness: &mut Long, points: f32) {
    let middle = harness.get_by_label("Row 3").rect().center();
    harness.hover_at(middle);
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -points),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    harness.run();
}

fn heading(harness: &Long) -> egui::Rect {
    harness.get_by_role_and_label(Role::ColumnHeader, "Number").rect()
}

#[test]
fn the_headings_stay_at_the_top_of_the_scroll_region_while_the_rows_scroll() {
    for grid in [false, true] {
        let mut harness = long_table(grid);
        let top = heading(&harness).top();
        let first = harness.get_by_label("Row 1").rect().top();
        wheel(&mut harness, 200.0);
        let moved = harness.get_by_label("Row 1").rect().top();
        assert!(moved < first - 100.0, "the rows scrolled: {first} to {moved}");
        assert!(
            (heading(&harness).top() - top).abs() <= 1.0,
            "the headings stayed, grid {grid}: {top} to {}",
            heading(&harness).top()
        );
    }
}

#[test]
fn a_click_on_a_heading_over_scrolled_rows_reaches_the_heading() {
    let mut harness = long_table(true);
    wheel(&mut harness, 200.0);
    let sort = harness.get_by_role_and_label(Role::Button, "Sort by Number").rect();
    assert!(sort.intersects(heading(&harness)), "the sort button is in the stuck heading");
    let at = sort.center();
    harness.hover_at(at);
    harness.run();
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.run();
    }
    assert_eq!(harness.state(), &vec![DataTableIntent::Sort("number".to_owned())]);
}

#[test]
fn the_headings_scroll_with_the_rows_while_the_focus_is_in_the_table() {
    let mut harness = long_table(false);
    wheel(&mut harness, 200.0);
    let stuck = heading(&harness).top();
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::ScrollView, "Numbers").is_focused());
    let scrolled = heading(&harness).top();
    assert!(scrolled < stuck - 100.0, "the headings scrolled away: {stuck} to {scrolled}");
}

#[test]
fn the_headings_scroll_with_the_rows_while_a_grid_cell_has_the_focus() {
    let mut harness = long_table(true);
    let top = heading(&harness).top();
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::ArrowRight);
    assert_eq!(focused_role(&harness), Some(Role::GridCell), "the first row's square");
    wheel(&mut harness, 200.0);
    let scrolled = heading(&harness).top();
    assert!(scrolled < top - 100.0, "the headings scrolled away: {top} to {scrolled}");
}

#[test]
fn the_headings_scroll_with_the_rows_while_a_control_in_a_plain_table_has_the_focus() {
    let mut harness = harness().build_ui_state(
        |ui, (): &mut ()| {
            let columns = [Column::new("Number"), Column::new("Square").numeric()];
            let rows: Vec<u32> = (1..=40).collect();
            let _ = DataTable::new("long", "Numbers", &columns).show(
                ui,
                &rows,
                None,
                |ui, row, col| {
                    if col == 0 {
                        Some(atoms::button(ui, &format!("Row {row}"), ButtonVariant::Secondary))
                    } else {
                        cell_text(ui, &(row * row).to_string())
                    }
                },
            );
        },
        (),
    );
    let top = harness.get_by_role_and_label(Role::ColumnHeader, "Number").rect().top();
    harness.get_by_role_and_label(Role::Button, "Row 1").focus();
    harness.run();
    let middle = harness.get_by_label("Row 3").rect().center();
    harness.hover_at(middle);
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -200.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    harness.run();
    assert!(harness.get_by_role_and_label(Role::Button, "Row 1").is_focused());
    let scrolled = harness.get_by_role_and_label(Role::ColumnHeader, "Number").rect().top();
    assert!(scrolled < top - 100.0, "the headings scrolled away: {top} to {scrolled}");
}

/// Sort the bench's trees tallest first, as the application does when the
/// sort changes from outside the table.
fn sort_tallest_first(harness: &mut Harness<'_, Bench>) {
    let bench = harness.state_mut();
    bench.sort = Some(("height", SortDirection::Descending));
    bench.trees.sort_by_key(|tree| std::cmp::Reverse(tree.height));
    harness.run();
    harness.run();
}

#[test]
fn a_focused_cell_keeps_the_focus_when_a_sort_moves_its_row() {
    let mut harness = bench_harness(Bench::grid());
    tab_into_the_grid(&mut harness);
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::End);
    assert_eq!(focused_cell(&harness), Some((2, 2)), "Birch's height");
    sort_tallest_first(&mut harness);
    assert_eq!(focused_cell(&harness), Some((3, 2)), "Birch is third tallest");
    press(&mut harness, Key::ArrowLeft);
    assert_eq!(focused_cell(&harness), Some((3, 1)));
    assert!(harness.get_by_label("Birch").accesskit_node().parent().is_some());
}

#[test]
fn a_focused_control_in_a_cell_keeps_the_focus_when_a_sort_moves_its_row() {
    let mut bench = Bench::grid();
    bench.with_actions = true;
    let mut harness = bench_harness(bench);
    tab_into_the_grid(&mut harness);
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::End);
    assert!(harness.get_by_label("Edit Birch").is_focused());
    sort_tallest_first(&mut harness);
    assert!(harness.get_by_label("Edit Birch").is_focused());
    press(&mut harness, Key::ArrowDown);
    assert!(
        harness.get_by_label("Edit Alder").is_focused(),
        "the keys go on from the new row"
    );
}
