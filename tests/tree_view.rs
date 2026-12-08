//! Armature's tree view, as its contract section "Tree view" sets it: the
//! APG Tree View, single-select or multi-select, with a roving Tab stop.

mod support;

use armature_egui::foundations::{self, Theme};
use armature_egui::organisms::{TreeNode, TreeState, TreeView};
use egui::epaint::Shape;
use egui::{Event, Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// The tree's state, the parents it asked to load, how many times it
/// reported a change, and whether Grain's children have arrived.
#[derive(Default)]
struct Bench {
    state: TreeState<u32>,
    multi: bool,
    loads: Vec<u32>,
    changes: usize,
    grain_loaded: bool,
    no_nodes: bool,
}

/// Fruit (Apple, Berry (Blue, Rasp)), Grain (loads Oat and Rye), Herb (no
/// children), Nut.
fn roots(bench: &Bench) -> Vec<TreeNode<u32>> {
    if bench.no_nodes {
        return Vec::new();
    }
    let grain = if bench.grain_loaded {
        TreeNode::parent(6, "Grain", vec![TreeNode::end(9, "Oat"), TreeNode::end(10, "Rye")])
    } else {
        TreeNode::not_loaded(6, "Grain")
    };
    vec![
        TreeNode::parent(
            1,
            "Fruit",
            vec![
                TreeNode::end(2, "Apple"),
                TreeNode::parent(
                    3,
                    "Berry",
                    vec![TreeNode::end(4, "Blue"), TreeNode::end(5, "Rasp")],
                ),
            ],
        ),
        grain,
        TreeNode::parent(7, "Herb", Vec::new()),
        TreeNode::end(8, "Nut"),
    ]
}

fn bench(expanded: &[u32], selected: &[u32], multi: bool) -> Harness<'static, Bench> {
    let mut state = TreeState::default();
    state.expanded.extend(expanded.iter().copied());
    state.selected.extend(selected.iter().copied());
    let mut harness = harness().build_ui_state(
        |ui, bench: &mut Bench| {
            let _ = ui.button("Before");
            let roots = roots(bench);
            let mut tree = TreeView::new("pantry", "Pantry", &roots, &mut bench.state);
            if bench.multi {
                tree = tree.multi_select();
            }
            let output = tree.show(ui);
            if output.response.changed() {
                bench.changes += 1;
            }
            bench.loads.extend(output.load);
            let _ = ui.button("After");
        },
        Bench {
            state,
            multi,
            ..Bench::default()
        },
    );
    harness.run();
    harness
}

fn press(harness: &mut Harness<'_, Bench>, keys: &[Key]) {
    for key in keys {
        harness.key_press(*key);
        harness.run();
    }
}

fn type_char(harness: &mut Harness<'_, Bench>, typed: &str) {
    harness.event(Event::Text(typed.to_owned()));
    harness.run();
}

/// Tab from the button before the tree.
fn tab_in(harness: &mut Harness<'_, Bench>) {
    harness.get_by_label("Before").focus();
    harness.run();
    press(harness, &[Key::Tab]);
}

fn focused(harness: &Harness<'_, Bench>) -> Option<String> {
    harness
        .query_all_by_role(Role::TreeItem)
        .find(egui_kittest::Node::is_focused)
        .and_then(|item| item.accesskit_node().label())
}

fn item<'h>(harness: &'h Harness<'_, Bench>, words: &'h str) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::TreeItem, words)
}

fn selected(harness: &Harness<'_, Bench>) -> Vec<u32> {
    let mut keys: Vec<u32> = harness.state().state.selected.iter().copied().collect();
    keys.sort_unstable();
    keys
}

fn visible(harness: &Harness<'_, Bench>) -> Vec<String> {
    harness
        .query_all_by_role(Role::TreeItem)
        .filter_map(|item| item.accesskit_node().label())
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

/// A point on the chevron of the node named `words` at `level`.
fn chevron(harness: &Harness<'_, Bench>, words: &str, level: f32) -> egui::Pos2 {
    let row = item(harness, words).rect();
    let x = row.left()
        + foundations::SPACE_2
        + level * foundations::SPACE_4
        + foundations::TEXT_SMALL / 2.0;
    egui::pos2(x, row.center().y)
}

#[test]
fn tab_lands_on_the_first_node_when_none_is_selected_and_then_leaves() {
    let mut harness = bench(&[], &[], false);
    tab_in(&mut harness);
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("After").is_focused());
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Before").is_focused());
}

