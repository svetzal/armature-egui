//! Armature's treegrid, as its contract section "Treegrid" sets it: the APG
//! Treegrid, with rows and cells that both take the focus.

#[path = "support/focus.rs"]
mod focus;
#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::foundations::{self, Theme};
use armature_egui::organisms::{Column, SortDirection, TreeGrid, TreeNode, TreeState, cell_text};
use egui::epaint::Shape;
use egui::{Event, Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use keys::{press_each as press, press_with};
use support::harness;

/// The treegrid's state, what it reported, and whether archive's children
/// have arrived.
#[derive(Default)]
struct Bench {
    state: TreeState<&'static str>,
    loads: Vec<&'static str>,
    sorts: Vec<String>,
    changes: usize,
    archive_loaded: bool,
    no_rows: bool,
    /// Times the Open button in mix.exs's Kind cell was pressed.
    opened: usize,
}

/// The catalogue's files: docs (guides (install.md, usage.md), README.md),
/// lib (armature.ex), archive (loads 2025.md), scratch (empty), mix.exs.
fn roots(bench: &Bench) -> Vec<TreeNode<&'static str>> {
    if bench.no_rows {
        return Vec::new();
    }
    let archive = if bench.archive_loaded {
        TreeNode::parent("archive", "archive", vec![TreeNode::end("2025", "2025.md")])
    } else {
        TreeNode::not_loaded("archive", "archive")
    };
    vec![
        TreeNode::parent(
            "docs",
            "docs",
            vec![
                TreeNode::parent(
                    "guides",
                    "guides",
                    vec![
                        TreeNode::end("install", "install.md"),
                        TreeNode::end("usage", "usage.md"),
                    ],
                ),
                TreeNode::end("readme", "README.md"),
            ],
        ),
        TreeNode::parent("lib", "lib", vec![TreeNode::end("armature", "armature.ex")]),
        archive,
        TreeNode::parent("scratch", "scratch", Vec::new()),
        TreeNode::end("mix", "mix.exs"),
    ]
}

fn columns() -> [Column<'static>; 3] {
    [
        Column::new("Name"),
        Column::new("Kind").sort_key("kind"),
        Column::new("Size").numeric().sort_key("size"),
    ]
}

fn bench(expanded: &[&'static str], selected: &[&'static str]) -> Harness<'static, Bench> {
    let mut state = TreeState::default();
    state.expanded.extend(expanded.iter().copied());
    state.selected.extend(selected.iter().copied());
    let mut harness = harness().build_ui_state(
        |ui, bench: &mut Bench| {
            let _ = ui.button("Before");
            let roots = roots(bench);
            let mut opened = 0;
            let output = TreeGrid::new("files", "Files", &columns())
                .sort("kind", SortDirection::Ascending)
                .show(ui, &roots, &mut bench.state, |ui, key, column| match (*key, column) {
                    ("mix", 1) => {
                        let open = ui.button("Open");
                        if open.clicked() {
                            opened += 1;
                        }
                        Some(open)
                    }
                    (_, 1) => cell_text(ui, "File"),
                    _ => cell_text(ui, "4 KB"),
                });
            bench.opened += opened;
            bench.loads.extend(output.load);
            bench.sorts.extend(output.sort);
            if output.selection_changed {
                bench.changes += 1;
            }
            let _ = ui.button("After");
        },
        Bench {
            state,
            ..Bench::default()
        },
    );
    harness.run();
    harness
}

fn tab_in(harness: &mut Harness<'_, Bench>) {
    harness.get_by_label("Before").focus();
    harness.run();
    press(harness, &[Key::Tab]);
}

fn row<'h>(harness: &'h Harness<'_, Bench>, words: &'h str) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::Row, words)
}

/// What has the focus: `Row words`, `RowHeader words`, `GridCell row,col`,
/// `ColumnHeader words` or another node's role and name.
fn focused(harness: &Harness<'_, Bench>) -> String {
    let Some(node) = focus::focused(harness) else {
        return "nothing".to_owned();
    };
    let data = node.accesskit_node();
    match data.role() {
        Role::GridCell => format!(
            "GridCell {},{}",
            data.data().row_index().unwrap_or_default(),
            data.data().column_index().unwrap_or_default()
        ),
        role => format!("{role:?} {}", data.label().unwrap_or_default()),
    }
}

