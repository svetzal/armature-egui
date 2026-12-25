//! The multi-select list box, Armature's `select` with `multiple`, observed
//! through the accessibility tree.

#[path = "support/keys.rs"]
mod keys;
#[path = "support/rings.rs"]
mod rings;
mod support;

use armature_egui::atoms::{self, ButtonVariant, MultiSelect, label};
use armature_egui::foundations::{self, Theme};
use armature_egui::molecules::MultiSelectField;
use egui::accesskit::Invalid;
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use keys::press_with as press;
use support::harness;

const TREES: [&str; 6] = ["Alder", "Birch", "Cedar", "Douglas fir", "Elm", "Fir"];

/// A list box of the trees between two buttons. The state is the choices
/// and how many frames reported a change.
#[derive(Default)]
struct Bench {
    chosen: [bool; 6],
    changes: usize,
    disabled: bool,
    invalid: bool,
}

fn draw(ui: &mut egui::Ui, bench: &mut Bench) {
    atoms::button(ui, "Before", ButtonVariant::Secondary);
    ui.add_enabled_ui(!bench.disabled, |ui| {
        let shown = label(ui, "Trees");
        let list = MultiSelect::new("trees", &TREES, &mut bench.chosen)
            .labelled_by(shown.id)
            .invalid(bench.invalid);
        if ui.add(list).changed() {
            bench.changes += 1;
        }
    });
    atoms::button(ui, "After", ButtonVariant::Secondary);
}

fn bench_harness(bench: Bench) -> Harness<'static, Bench> {
    harness().build_ui_state(draw, bench)
}

fn chosen(names: &[&str]) -> [bool; 6] {
    TREES.map(|tree| names.contains(&tree))
}

/// Tab from "Before" into the list box.
fn tab_in(harness: &mut Harness<'_, Bench>) {
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(harness, Key::Tab);
}

/// The words of the list box's active descendant, the option with the
/// focus while the list box has it.
fn active(harness: &Harness<'_, Bench>) -> Option<String> {
    let list = harness.get_by_role_and_label(Role::ListBox, "Trees");
    list.accesskit_node().active_descendant().and_then(|option| option.label())
}

/// Whether the list box has the focus. Assistive technology reports the
/// focus on its active descendant.
fn list_focused(harness: &Harness<'_, Bench>) -> bool {
    harness.query_all_by_role(Role::ListBoxOption).any(|option| option.is_focused())
}

#[test]
fn a_multi_select_is_a_named_multiselectable_list_box_of_options_that_say_if_chosen() {
    let harness = bench_harness(Bench {
        chosen: chosen(&["Birch", "Elm"]),
        ..Bench::default()
    });
    let list = harness.get_by_role_and_label(Role::ListBox, "Trees");
    assert!(list.accesskit_node().is_multiselectable());
    let options: Vec<(String, Option<bool>)> = harness
        .query_all_by_role(Role::ListBoxOption)
        .map(|option| {
            let node = option.accesskit_node();
            (node.label().unwrap_or_default(), node.is_selected())
        })
        .collect();
    let expected: Vec<(String, Option<bool>)> = TREES
        .iter()
        .map(|tree| ((*tree).to_owned(), Some(matches!(*tree, "Birch" | "Elm"))))
        .collect();
    assert_eq!(options, expected);
    for option in harness.query_all_by_role(Role::ListBoxOption) {
        let mut ancestor = option.accesskit_node().parent();
        while let Some(node) = ancestor.filter(|node| node.role() != Role::ListBox) {
            ancestor = node.parent();
        }
        assert!(ancestor.is_some(), "an option sits in the list box");
    }
}

#[test]
fn the_list_box_is_one_tab_stop_entered_on_the_first_chosen_option() {
    let mut harness = bench_harness(Bench {
        chosen: chosen(&["Cedar", "Elm"]),
        ..Bench::default()
    });
    tab_in(&mut harness);
    assert!(list_focused(&harness));
    assert_eq!(active(&harness).as_deref(), Some("Cedar"));
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert!(harness.get_by_label("After").is_focused(), "one Tab stop");
}