#[test]
fn tab_lands_on_the_selected_node() {
    let mut harness = bench(&[1], &[2], false);
    tab_in(&mut harness);
    assert_eq!(focused(&harness).as_deref(), Some("Apple"));
}

#[test]
fn tab_lands_on_the_first_node_when_the_selected_one_is_hidden() {
    let mut harness = bench(&[], &[2], false);
    tab_in(&mut harness);
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
}

#[test]
fn in_a_multi_select_tree_tab_lands_on_the_first_selected_node() {
    let mut harness = bench(&[1], &[8, 2], true);
    tab_in(&mut harness);
    assert_eq!(focused(&harness).as_deref(), Some("Apple"));
    let mut hidden = bench(&[], &[2, 8], true);
    tab_in(&mut hidden);
    assert_eq!(focused(&hidden).as_deref(), Some("Fruit"), "the first selected is hidden");
}

#[test]
fn tab_returns_to_the_selected_node_after_the_focus_moved_away() {
    let mut harness = bench(&[], &[7], false);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown, Key::ArrowDown, Key::Tab]);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Herb"));
}

#[test]
fn down_and_up_move_the_focus_without_wrapping_or_selecting() {
    let mut harness = bench(&[1], &[], false);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(focused(&harness).as_deref(), Some("Berry"));
    press(&mut harness, &[Key::ArrowUp, Key::ArrowUp, Key::ArrowUp]);
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
    press(&mut harness, &[Key::End, Key::ArrowDown]);
    assert_eq!(focused(&harness).as_deref(), Some("Nut"));
    press(&mut harness, &[Key::Home]);
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
    assert_eq!(selected(&harness), [] as [u32; 0], "selection never follows the focus");
    assert_eq!(harness.state().changes, 0);
}

#[test]
fn right_expands_a_parent_then_moves_to_its_first_child() {
    let mut harness = bench(&[], &[], false);
    tab_in(&mut harness);
    assert_eq!(item(&harness, "Fruit").accesskit_node().data().is_expanded(), Some(false));
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
    assert_eq!(item(&harness, "Fruit").accesskit_node().data().is_expanded(), Some(true));
    assert_eq!(visible(&harness), ["Fruit", "Apple", "Berry", "Grain", "Herb", "Nut"]);
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(focused(&harness).as_deref(), Some("Apple"));
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(focused(&harness).as_deref(), Some("Apple"), "an end node does nothing");
}