fn selected(harness: &Harness<'_, Bench>) -> Vec<&'static str> {
    let mut keys: Vec<&'static str> = harness.state().state.selected.iter().copied().collect();
    keys.sort_unstable();
    keys
}

fn visible(harness: &Harness<'_, Bench>) -> Vec<String> {
    harness
        .query_all_by_role(Role::Row)
        .filter_map(|row| row.accesskit_node().label())
        .collect()
}

/// A node's children as a screen reader gets them: AccessKit's platform
/// adapters leave out generic containers and show their children instead.
fn shown_children<'t>(
    node: &egui_kittest::kittest::AccessKitNode<'t>,
) -> Vec<egui_kittest::kittest::AccessKitNode<'t>> {
    node.children()
        .flat_map(|child| {
            if child.role() == Role::GenericContainer {
                shown_children(&child)
            } else {
                vec![child]
            }
        })
        .collect()
}

fn click_at(harness: &mut Harness<'_, Bench>, at: egui::Pos2) {
    harness.hover_at(at);
    harness.run();
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.run();
    }
}

/// A point on the chevron of the row named `words` at `level`.
fn chevron(harness: &Harness<'_, Bench>, words: &str, level: f32) -> egui::Pos2 {
    let header = harness.get_by_role_and_label(Role::RowHeader, words).rect();
    let x = header.left()
        + foundations::SPACE_4
        + level * foundations::SPACE_4
        + foundations::TEXT_SMALL / 2.0;
    egui::pos2(x, header.center().y)
}

#[test]
fn tab_lands_on_the_first_row_and_then_leaves() {
    let mut harness = bench(&[], &[]);
    tab_in(&mut harness);
    assert_eq!(focused(&harness), "Row docs");
    press(&mut harness, &[Key::Tab]);
    assert_eq!(focused(&harness), "Button After");
    press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused(&harness), "Row docs");
    press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused(&harness), "Button Before");
}

#[test]
fn tab_lands_on_the_selected_row_or_the_first_when_it_is_hidden() {
    let mut shown = bench(&["docs"], &["readme"]);
    tab_in(&mut shown);
    assert_eq!(focused(&shown), "Row README.md");
    let mut hidden = bench(&[], &["readme"]);
    tab_in(&mut hidden);
    assert_eq!(focused(&hidden), "Row docs");
}

#[test]
fn tab_returns_to_the_cell_focused_last() {
    let mut harness = bench(&[], &[]);
    tab_in(&mut harness);
    // Right expands lib, then moves to its first cell, then to Kind.
    press(
        &mut harness,
        &[
            Key::ArrowDown,
            Key::ArrowRight,
            Key::ArrowRight,
            Key::ArrowRight,
        ],
    );
    assert_eq!(focused(&harness), "GridCell 2,1");
    press(&mut harness, &[Key::Tab]);
    press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused(&harness), "GridCell 2,1");
}

#[test]
fn on_a_row_down_up_home_and_end_move_between_rows() {
    let mut harness = bench(&["docs"], &[]);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(focused(&harness), "Row README.md");
    press(&mut harness, &[Key::End]);
    assert_eq!(focused(&harness), "Row mix.exs");
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(focused(&harness), "Row mix.exs", "no wrapping");
    press(&mut harness, &[Key::Home, Key::ArrowUp]);
    assert_eq!(focused(&harness), "Row docs");
    assert_eq!(selected(&harness), [] as [&str; 0], "selection does not follow the focus");
}

#[test]
fn on_a_row_right_expands_then_moves_to_the_first_cell() {
    let mut harness = bench(&[], &[]);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(focused(&harness), "Row docs");
    assert_eq!(row(&harness, "docs").accesskit_node().data().is_expanded(), Some(true));
    assert_eq!(
        visible(&harness),
        [
            "docs",
            "guides",
            "README.md",
            "lib",
            "archive",
            "scratch",
            "mix.exs"
        ]
    );
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(focused(&harness), "RowHeader docs");
    press(&mut harness, &[Key::ArrowLeft]);
    assert_eq!(focused(&harness), "Row docs", "Left in the first cell returns to the row");
    press(&mut harness, &[Key::End, Key::ArrowRight]);
    assert_eq!(focused(&harness), "RowHeader mix.exs", "an end row");
}

#[test]
fn on_a_row_left_collapses_then_moves_to_the_parent_row() {
    let mut harness = bench(&["docs", "guides"], &[]);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(focused(&harness), "Row install.md");
    press(&mut harness, &[Key::ArrowLeft]);
    assert_eq!(focused(&harness), "Row guides");
    press(&mut harness, &[Key::ArrowLeft]);
    assert_eq!(row(&harness, "guides").accesskit_node().data().is_expanded(), Some(false));
    press(&mut harness, &[Key::ArrowLeft]);
    assert_eq!(focused(&harness), "Row docs");
}