#[test]
fn with_nothing_chosen_the_focus_enters_on_the_first_option() {
    let mut harness = bench_harness(Bench::default());
    tab_in(&mut harness);
    assert_eq!(active(&harness).as_deref(), Some("Alder"));
}

#[test]
fn up_down_home_and_end_move_the_focus_without_choosing_or_wrapping() {
    let mut harness = bench_harness(Bench::default());
    tab_in(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::ArrowUp);
    assert_eq!(active(&harness).as_deref(), Some("Alder"), "no wrap at the top");
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(active(&harness).as_deref(), Some("Cedar"));
    press(&mut harness, Modifiers::NONE, Key::End);
    assert_eq!(active(&harness).as_deref(), Some("Fir"));
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(active(&harness).as_deref(), Some("Fir"), "no wrap at the bottom");
    press(&mut harness, Modifiers::NONE, Key::Home);
    assert_eq!(active(&harness).as_deref(), Some("Alder"));
    assert!(list_focused(&harness));
    assert_eq!(harness.state().chosen, [false; 6]);
    assert_eq!(harness.state().changes, 0);
}

#[test]
fn space_chooses_and_unchooses_the_focused_option() {
    let mut harness = bench_harness(Bench::default());
    tab_in(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::ArrowDown);
    press(&mut harness, Modifiers::NONE, Key::Space);
    assert_eq!(harness.state().chosen, chosen(&["Birch"]));
    let birch = harness.get_by_role_and_label(Role::ListBoxOption, "Birch");
    assert_eq!(birch.accesskit_node().is_selected(), Some(true));
    press(&mut harness, Modifiers::NONE, Key::Space);
    assert_eq!(harness.state().chosen, [false; 6]);
    assert_eq!(harness.state().changes, 2);
}

#[test]
fn shift_with_an_arrow_moves_and_chooses_the_option_it_lands_on() {
    let mut harness = bench_harness(Bench::default());
    tab_in(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::Space);
    press(&mut harness, Modifiers::SHIFT, Key::ArrowDown);
    press(&mut harness, Modifiers::SHIFT, Key::ArrowDown);
    assert_eq!(harness.state().chosen, chosen(&["Alder", "Birch", "Cedar"]));
    assert_eq!(active(&harness).as_deref(), Some("Cedar"));
    press(&mut harness, Modifiers::SHIFT, Key::ArrowUp);
    assert_eq!(harness.state().chosen, chosen(&["Alder", "Cedar"]), "Birch unchosen");
    press(&mut harness, Modifiers::NONE, Key::Home);
    press(&mut harness, Modifiers::SHIFT, Key::ArrowUp);
    assert_eq!(harness.state().chosen, chosen(&["Alder", "Cedar"]), "no move, no change");
}

#[test]
fn a_click_on_an_option_chooses_or_unchooses_it_and_focuses_the_list_box() {
    let mut harness = bench_harness(Bench {
        chosen: chosen(&["Alder"]),
        ..Bench::default()
    });
    harness.get_by_role_and_label(Role::ListBoxOption, "Cedar").click();
    harness.run();
    assert_eq!(harness.state().chosen, chosen(&["Alder", "Cedar"]));
    assert!(list_focused(&harness));
    assert_eq!(active(&harness).as_deref(), Some("Cedar"));
    harness.get_by_role_and_label(Role::ListBoxOption, "Alder").click();
    harness.run();
    assert_eq!(harness.state().chosen, chosen(&["Cedar"]));
    assert_eq!(active(&harness).as_deref(), Some("Alder"));
}

