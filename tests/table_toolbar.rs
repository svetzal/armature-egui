//! The table toolbar on its own: search, count and actions, observed through
//! the accessibility tree.

mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::molecules::{TableToolbar, TableToolbarIntent};
use egui::Role;
use egui::accesskit::Live;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// The query, the total, and what the toolbar reported.
struct Bench {
    query: String,
    total: usize,
    intents: Vec<TableToolbarIntent>,
    exported: usize,
}

fn toolbar(query: &str) -> Harness<'static, Bench> {
    harness().build_ui_state(
        |ui, bench: &mut Bench| {
            let shown = TableToolbar::new("trees").show_with_actions(
                ui,
                &bench.query,
                bench.total,
                Some(|ui: &mut egui::Ui| {
                    if atoms::button(ui, "Export", ButtonVariant::Secondary).clicked() {
                        bench.exported += 1;
                    }
                }),
            );
            if let Some(intent) = shown.intent {
                match &intent {
                    TableToolbarIntent::QueryChanged(text) => bench.query.clone_from(text),
                    TableToolbarIntent::Clear => bench.query.clear(),
                }
                bench.intents.push(intent);
            }
        },
        Bench {
            query: query.to_owned(),
            total: 1_234,
            intents: vec![],
            exported: 0,
        },
    )
}

#[test]
fn the_search_is_named_and_the_count_is_a_polite_grouped_status() {
    let harness = toolbar("");
    harness.get_by_role_and_label(Role::TextInput, "Search records");
    let count = harness.get_by_role_and_label(Role::Status, "1,234 results");
    assert_eq!(count.accesskit_node().live(), Live::Polite);
    assert!(count.accesskit_node().is_live_atomic());
    assert!(harness.query_by_role_and_label(Role::Button, "Clear search").is_none());
}

#[test]
fn typing_reports_the_new_query() {
    let mut harness = toolbar("");
    let field = harness.get_by_role_and_label(Role::TextInput, "Search records");
    field.focus();
    field.type_text("bir");
    harness.run();
    assert_eq!(harness.state().query, "bir");
    assert!(matches!(
        harness.state().intents.last(),
        Some(TableToolbarIntent::QueryChanged(_))
    ));
}

#[test]
fn the_clear_button_shows_with_a_query_and_clearing_returns_the_focus_to_the_search() {
    let mut harness = toolbar("bir");
    harness.get_by_role_and_label(Role::Button, "Clear search").click();
    harness.run();
    assert_eq!(harness.state().intents, vec![TableToolbarIntent::Clear]);
    assert_eq!(harness.state().query, "");
    assert!(harness.query_by_role_and_label(Role::Button, "Clear search").is_none());
    assert!(harness.get_by_role_and_label(Role::TextInput, "Search records").is_focused());
}

#[test]
fn the_actions_sit_after_the_count_and_act() {
    let mut harness = toolbar("");
    let count = harness.get_by_role_and_label(Role::Status, "1,234 results").rect();
    let export = harness.get_by_role_and_label(Role::Button, "Export");
    assert!(export.rect().left() > count.right());
    export.click();
    harness.run();
    assert_eq!(harness.state().exported, 1);
}

#[test]
fn the_words_follow_their_translation() {
    let harness = harness().build_ui(|ui| {
        let _ = TableToolbar::new("arbres")
            .search_label("Chercher")
            .clear_label("Effacer")
            .count_label(|total| format!("{total} résultats"))
            .show(ui, "bou", 3);
    });
    harness.get_by_role_and_label(Role::TextInput, "Chercher");
    harness.get_by_role_and_label(Role::Button, "Effacer");
    harness.get_by_role_and_label(Role::Status, "3 résultats");
}

