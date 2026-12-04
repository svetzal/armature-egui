//! The searchable list with details, driven as a person would drive it.

mod support;

use armature_egui::templates::{ListInspector, ListInspectorIntent, ListItem};
use egui::accesskit::Toggled;
use egui::{Role, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

const RECORDS: [(u32, &str, &str); 4] = [
    (1, "Alder", "Wet ground"),
    (2, "Birch", "Pioneer species"),
    (3, "Cedar", "Evergreen"),
    (4, "Douglas fir", "Evergreen"),
];

/// An application that owns its records, query and selection.
struct App {
    records: Vec<(u32, &'static str, &'static str)>,
    query: String,
    selected: Option<u32>,
}

impl App {
    fn new(records: &[(u32, &'static str, &'static str)]) -> Self {
        Self {
            records: records.to_vec(),
            query: String::new(),
            selected: None,
        }
    }

    fn draw(&mut self, ui: &mut Ui) {
        let needle = self.query.to_lowercase();
        let items: Vec<_> = self
            .records
            .iter()
            .filter(|(_, name, _)| name.to_lowercase().contains(&needle))
            .map(|&(key, label, secondary)| ListItem {
                key,
                label,
                secondary: Some(secondary),
            })
            .collect();
        let selected = self.records.iter().find(|(key, ..)| Some(*key) == self.selected);
        let intent = ListInspector::new("trees", "Tree details").show(
            ui,
            &self.query,
            &items,
            self.selected.as_ref(),
            |ui| match selected {
                Some((_, name, _)) => {
                    ui.label(format!("Selected: {name}"));
                }
                None => {
                    ui.label("Select a tree to see its details.");
                }
            },
        );
        match intent {
            Some(ListInspectorIntent::QueryChanged(query)) => self.query = query,
            Some(ListInspectorIntent::Selected(key)) => self.selected = Some(key),
            Some(ListInspectorIntent::ClearSearch) => self.query.clear(),
            None => {}
        }
    }
}

fn window(app: App) -> Harness<'static, App> {
    let mut harness = harness().build_ui_state(|ui, app: &mut App| app.draw(ui), app);
    harness.run();
    harness
}

fn search(harness: &mut Harness<'static, App>, text: &str) {
    let field = harness.get_by_role_and_label(Role::TextInput, "Search records");
    field.focus();
    field.type_text(text);
    harness.run();
}

#[test]
fn search_field_has_an_accessible_name() {
    let harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::TextInput, "Search records");
}

#[test]
fn typing_in_the_search_field_reports_the_new_query() {
    let mut harness = window(App::new(&RECORDS));
    search(&mut harness, "ce");
    assert_eq!(harness.state().query, "ce");
    harness.get_by_role_and_label(Role::Button, "Cedar");
    assert!(harness.query_by_label("Alder").is_none());
}

#[test]
fn zero_matches_show_the_empty_state_and_its_action_clears_the_query() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::Button, "Birch").click();
    harness.run();
    search(&mut harness, "zzz");
    harness.get_by_label("No matching records");
    harness.get_by_label("No records match “zzz”.");
    assert!(harness.query_by_role_and_label(Role::Heading, "No matching records").is_none());
    harness.get_by_role_and_label(Role::Button, "Clear search").click();
    harness.run();
    assert_eq!(harness.state().query, "");
    assert_eq!(harness.state().selected, Some(2), "clearing leaves the selection");
    assert!(harness.query_by_label("No matching records").is_none());
    harness.get_by_role_and_label(Role::Button, "Alder");
}

#[test]
fn after_clearing_the_search_field_has_the_focus() {
    let mut harness = window(App::new(&RECORDS));
    search(&mut harness, "zzz");
    let clear = harness.get_by_role_and_label(Role::Button, "Clear search");
    clear.focus();
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Clear search").click();
    harness.run();
    let field = harness.get_by_role_and_label(Role::TextInput, "Search records");
    assert!(field.is_focused());
}

#[test]
fn selection_survives_a_redraw() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::Button, "Birch").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().selected, Some(2));
    let birch = harness.get_by_role_and_label(Role::Button, "Birch");
    assert_eq!(birch.accesskit_node().toggled(), Some(Toggled::True));
    harness.get_by_label("Selected: Birch");
}