#[test]
fn left_collapses_a_parent_then_moves_to_the_parent() {
    let mut harness = bench(&[1, 3], &[], false);
    tab_in(&mut harness);
    press(&mut harness, &[Key::End]);
    press(&mut harness, &[Key::Home, Key::ArrowDown, Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(focused(&harness).as_deref(), Some("Blue"));
    press(&mut harness, &[Key::ArrowLeft]);
    assert_eq!(focused(&harness).as_deref(), Some("Berry"));
    press(&mut harness, &[Key::ArrowLeft]);
    assert_eq!(focused(&harness).as_deref(), Some("Berry"));
    assert_eq!(item(&harness, "Berry").accesskit_node().data().is_expanded(), Some(false));
    press(&mut harness, &[Key::ArrowLeft, Key::ArrowLeft]);
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
    assert_eq!(visible(&harness), ["Fruit", "Grain", "Herb", "Nut"]);
    press(&mut harness, &[Key::End, Key::ArrowLeft]);
    assert_eq!(focused(&harness).as_deref(), Some("Nut"), "a top-level end node");
}

#[test]
fn star_expands_the_collapsed_siblings_and_keeps_the_focus() {
    let mut harness = bench(&[], &[], false);
    tab_in(&mut harness);
    press(&mut harness, &[Key::End]);
    type_char(&mut harness, "*");
    assert_eq!(focused(&harness).as_deref(), Some("Nut"));
    for parent in ["Fruit", "Grain", "Herb"] {
        assert_eq!(item(&harness, parent).accesskit_node().data().is_expanded(), Some(true));
    }
    assert_eq!(harness.state().loads, [6]);
}

#[test]
fn a_character_moves_to_the_next_node_starting_with_it_one_press_at_a_time() {
    let mut harness = bench(&[1, 3], &[], false);
    tab_in(&mut harness);
    type_char(&mut harness, "b");
    assert_eq!(focused(&harness).as_deref(), Some("Berry"));
    type_char(&mut harness, "B");
    assert_eq!(focused(&harness).as_deref(), Some("Blue"));
    type_char(&mut harness, "b");
    assert_eq!(focused(&harness).as_deref(), Some("Berry"), "wraps");
    type_char(&mut harness, "n");
    assert_eq!(focused(&harness).as_deref(), Some("Nut"));
    // "fr" is not collected: each letter is its own search.
    type_char(&mut harness, "f");
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
    type_char(&mut harness, "r");
    assert_eq!(focused(&harness).as_deref(), Some("Rasp"));
}

#[test]
fn enter_and_space_select_the_focused_node_in_a_single_select_tree() {
    let mut harness = bench(&[1], &[8], false);
    tab_in(&mut harness);
    press(&mut harness, &[Key::Home, Key::ArrowDown, Key::Enter]);
    assert_eq!(selected(&harness), [2]);
    assert_eq!(harness.state().changes, 1);
    press(&mut harness, &[Key::ArrowDown, Key::Space]);
    assert_eq!(selected(&harness), [3]);
    press(&mut harness, &[Key::Space]);
    assert_eq!(selected(&harness), [3], "Space again keeps it");
}

#[test]
fn space_and_enter_toggle_in_a_multi_select_tree() {
    let mut harness = bench(&[], &[8], true);
    tab_in(&mut harness);
    press(&mut harness, &[Key::Home, Key::Space]);
    assert_eq!(selected(&harness), [1, 8]);
    press(&mut harness, &[Key::Enter]);
    assert_eq!(selected(&harness), [8]);
}

#[test]
fn shift_arrows_move_and_toggle_the_node_they_reach() {
    let mut harness = bench(&[], &[], true);
    tab_in(&mut harness);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    harness.run();
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Herb"));
    assert_eq!(selected(&harness), [6, 7]);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowUp);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Grain"));
    assert_eq!(selected(&harness), [7]);
}

#[test]
fn shift_space_selects_from_the_last_toggled_node_to_the_focus() {
    let mut harness = bench(&[1], &[], true);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowDown, Key::Space, Key::End]);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Space);
    harness.run();
    assert_eq!(selected(&harness), [2, 3, 6, 7, 8]);
}

#[test]
fn ctrl_a_selects_every_visible_node_then_unselects_them_all() {
    let mut harness = bench(&[], &[], true);
    tab_in(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    assert_eq!(selected(&harness), [1, 6, 7, 8]);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    assert_eq!(selected(&harness), [] as [u32; 0]);
}

#[test]
fn a_single_select_tree_ignores_the_multi_select_keys() {
    let mut harness = bench(&[], &[], false);
    tab_in(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    harness.run();
    assert_eq!(selected(&harness), [] as [u32; 0]);
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
}

#[test]
fn a_parent_not_loaded_is_busy_until_its_children_arrive() {
    let mut harness = bench(&[], &[], false);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowDown, Key::ArrowRight]);
    assert_eq!(harness.state().loads, [6]);
    let grain = item(&harness, "Grain").accesskit_node();
    assert!(grain.data().is_busy());
    assert_eq!(grain.description().as_deref(), Some("Loading"));
    assert_eq!(grain.data().is_expanded(), Some(true));
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(focused(&harness).as_deref(), Some("Grain"), "Right waits");
    harness.state_mut().grain_loaded = true;
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Grain"), "the focus stays");
    assert!(!item(&harness, "Grain").accesskit_node().data().is_busy());
    assert_eq!(visible(&harness), ["Fruit", "Grain", "Oat", "Rye", "Herb", "Nut"]);
    press(&mut harness, &[Key::ArrowRight]);
    assert_eq!(focused(&harness).as_deref(), Some("Oat"));
}