#[derive(Default)]
struct Search {
    query: String,
    edits: Vec<TableToolbarIntent>,
}
fn delayed() -> Harness<'static, Search> {
    harness().with_step_dt(0.025).build_ui_state(
        |ui, state: &mut Search| {
            let result = TableToolbar::new("trees")
                .search_label("Find a tree")
                .search_debounce(std::time::Duration::from_millis(250))
                .search_placeholder("Name or group")
                .search_maxlength(5)
                .show(ui, &state.query, 2);
            if let Some(intent) = result.intent {
                match &intent {
                    TableToolbarIntent::QueryChanged(text) => state.query.clone_from(text),
                    TableToolbarIntent::Clear => state.query.clear(),
                }
                state.edits.push(intent);
            }
        },
        Search::default(),
    )
}

#[test]
fn a_hint_does_not_replace_the_search_name() {
    let h = delayed();
    let input = h.get_by_role_and_label(Role::TextInput, "Find a tree");
    assert_eq!(input.accesskit_node().placeholder(), Some("Name or group"));
}

#[test]
fn only_the_final_edit_is_reported_after_typing_pauses() {
    let mut h = delayed();
    let input = h.get_by_role(Role::TextInput);
    input.focus();
    input.type_text("Bi");
    h.run_steps(6);
    assert_eq!(h.state().edits, []);
    h.get_by_role(Role::TextInput).type_text("rch");
    h.run_steps(7);
    assert_eq!(h.state().edits, []);
    assert_eq!(
        h.get_by_role(Role::TextInput).accesskit_node().value().as_deref(),
        Some("Birch")
    );
    h.run_steps(12);
    assert_eq!(h.state().edits, [TableToolbarIntent::QueryChanged("Birch".into())]);
}

#[test]
fn clearing_cancels_a_pending_edit() {
    let mut h = delayed();
    let input = h.get_by_role(Role::TextInput);
    input.focus();
    input.type_text("Ash");
    h.run_steps(3);
    h.get_by_label("Clear search").click();
    h.run_steps(16);
    assert_eq!(h.state().edits, [TableToolbarIntent::Clear]);
    assert!(h.get_by_role(Role::TextInput).is_focused());
}

#[test]
fn a_replaced_query_supersedes_a_pending_edit() {
    let mut h = delayed();
    let input = h.get_by_role(Role::TextInput);
    input.focus();
    input.type_text("Ash");
    h.run_steps(3);
    h.state_mut().query = "Elm".to_owned();
    h.run_steps(16);
    assert_eq!(h.state().edits, []);
    assert_eq!(h.get_by_role(Role::TextInput).accesskit_node().value().as_deref(), Some("Elm"));
}

#[test]
fn enter_submits_the_limited_text_immediately() {
    let mut h = delayed();
    let input = h.get_by_role(Role::TextInput);
    input.focus();
    input.type_text("Cedarwood");
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    assert_eq!(h.state().edits, [TableToolbarIntent::QueryChanged("Cedar".into())]);
}

#[test]
fn a_paste_stops_at_the_browser_length_limit_without_splitting_a_character() {
    let mut h = delayed();
    let input = h.get_by_role(Role::TextInput);
    input.focus();
    h.run_steps(2);
    h.input_mut().events.push(egui::Event::Paste("Tree🌲C".to_owned()));
    h.run_steps(15);
    assert_eq!(h.state().query, "Tree");
    h.key_press(egui::Key::Backspace);
    h.run_steps(15);
    assert_eq!(h.state().query, "Tre");
}

#[test]
fn the_keyboard_clear_button_cancels_a_pending_edit() {
    let mut h = delayed();
    let input = h.get_by_role(Role::TextInput);
    input.focus();
    input.type_text("Oak");
    h.run_steps(3);
    h.key_press(egui::Key::Tab);
    h.run_steps(2);
    assert!(h.get_by_label("Clear search").is_focused());
    h.key_press(egui::Key::Space);
    h.run_steps(16);
    assert_eq!(h.state().edits, [TableToolbarIntent::Clear]);
    assert!(h.get_by_role(Role::TextInput).is_focused());
}