#[test]
fn in_a_cell_the_grid_keys_move_one_cell() {
    let mut harness = bench(&["docs"], &[]);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowRight, Key::ArrowRight, Key::ArrowDown]);
    assert_eq!(focused(&harness), "GridCell 2,1");
    press(&mut harness, &[Key::End]);
    assert_eq!(focused(&harness), "GridCell 2,2");
    press(&mut harness, &[Key::Home]);
    assert_eq!(focused(&harness), "RowHeader guides");
    press(&mut harness, &[Key::ArrowUp, Key::ArrowUp]);
    assert_eq!(focused(&harness), "ColumnHeader Name");
    press_with(&mut harness, Modifiers::CTRL, Key::End);
    assert_eq!(focused(&harness), "GridCell 7,2", "mix.exs's Size");
    press_with(&mut harness, Modifiers::CTRL, Key::Home);
    assert_eq!(focused(&harness), "ColumnHeader Name");
    assert_eq!(selected(&harness), [] as [&str; 0]);
}

#[test]
fn enter_and_space_select_the_row_from_the_row_or_a_cell() {
    let mut harness = bench(&[], &["mix"]);
    tab_in(&mut harness);
    press(&mut harness, &[Key::Home, Key::Enter]);
    assert_eq!(selected(&harness), ["docs"]);
    assert_eq!(harness.state().changes, 1);
    press(
        &mut harness,
        &[
            Key::End,
            Key::ArrowRight,
            Key::ArrowRight,
            Key::ArrowRight,
            Key::Space,
        ],
    );
    assert_eq!(selected(&harness), ["mix"]);
    assert_eq!(focused(&harness), "GridCell 5,2");
}

#[test]
fn enter_on_a_sort_heading_sorts_and_keeps_the_focus() {
    let mut harness = bench(&["docs"], &[]);
    tab_in(&mut harness);
    press(
        &mut harness,
        &[
            Key::ArrowRight,
            Key::ArrowRight,
            Key::ArrowUp,
            Key::ArrowRight,
        ],
    );
    assert_eq!(focused(&harness), "Button Sort by Size");
    press(&mut harness, &[Key::Enter]);
    assert_eq!(harness.state().sorts, ["size"]);
    assert_eq!(focused(&harness), "Button Sort by Size");
    assert_eq!(selected(&harness), [] as [&str; 0]);
}

#[test]
fn a_cell_with_one_control_gives_the_focus_to_the_control() {
    let mut harness = bench(&[], &[]);
    tab_in(&mut harness);
    press(&mut harness, &[Key::End, Key::ArrowRight, Key::ArrowRight]);
    assert_eq!(focused(&harness), "Button Open");
    press(&mut harness, &[Key::Enter]);
    assert_eq!(harness.state().opened, 1);
}

#[test]
fn a_row_not_loaded_is_busy_until_its_children_arrive() {
    let mut harness = bench(&[], &[]);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown, Key::ArrowRight]);
    assert_eq!(harness.state().loads, ["archive"]);
    let archive = row(&harness, "archive").accesskit_node();
    assert!(archive.data().is_busy());
    assert_eq!(archive.description().as_deref(), Some("Loading"));
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(focused(&harness), "Row archive", "Right waits");
    harness.state_mut().archive_loaded = true;
    harness.run();
    assert_eq!(focused(&harness), "Row archive");
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(focused(&harness), "Row 2025.md");
}

#[test]
fn an_empty_expanded_row_shows_and_is_described_by_empty() {
    let harness = bench(&["scratch"], &[]);
    let scratch = row(&harness, "scratch").accesskit_node();
    assert_eq!(scratch.description().as_deref(), Some("Empty"));
    let p = Theme::default().palette(harness.ctx.theme());
    let empty = texts(&harness).into_iter().find(|(text, ..)| text == "Empty");
    let (_, colour, size, at) = empty.expect("Empty is drawn");
    assert_eq!((colour, size), (p.muted, foundations::TEXT_SMALL));
    let words = words_x(&harness, "scratch");
    assert!(
        (at.x - words - foundations::SPACE_4).abs() < 0.5,
        "lines up with a child's words"
    );
    assert!(at.y > harness.get_by_role_and_label(Role::RowHeader, "scratch").rect().center().y);
}