#[test]
fn a_busy_parent_takes_the_keys_as_an_expanded_parent() {
    let mut harness = bench(&[6], &[], false);
    tab_in(&mut harness);
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(focused(&harness).as_deref(), Some("Herb"));
    press(&mut harness, &[Key::ArrowUp, Key::ArrowLeft]);
    assert_eq!(item(&harness, "Grain").accesskit_node().data().is_expanded(), Some(false));
}

#[test]
fn an_empty_expanded_parent_shows_and_is_described_by_empty() {
    let harness = bench(&[7], &[], false);
    let herb = item(&harness, "Herb").accesskit_node();
    assert_eq!(herb.description().as_deref(), Some("Empty"));
    let p = Theme::default().palette(harness.ctx.theme());
    let empty = texts(&harness).into_iter().find(|(text, ..)| text == "Empty");
    let (_, colour, size, at) = empty.expect("Empty is drawn");
    assert_eq!((colour, size), (p.muted, foundations::TEXT_SMALL));
    let herb = item(&harness, "Herb").rect();
    assert!(at.y >= herb.bottom(), "below the parent");
    assert!(
        (at.x - words_x(&harness, "Herb") - foundations::SPACE_4).abs() < 0.5,
        "indented as a child"
    );
}

#[test]
fn a_tree_with_no_nodes_shows_no_items() {
    let mut harness = bench(&[], &[], false);
    harness.state_mut().no_nodes = true;
    harness.run();
    assert!(harness.query_by_role(Role::Tree).is_none());
    let p = Theme::default().palette(harness.ctx.theme());
    let words = texts(&harness).into_iter().find(|(text, ..)| text == "No items");
    assert_eq!(words.map(|(_, colour, ..)| colour), Some(p.muted));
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
        let _ = TreeView::new("pantry", "Garde-manger", &roots, &mut state)
            .loading_label("Chargement")
            .empty_label("Vide")
            .show(ui);
        let none: Vec<TreeNode<u32>> = Vec::new();
        let mut empty = TreeState::default();
        let _ = TreeView::new("bare", "Rien", &none, &mut empty)
            .no_items_label("Aucun élément")
            .show(ui);
    });
    let grain = harness.get_by_role_and_label(Role::TreeItem, "Grain").accesskit_node();
    assert_eq!(grain.description().as_deref(), Some("Chargement"));
    let herb = harness.get_by_role_and_label(Role::TreeItem, "Herb").accesskit_node();
    assert_eq!(herb.description().as_deref(), Some("Vide"));
    assert!(harness.query_by_label("Aucun élément").is_some());
}

#[test]
fn the_tree_is_named_and_multiselectable_only_in_multi_select() {
    let single = bench(&[], &[], false);
    let tree = single.get_by_role(Role::Tree);
    assert_eq!(tree.accesskit_node().label().as_deref(), Some("Pantry"));
    assert!(!tree.accesskit_node().is_multiselectable());
    let multi = bench(&[], &[], true);
    assert!(multi.get_by_role(Role::Tree).accesskit_node().is_multiselectable());
}

#[test]
fn every_node_has_its_level_position_set_size_and_selected_state() {
    let harness = bench(&[1, 3], &[5], false);
    // AccessKit's level and position count from zero: aria-level 3 is
    // level 2, and aria-posinset 2 is position 1.
    let rasp = item(&harness, "Rasp").accesskit_node();
    assert_eq!(rasp.level(), Some(2));
    assert_eq!(rasp.position_in_set(), Some(1));
    assert_eq!(rasp.size_of_set(), Some(2));
    assert_eq!(rasp.is_selected(), Some(true));
    assert_eq!(rasp.data().is_expanded(), None, "an end node has no expanded state");
    let nut = item(&harness, "Nut").accesskit_node();
    assert_eq!(
        (nut.level(), nut.position_in_set(), nut.size_of_set()),
        (Some(0), Some(3), Some(4))
    );
    for item in harness.query_all_by_role(Role::TreeItem) {
        assert!(item.accesskit_node().is_selected().is_some(), "every node has a selected state");
    }
}