#[test]
fn it_shows_four_options_and_scrolls_the_focused_one_into_view() {
    let mut harness = bench_harness(Bench::default());
    let list = harness.get_by_role_and_label(Role::ListBox, "Trees").rect();
    let alder = harness.get_by_role_and_label(Role::ListBoxOption, "Alder").rect();
    assert!(
        (list.height() - alder.height() * 4.0 - 8.0).abs() < 1.0,
        "four rows and the 4-point inset: {} for rows of {}",
        list.height(),
        alder.height()
    );
    tab_in(&mut harness);
    press(&mut harness, Modifiers::NONE, Key::End);
    let list = harness.get_by_role_and_label(Role::ListBox, "Trees").rect();
    let fir = harness.get_by_role_and_label(Role::ListBoxOption, "Fir").rect();
    assert!(list.contains_rect(fir), "Fir scrolled into view: {fir:?} in {list:?}");
}

#[test]
fn rows_sets_how_many_options_show() {
    let harness = harness().build_ui_state(
        |ui, chosen: &mut [bool; 6]| {
            ui.add(MultiSelect::new("trees", &TREES, chosen).accessible_name("Trees").rows(2));
        },
        [false; 6],
    );
    let list = harness.get_by_role_and_label(Role::ListBox, "Trees").rect();
    let alder = harness.get_by_role_and_label(Role::ListBoxOption, "Alder").rect();
    assert!((list.height() - alder.height() * 2.0 - 8.0).abs() < 1.0);
}

#[test]
fn an_invalid_list_box_says_so() {
    let harness = bench_harness(Bench {
        invalid: true,
        ..Bench::default()
    });
    let list = harness.get_by_role_and_label(Role::ListBox, "Trees");
    assert_eq!(list.accesskit_node().data().invalid(), Some(Invalid::True));
}

#[test]
fn a_disabled_list_box_is_no_tab_stop_and_ignores_clicks() {
    let mut harness = bench_harness(Bench {
        disabled: true,
        ..Bench::default()
    });
    tab_in(&mut harness);
    assert!(harness.get_by_label("After").is_focused(), "Tab passes over it");
    harness.get_by_role_and_label(Role::ListBoxOption, "Birch").click();
    harness.run();
    assert_eq!(harness.state().chosen, [false; 6]);
    let birch = harness.get_by_role_and_label(Role::ListBoxOption, "Birch");
    assert!(birch.accesskit_node().is_disabled());
}

#[test]
fn a_multi_select_field_is_named_by_its_label_and_described_by_its_hint_and_error() {
    let mut harness = harness().build_ui_state(
        |ui, chosen: &mut [bool; 6]| {
            let error = (!chosen.contains(&true)).then_some("Choose at least one tree.");
            let field = MultiSelectField::new("trees", "Trees", &TREES, chosen)
                .rows(3)
                .hint("Choose any number.")
                .error(error);
            ui.add(field);
        },
        [false; 6],
    );
    let list = harness.get_by_role_and_label(Role::ListBox, "Trees");
    let node = list.accesskit_node();
    assert_eq!(
        node.description().as_deref(),
        Some("Choose any number. Choose at least one tree.")
    );
    assert_eq!(node.data().invalid(), Some(Invalid::True));
    let alder = harness.get_by_role_and_label(Role::ListBoxOption, "Alder").rect();
    assert!((list.rect().height() - alder.height() * 3.0 - 8.0).abs() < 1.0, "three rows");
    harness.get_by_role_and_label(Role::ListBoxOption, "Cedar").click();
    harness.run();
    assert_eq!(*harness.state(), chosen(&["Cedar"]));
    let list = harness.get_by_role_and_label(Role::ListBox, "Trees");
    assert_eq!(list.accesskit_node().data().invalid(), None);
    assert!(harness.query_by_label("Choose at least one tree.").is_none());
}

#[test]
fn the_focused_option_has_its_ring_inside_its_edges() {
    let mut harness = bench_harness(Bench::default());
    tab_in(&mut harness);
    keys::press(&mut harness, Key::ArrowDown);
    let p = Theme::default().palette(harness.ctx.theme());
    let option = harness.get_by_role_and_label(Role::ListBoxOption, "Birch").rect();
    let radius = foundations::RADIUS_SMALL;
    rings::assert_ring(&harness, p.focus, option, radius, egui::StrokeKind::Inside);
}