#[test]
fn no_rows_show_the_grid_s_empty_words() {
    let mut harness = bench(&[], &[]);
    harness.state_mut().no_rows = true;
    harness.run();
    assert!(harness.query_by_role(Role::TreeGrid).is_none());
    assert!(harness.query_by_label("No records to display.").is_some());
}

#[test]
fn the_words_are_parameters() {
    let harness = harness().build_ui(|ui| {
        let roots = vec![
            TreeNode::not_loaded(1, "Grain"),
            TreeNode::parent(2, "Herb", Vec::new()),
        ];
        let mut state = TreeState::default();
        state.expanded.extend([1, 2]);
        let columns = [Column::new("Nom")];
        let _ = TreeGrid::new("pantry", "Garde-manger", &columns)
            .loading_label("Chargement")
            .empty_label("Vide")
            .show(ui, &roots, &mut state, |_, _, _| None);
        let none: Vec<TreeNode<u32>> = Vec::new();
        let mut empty = TreeState::default();
        let _ = TreeGrid::new("bare", "Rien", &columns)
            .no_records_label("Aucun enregistrement.")
            .show(ui, &none, &mut empty, |_, _, _| None);
    });
    let grain = harness.get_by_role_and_label(Role::Row, "Grain").accesskit_node();
    assert_eq!(grain.description().as_deref(), Some("Chargement"));
    let herb = harness.get_by_role_and_label(Role::Row, "Herb").accesskit_node();
    assert_eq!(herb.description().as_deref(), Some("Vide"));
    assert!(harness.query_by_label("Aucun enregistrement.").is_some());
}

#[test]
fn the_rows_have_their_level_position_set_size_and_selected_state() {
    let harness = bench(&["docs", "guides"], &["usage"]);
    let grid = harness.get_by_role(Role::TreeGrid).accesskit_node();
    assert_eq!(grid.label().as_deref(), Some("Files"));
    // AccessKit's level and position count from zero: aria-level 3 is
    // level 2, and aria-posinset 2 is position 1.
    let usage = row(&harness, "usage.md").accesskit_node();
    assert_eq!(usage.level(), Some(2));
    assert_eq!(usage.position_in_set(), Some(1));
    assert_eq!(usage.size_of_set(), Some(2));
    assert_eq!(usage.is_selected(), Some(true));
    assert_eq!(usage.data().is_expanded(), None, "an end row");
    assert_eq!(row(&harness, "guides").accesskit_node().data().is_expanded(), Some(true));
    assert_eq!(row(&harness, "lib").accesskit_node().data().is_expanded(), Some(false));
    for row in harness
        .query_all_by_role(Role::Row)
        .filter(|row| row.accesskit_node().label().is_some())
    {
        assert!(
            row.accesskit_node().is_selected().is_some(),
            "every body row has a selected state"
        );
    }
}

#[test]
fn the_first_cell_is_the_row_header_and_the_sorted_heading_has_its_direction() {
    let harness = bench(&[], &[]);
    let docs = row(&harness, "docs").accesskit_node();
    let cells: Vec<Role> = shown_children(&docs)
        .iter()
        .map(egui_kittest::kittest::AccessKitNode::role)
        .collect();
    assert_eq!(cells, [Role::RowHeader, Role::GridCell, Role::GridCell]);
    let kind = harness.get_by_role_and_label(Role::ColumnHeader, "Kind").accesskit_node();
    assert_eq!(kind.data().sort_direction(), Some(egui::accesskit::SortDirection::Ascending));
    let size = harness.get_by_role_and_label(Role::ColumnHeader, "Size").accesskit_node();
    assert_eq!(size.data().sort_direction(), None);
}

#[test]
fn each_heading_has_the_column_index_of_its_cells() {
    let harness = bench(&[], &[]);
    let headings: Vec<_> = ["Name", "Kind", "Size"]
        .iter()
        .map(|words| {
            let heading = harness.get_by_role_and_label(Role::ColumnHeader, words);
            heading.accesskit_node().data().column_index()
        })
        .collect();
    let docs = row(&harness, "docs").accesskit_node();
    let cells: Vec<_> =
        shown_children(&docs).iter().map(|cell| cell.data().column_index()).collect();
    assert_eq!(headings, [Some(0), Some(1), Some(2)]);
    assert_eq!(headings, cells);
}