#[test]
fn selection_survives_a_search_that_hides_and_shows_the_record() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::Button, "Birch").click();
    harness.run();
    search(&mut harness, "ce");
    assert!(harness.query_by_label("Birch").is_none());
    harness.get_by_label("Selected: Birch");
    harness.get_by_role_and_label(Role::TextInput, "Search records").focus();
    harness.run();
    harness.key_press(egui::Key::Backspace);
    harness.key_press(egui::Key::Backspace);
    harness.run();
    let birch = harness.get_by_role_and_label(Role::Button, "Birch");
    assert_eq!(birch.accesskit_node().toggled(), Some(Toggled::True));
}

#[test]
fn details_region_is_headed_by_the_inspector_title() {
    let harness = window(App::new(&RECORDS));
    let heading = harness.get_by_role_and_label(Role::Heading, "Tree details");
    assert_eq!(heading.accesskit_node().level(), Some(2));
    harness.get_by_label("Select a tree to see its details.");
}

#[test]
fn no_records_and_no_query_show_plain_words_without_an_empty_state() {
    let harness = window(App::new(&[]));
    harness.get_by_label("No records to display.");
    assert!(harness.query_by_label("No matching records").is_none());
    assert!(harness.query_by_label("Clear search").is_none());
}

#[test]
fn details_sit_beside_the_list_when_wide_and_below_it_when_narrow() {
    let wide = window(App::new(&RECORDS));
    let list = wide.get_by_role_and_label(Role::TextInput, "Search records").rect();
    let details = wide.get_by_role_and_label(Role::Heading, "Tree details").rect();
    assert!(details.left() > list.right(), "{details:?} beside {list:?}");

    let mut narrow = harness()
        .with_size(egui::vec2(360.0, 600.0))
        .build_ui_state(|ui, app: &mut App| app.draw(ui), App::new(&RECORDS));
    narrow.run();
    let list = narrow.get_by_role_and_label(Role::Button, "Douglas fir").rect();
    let details = narrow.get_by_role_and_label(Role::Heading, "Tree details").rect();
    assert!(details.top() > list.bottom(), "{details:?} below {list:?}");
}

/// An application that words the template in French.
struct Translated {
    query: String,
    records: Vec<ListItem<'static, u32>>,
}

impl Translated {
    fn draw(&mut self, ui: &mut Ui) {
        let items: Vec<_> = self
            .records
            .iter()
            .copied()
            .filter(|item| item.label.contains(&self.query))
            .collect();
        let intent = ListInspector::new("arbres", "Détails de l'arbre")
            .search_label("Rechercher")
            .clear_label("Effacer la recherche")
            .empty_label("Aucun arbre à afficher.")
            .no_results_title("Aucun résultat")
            .no_results_label(|query| format!("Aucun arbre ne correspond à « {query} »."))
            .show(ui, &self.query, &items, None, |_| {});
        match intent {
            Some(ListInspectorIntent::QueryChanged(query)) => self.query = query,
            Some(ListInspectorIntent::ClearSearch) => self.query.clear(),
            _ => {}
        }
    }
}

#[test]
fn every_word_the_template_shows_can_be_replaced() {
    let mut harness = harness().build_ui_state(
        |ui, app: &mut Translated| app.draw(ui),
        Translated {
            query: String::new(),
            records: vec![],
        },
    );
    harness.run();
    harness.get_by_label("Aucun arbre à afficher.");
    harness.get_by_role_and_label(Role::Heading, "Détails de l'arbre");

    harness.state_mut().records = vec![ListItem {
        key: 1,
        label: "Érable",
        secondary: None,
    }];
    let field = harness.get_by_role_and_label(Role::TextInput, "Rechercher");
    field.focus();
    field.type_text("zz");
    harness.run();
    harness.get_by_label("Aucun résultat");
    harness.get_by_label("Aucun arbre ne correspond à « zz ».");
    harness.get_by_role_and_label(Role::Button, "Effacer la recherche").click();
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Érable");
}