#[test]
fn an_expanded_parent_holds_its_children_in_a_group() {
    let harness = bench(&[1], &[], false);
    let fruit = item(&harness, "Fruit");
    let group = fruit
        .accesskit_node()
        .children()
        .find(|child| child.role() == Role::Group)
        .expect("Fruit holds a group");
    assert_eq!(group.size_of_set(), Some(2));
    let words: Vec<String> = group
        .children()
        .filter(|child| child.role() == Role::TreeItem)
        .filter_map(|child| child.label())
        .collect();
    assert_eq!(words, ["Apple", "Berry"]);
    let tree = harness.get_by_role(Role::Tree).accesskit_node();
    assert_eq!(tree.size_of_set(), Some(4));
}

#[test]
fn a_click_on_the_words_focuses_and_selects_the_node() {
    let mut harness = bench(&[1], &[8], false);
    let apple = item(&harness, "Apple").rect().center();
    click_at(&mut harness, apple);
    assert_eq!(focused(&harness).as_deref(), Some("Apple"));
    assert_eq!(selected(&harness), [2]);
    assert_eq!(harness.state().changes, 1);
}

#[test]
fn a_click_on_the_words_toggles_in_a_multi_select_tree() {
    let mut harness = bench(&[], &[8], true);
    let nut = item(&harness, "Nut").rect().center();
    click_at(&mut harness, nut);
    assert_eq!(selected(&harness), [] as [u32; 0]);
    let herb = item(&harness, "Herb").rect().center();
    click_at(&mut harness, herb);
    assert_eq!(selected(&harness), [7]);
}

#[test]
fn a_click_on_a_chevron_expands_and_collapses_without_selecting() {
    let mut harness = bench(&[], &[], false);
    let at = chevron(&harness, "Fruit", 0.0);
    click_at(&mut harness, at);
    assert_eq!(item(&harness, "Fruit").accesskit_node().data().is_expanded(), Some(true));
    let at = chevron(&harness, "Grain", 0.0);
    click_at(&mut harness, at);
    assert_eq!(harness.state().loads, [6]);
    let at = chevron(&harness, "Fruit", 0.0);
    click_at(&mut harness, at);
    assert_eq!(item(&harness, "Fruit").accesskit_node().data().is_expanded(), Some(false));
    assert_eq!(selected(&harness), [] as [u32; 0]);
}

#[test]
fn the_chevron_column_from_the_row_start_to_the_words_takes_the_click() {
    let mut harness = bench(&[1], &[], false);
    let row = item(&harness, "Berry").rect();
    click_at(&mut harness, egui::pos2(row.left() + 1.0, row.center().y));
    assert_eq!(item(&harness, "Berry").accesskit_node().data().is_expanded(), Some(true));
    let words = words_x(&harness, "Berry");
    click_at(&mut harness, egui::pos2(words - 1.0, row.center().y));
    assert_eq!(item(&harness, "Berry").accesskit_node().data().is_expanded(), Some(false));
    assert_eq!(selected(&harness), [] as [u32; 0]);
    click_at(&mut harness, egui::pos2(words + 1.0, row.center().y));
    assert_eq!(selected(&harness), [3], "the words select");
}

#[test]
fn collapsing_a_parent_that_holds_the_focus_moves_the_focus_to_it() {
    let mut harness = bench(&[1, 3], &[4], false);
    tab_in(&mut harness);
    assert_eq!(focused(&harness).as_deref(), Some("Blue"));
    let at = chevron(&harness, "Fruit", 0.0);
    click_at(&mut harness, at);
    assert_eq!(focused(&harness).as_deref(), Some("Fruit"));
    assert_eq!(selected(&harness), [4], "the hidden node stays selected");
}

