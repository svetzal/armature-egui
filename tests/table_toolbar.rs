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