#[test]
fn a_click_on_a_cell_focuses_it_and_selects_the_row() {
    let mut harness = bench(&[], &[]);
    let lib = row(&harness, "lib").accesskit_node();
    let size = shown_children(&lib)[2].bounding_box().expect("the Size cell has bounds");
    #[allow(clippy::cast_possible_truncation)]
    let at = egui::pos2(size.x0 as f32 + 4.0, size.y0 as f32 + 4.0);
    click_at(&mut harness, at);
    assert_eq!(focused(&harness), "GridCell 2,2");
    assert_eq!(selected(&harness), ["lib"]);
}

#[test]
fn a_click_on_a_chevron_expands_and_collapses_without_selecting() {
    let mut harness = bench(&[], &[]);
    let at = chevron(&harness, "docs", 0.0);
    click_at(&mut harness, at);
    assert_eq!(row(&harness, "docs").accesskit_node().data().is_expanded(), Some(true));
    let at = chevron(&harness, "archive", 0.0);
    click_at(&mut harness, at);
    assert_eq!(harness.state().loads, ["archive"]);
    let at = chevron(&harness, "docs", 0.0);
    click_at(&mut harness, at);
    assert_eq!(row(&harness, "docs").accesskit_node().data().is_expanded(), Some(false));
    assert_eq!(selected(&harness), [] as [&str; 0]);
}

#[test]
fn expanding_a_row_above_the_focused_row_by_a_click_keeps_the_focus() {
    let mut harness = bench(&[], &[]);
    tab_in(&mut harness);
    press(&mut harness, &[Key::End, Key::ArrowRight, Key::ArrowRight, Key::ArrowRight]);
    assert_eq!(focused(&harness), "GridCell 5,2");
    let at = chevron(&harness, "docs", 0.0);
    click_at(&mut harness, at);
    assert_eq!(visible(&harness)[1], "guides");
    assert_eq!(focused(&harness), "GridCell 7,2", "still mix.exs's Size cell, now row 7");
    press(&mut harness, &[Key::ArrowLeft, Key::ArrowLeft, Key::ArrowLeft]);
    assert_eq!(focused(&harness), "Row mix.exs");
}

#[test]
fn a_chevron_click_keeps_the_focus_on_a_control_in_a_cell() {
    let mut harness = bench(&[], &[]);
    tab_in(&mut harness);
    press(&mut harness, &[Key::End, Key::ArrowRight, Key::ArrowRight]);
    assert_eq!(focused(&harness), "Button Open");
    let at = chevron(&harness, "lib", 0.0);
    click_at(&mut harness, at);
    assert_eq!(visible(&harness)[2], "armature.ex");
    assert_eq!(focused(&harness), "Button Open");
}

#[test]
fn a_chevron_click_does_not_take_the_focus_from_outside() {
    let mut harness = bench(&[], &[]);
    harness.get_by_label("After").focus();
    harness.run();
    let at = chevron(&harness, "docs", 0.0);
    click_at(&mut harness, at);
    assert_eq!(row(&harness, "docs").accesskit_node().data().is_expanded(), Some(true));
    assert_eq!(focused(&harness), "nothing", "the click surrenders the button's focus");
}

#[test]
fn collapsing_a_row_that_holds_the_focus_moves_it_to_the_row() {
    let mut harness = bench(&["docs", "guides"], &["usage"]);
    tab_in(&mut harness);
    assert_eq!(focused(&harness), "Row usage.md");
    let at = chevron(&harness, "docs", 0.0);
    click_at(&mut harness, at);
    assert_eq!(focused(&harness), "Row docs");
    assert_eq!(selected(&harness), ["usage"], "the hidden row stays selected");
}

/// The text the last frame drew, with its colour, size and top left.
fn texts(harness: &Harness<'_, Bench>) -> Vec<(String, egui::Color32, f32, egui::Pos2)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) => {
                let format = &text.galley.job.sections.first()?.format;
                Some((text.galley.text().to_owned(), format.color, format.font_id.size, text.pos))
            }
            _ => None,
        })
        .collect()
}

fn words_x(harness: &Harness<'_, Bench>, words: &str) -> f32 {
    texts(harness)
        .into_iter()
        .find(|(text, ..)| text == words)
        .map(|(.., at)| at.x)
        .expect("the words are drawn")
}