#[test]
fn a_chevron_click_above_the_focused_node_keeps_the_focus() {
    let mut harness = bench(&[], &[8], false);
    tab_in(&mut harness);
    assert_eq!(focused(&harness).as_deref(), Some("Nut"));
    let at = chevron(&harness, "Fruit", 0.0);
    click_at(&mut harness, at);
    assert_eq!(item(&harness, "Fruit").accesskit_node().data().is_expanded(), Some(true));
    assert_eq!(focused(&harness).as_deref(), Some("Nut"), "expanding");
    let at = chevron(&harness, "Fruit", 0.0);
    click_at(&mut harness, at);
    assert_eq!(focused(&harness).as_deref(), Some("Nut"), "collapsing");
}

#[test]
fn a_chevron_click_does_not_take_the_focus_from_outside() {
    let mut harness = bench(&[], &[], false);
    harness.get_by_label("Before").focus();
    harness.run();
    let at = chevron(&harness, "Fruit", 0.0);
    click_at(&mut harness, at);
    assert_eq!(item(&harness, "Fruit").accesskit_node().data().is_expanded(), Some(true));
    assert_eq!(focused(&harness), None);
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

/// Where the words of the node named `words` start.
fn words_x(harness: &Harness<'_, Bench>, words: &str) -> f32 {
    texts(harness)
        .into_iter()
        .find(|(text, ..)| text == words)
        .map(|(.., at)| at.x)
        .expect("the words are drawn")
}

#[test]
fn each_level_indents_its_rows_by_space_four_and_end_nodes_line_up() {
    let harness = bench(&[1, 3], &[], false);
    let fruit = words_x(&harness, "Fruit");
    assert!((words_x(&harness, "Apple") - fruit - foundations::SPACE_4).abs() < 0.5);
    assert!(
        (words_x(&harness, "Berry") - words_x(&harness, "Apple")).abs() < 0.5,
        "end and parent line up"
    );
    assert!((words_x(&harness, "Blue") - fruit - foundations::SPACE_4 * 2.0).abs() < 0.5);
    assert!((words_x(&harness, "Nut") - fruit).abs() < 0.5);
}

#[test]
fn each_row_is_at_least_the_target_size_with_ink_words_at_text_base() {
    let harness = bench(&[], &[], false);
    let p = Theme::default().palette(harness.ctx.theme());
    for row in harness.query_all_by_role(Role::TreeItem) {
        assert!(row.rect().height() >= foundations::TARGET_SIZE, "{:?}", row.rect());
    }
    let nut = texts(&harness).into_iter().find(|(text, ..)| text == "Nut").expect("Nut");
    assert_eq!((nut.1, nut.2), (p.ink, foundations::TEXT_BASE));
}

/// Every rectangle the last frame filled, flattened.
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
fn a_selected_node_has_the_selected_surface_and_the_accent_bar() {
    let harness = bench(&[], &[8], false);
    let p = Theme::default().palette(harness.ctx.theme());
    let nut = item(&harness, "Nut").rect();
    let drawn = rects(&harness);
    assert!(drawn.iter().any(|rect| rect.fill == p.selected && rect.rect == nut));
    let bar = drawn
        .iter()
        .find(|rect| rect.fill == p.accent && (rect.rect.left() - nut.left()).abs() < 0.01)
        .expect("the accent bar");
    assert_eq!(bar.rect.width(), foundations::CUE_WIDTH);
    assert_eq!(bar.rect.height(), nut.height());
}

#[test]
fn the_focus_ring_is_drawn_inside_the_row() {
    let mut harness = bench(&[], &[], false);
    tab_in(&mut harness);
    let p = Theme::default().palette(harness.ctx.theme());
    let fruit = item(&harness, "Fruit").rect();
    let ring = rects(&harness)
        .into_iter()
        .find(|rect| rect.stroke.color == p.focus)
        .expect("a focus ring");
    assert_eq!(ring.rect, fruit);
    assert_eq!(ring.stroke_kind, egui::StrokeKind::Inside);
    assert_eq!(ring.stroke.width, foundations::FOCUS_WIDTH);
}

#[test]
fn a_hovered_node_shows_the_hover_surface() {
    let mut harness = bench(&[], &[], false);
    let nut = item(&harness, "Nut").rect();
    harness.hover_at(nut.center());
    harness.run();
    let p = Theme::default().palette(harness.ctx.theme());
    assert!(rects(&harness).iter().any(|rect| rect.fill == p.hover && rect.rect == nut));
}