#[test]
fn the_indent_sits_in_the_first_cell_after_its_padding() {
    let harness = bench(&["docs", "guides"], &[]);
    let header = harness.get_by_role_and_label(Role::RowHeader, "docs").rect();
    let docs = words_x(&harness, "docs");
    let chevron_and_gap = foundations::TEXT_SMALL + foundations::SPACE_2;
    assert!((docs - header.left() - foundations::SPACE_4 - chevron_and_gap).abs() < 0.5);
    assert!((words_x(&harness, "guides") - docs - foundations::SPACE_4).abs() < 0.5);
    assert!((words_x(&harness, "README.md") - words_x(&harness, "guides")).abs() < 0.5);
    assert!((words_x(&harness, "install.md") - docs - foundations::SPACE_4 * 2.0).abs() < 0.5);
}

fn rects(harness: &Harness<'_, Bench>) -> Vec<egui::epaint::RectShape> {
    harness
        .output()
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            Shape::Vec(shapes) => shapes.clone(),
            shape => vec![shape.clone()],
        })
        .filter_map(|shape| match shape {
            Shape::Rect(rect) => Some(rect),
            _ => None,
        })
        .collect()
}

#[test]
fn the_selected_row_surface_and_bar_span_the_whole_row() {
    let harness = bench(&[], &["lib"]);
    let p = Theme::default().palette(harness.ctx.theme());
    let lib = row(&harness, "lib").rect();
    let drawn = rects(&harness);
    assert!(drawn.iter().any(|rect| rect.fill == p.selected && rect.rect == lib));
    assert!(
        drawn
            .iter()
            .any(|rect| rect.fill == p.accent && (rect.rect.left() - lib.left()).abs() < 0.01),
        "the accent bar at the row's start"
    );
}

#[test]
fn a_focused_row_has_its_ring_inside_the_row_and_a_focused_cell_inside_the_cell() {
    let mut harness = bench(&[], &[]);
    tab_in(&mut harness);
    let p = Theme::default().palette(harness.ctx.theme());
    let docs = row(&harness, "docs").rect();
    let ring = |harness: &Harness<'_, Bench>| {
        rects(harness)
            .into_iter()
            .find(|rect| {
                rect.stroke.color == p.focus && rect.stroke.width == foundations::FOCUS_WIDTH
            })
            .expect("a focus ring")
    };
    assert_eq!(ring(&harness).rect, docs);
    press(&mut harness, &[Key::ArrowRight, Key::ArrowRight]);
    let header = harness.get_by_role_and_label(Role::RowHeader, "docs").rect();
    let cell_ring = ring(&harness);
    assert!(header.contains_rect(cell_ring.rect), "{cell_ring:?} inside {header:?}");
    assert_eq!(cell_ring.stroke_kind, egui::StrokeKind::Inside);
}

#[test]
fn the_caption_is_drawn_above_the_headings_unless_hidden() {
    let shown = bench(&[], &[]);
    let p = Theme::default().palette(shown.ctx.theme());
    let (_, colour, size, at) = texts(&shown)
        .into_iter()
        .find(|(text, ..)| text == "Files")
        .expect("the caption");
    assert_eq!((colour, size), (p.ink, foundations::TEXT_BASE));
    // Armature's caption is a line of 1.5 line height with space-3 around
    // it, aligned with the table: its words start space-3 in from the
    // table's edge, and the headings start space-3 below the line.
    let grid = shown.get_by_role(Role::TreeGrid).rect();
    let words = shown.get_by_role_and_label(Role::Label, "Files").rect();
    assert!((words.left() - grid.left() - foundations::SPACE_3).abs() < 0.5);
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    let below = grid.top() - (words.center().y + line / 2.0);
    assert!((below - foundations::SPACE_3).abs() < 0.5, "{below}");
    assert!(at.y < grid.top());
    let hidden = harness().build_ui(|ui| {
        let roots = vec![TreeNode::end(1, "Oat")];
        let mut state = TreeState::default();
        let columns = [Column::new("Name")];
        let _ = TreeGrid::new("pantry", "Pantry", &columns).caption_hidden().show(
            ui,
            &roots,
            &mut state,
            |_, _, _| None,
        );
    });
    assert!(
        hidden
            .query_by_label("Pantry")
            .is_none_or(|node| node.accesskit_node().role() == Role::TreeGrid)
    );
    assert_eq!(
        hidden.get_by_role(Role::TreeGrid).accesskit_node().label().as_deref(),
        Some("Pantry")
    );
}

#[test]
fn the_rows_are_not_striped() {
    let harness = bench(&["docs", "guides"], &[]);
    let p = Theme::default().palette(harness.ctx.theme());
    assert!(rects(&harness).iter().all(|rect| rect.fill != p.stripe));
}
