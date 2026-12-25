//! The searchable list with details, driven as a person would drive it.

#[path = "support/keys.rs"]
mod keys;
#[path = "support/rings.rs"]
mod rings;
mod support;

use armature_egui::foundations::Theme;
use armature_egui::templates::{ListInspector, ListInspectorIntent, ListItem};
use egui::{Key, Modifiers, Role, Ui};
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
        let status = selected.map(|(_, name, _)| format!("{name} selected."));
        let mut inspector = ListInspector::new("trees", "Trees").inspector_title("Tree details");
        if let Some(status) = &status {
            inspector = inspector.selection_label(status);
        }
        let intent =
            inspector.show(ui, &self.query, &items, self.selected.as_ref(), |ui| match selected {
                Some((_, name, _)) => {
                    ui.label(format!("Selected: {name}"));
                }
                None => {
                    ui.label("Select a tree to see its details.");
                }
            });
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

/// The empty state's "Clear search" button, below the search's own.
fn empty_state_clear<'h>(harness: &'h Harness<'static, App>) -> egui_kittest::Node<'h> {
    harness
        .get_all_by_role_and_label(Role::Button, "Clear search")
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("an empty-state clear button")
}

fn focused_row(harness: &Harness<'static, App>) -> Option<String> {
    RECORDS
        .iter()
        .map(|(_, name, _)| *name)
        .find(|name| harness.get_by_role_and_label(Role::ListBoxOption, name).is_focused())
        .map(str::to_owned)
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
    harness.get_by_role_and_label(Role::ListBoxOption, "Cedar");
    assert!(harness.query_by_label("Alder").is_none());
}

#[test]
fn zero_matches_show_the_empty_state_and_its_action_clears_the_query() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Birch").click();
    harness.run();
    search(&mut harness, "zzz");
    harness.get_by_label("No matching records");
    harness.get_by_label("No records match “zzz”.");
    assert!(harness.query_by_role_and_label(Role::Heading, "No matching records").is_none());
    empty_state_clear(&harness).click();
    harness.run();
    assert_eq!(harness.state().query, "");
    assert_eq!(harness.state().selected, Some(2), "clearing leaves the selection");
    assert!(harness.query_by_label("No matching records").is_none());
    harness.get_by_role_and_label(Role::ListBoxOption, "Alder");
}

#[test]
fn after_clearing_the_search_field_has_the_focus() {
    let mut harness = window(App::new(&RECORDS));
    search(&mut harness, "zzz");
    empty_state_clear(&harness).focus();
    harness.run();
    empty_state_clear(&harness).click();
    harness.run();
    let field = harness.get_by_role_and_label(Role::TextInput, "Search records");
    assert!(field.is_focused());
}

#[test]
fn the_search_clear_button_shows_only_with_a_query_and_returns_the_focus() {
    let mut harness = window(App::new(&RECORDS));
    assert!(harness.query_by_role_and_label(Role::Button, "Clear search").is_none());
    search(&mut harness, "ce");
    let clear = harness.get_by_role_and_label(Role::Button, "Clear search");
    let field = harness.get_by_role_and_label(Role::TextInput, "Search records").rect();
    assert!(field.contains_rect(clear.rect()), "{:?} inside {field:?}", clear.rect());
    clear.click();
    harness.run();
    assert_eq!(harness.state().query, "");
    assert!(harness.get_by_role_and_label(Role::TextInput, "Search records").is_focused());
    assert!(harness.query_by_role_and_label(Role::Button, "Clear search").is_none());
}

#[test]
fn the_result_count_is_a_status_beside_the_search() {
    let mut harness = window(App::new(&RECORDS));
    let count = harness.get_by_role_and_label(Role::Status, "4 results");
    let field = harness.get_by_role_and_label(Role::TextInput, "Search records").rect();
    assert!(count.rect().left() > field.right());
    search(&mut harness, "ce");
    harness.get_by_role_and_label(Role::Status, "1 results");
}

#[test]
fn the_selection_status_names_the_selected_record() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::Status, "No record selected.");
    harness.get_by_role_and_label(Role::ListBoxOption, "Birch").click();
    harness.run();
    harness.get_by_role_and_label(Role::Status, "Birch selected.");
}

#[test]
fn rows_are_a_single_tab_stop_that_lands_on_the_first_row() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::TextInput, "Search records").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert_eq!(focused_row(&harness).as_deref(), Some("Alder"));
    assert_eq!(harness.state().selected, None, "Tab focuses without selecting");
    keys::press(&mut harness, Key::Tab);
    assert_eq!(focused_row(&harness), None, "a second Tab leaves the list");
}

#[test]
fn tab_lands_on_the_selected_row_and_shift_tab_leaves_the_list() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Cedar").click();
    harness.run();
    harness.get_by_role_and_label(Role::TextInput, "Search records").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert_eq!(focused_row(&harness).as_deref(), Some("Cedar"));
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::TextInput, "Search records").is_focused());
}

#[test]
fn arrows_move_the_focus_and_the_selection_follows() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Alder").click();
    harness.run();
    keys::press(&mut harness, Key::ArrowDown);
    assert_eq!(focused_row(&harness).as_deref(), Some("Birch"));
    assert_eq!(harness.state().selected, Some(2));
    harness.get_by_label("Selected: Birch");
    keys::press(&mut harness, Key::ArrowDown);
    keys::press(&mut harness, Key::ArrowUp);
    assert_eq!(focused_row(&harness).as_deref(), Some("Birch"));
    assert_eq!(harness.state().selected, Some(2));
}

#[test]
fn home_and_end_go_to_the_first_and_last_rows() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Birch").click();
    harness.run();
    keys::press(&mut harness, Key::End);
    assert_eq!(focused_row(&harness).as_deref(), Some("Douglas fir"));
    assert_eq!(harness.state().selected, Some(4));
    keys::press(&mut harness, Key::Home);
    assert_eq!(focused_row(&harness).as_deref(), Some("Alder"));
    assert_eq!(harness.state().selected, Some(1));
}

#[test]
fn arrows_stop_at_the_ends_without_wrapping() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Douglas fir").click();
    harness.run();
    keys::press(&mut harness, Key::ArrowDown);
    assert_eq!(focused_row(&harness).as_deref(), Some("Douglas fir"));
    keys::press(&mut harness, Key::Home);
    keys::press(&mut harness, Key::ArrowUp);
    assert_eq!(focused_row(&harness).as_deref(), Some("Alder"));
    assert_eq!(harness.state().selected, Some(1));
}

#[test]
fn enter_and_space_select_the_focused_row() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::TextInput, "Search records").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    keys::press(&mut harness, Key::Space);
    assert_eq!(harness.state().selected, Some(1));
}

#[test]
fn the_focused_row_keeps_the_focus_across_redraws() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Alder").click();
    harness.run();
    harness.key_press(Key::ArrowDown);
    for _ in 0..3 {
        harness.run();
    }
    assert_eq!(focused_row(&harness).as_deref(), Some("Birch"));
}

#[test]
fn rows_are_options_of_a_named_single_select_list() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBox, "Trees");
    harness.get_by_role_and_label(Role::ListBoxOption, "Birch").click();
    harness.run();
    let birch = harness.get_by_role_and_label(Role::ListBoxOption, "Birch");
    assert_eq!(birch.accesskit_node().is_selected(), Some(true));
    assert_eq!(birch.accesskit_node().description().as_deref(), Some("Pioneer species"));
    let alder = harness.get_by_role_and_label(Role::ListBoxOption, "Alder");
    assert_eq!(alder.accesskit_node().is_selected(), Some(false));
    let list = harness.get_by_role_and_label(Role::ListBox, "Trees");
    assert_eq!(list.query_all_by_role(Role::ListBoxOption).count(), RECORDS.len());
}

#[test]
fn rapid_presses_end_with_focus_and_selection_on_the_same_row() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Alder").click();
    harness.run();
    // Three presses in one frame.
    for _ in 0..3 {
        harness.input_mut().events.push(egui::Event::Key {
            key: Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
    harness.step();
    harness.run();
    assert_eq!(focused_row(&harness).as_deref(), Some("Douglas fir"));
    assert_eq!(harness.state().selected, Some(4));
    // Then one press in each of several consecutive frames.
    for _ in 0..2 {
        harness.key_press(Key::ArrowUp);
    }
    harness.run();
    assert_eq!(focused_row(&harness).as_deref(), Some("Birch"));
    assert_eq!(harness.state().selected, Some(2));
}

#[test]
fn rows_grow_from_the_minimum_height_with_their_lines() {
    let harness = window(App::new(&RECORDS));
    let row = harness.get_by_role_and_label(Role::ListBoxOption, "Alder").rect();
    assert!((row.height() - 61.0).abs() < 0.5, "two-line row is {}", row.height());
}

#[test]
fn selection_survives_a_redraw() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Birch").click();
    harness.run();
    harness.run();
    assert_eq!(harness.state().selected, Some(2));
    let birch = harness.get_by_role_and_label(Role::ListBoxOption, "Birch");
    assert_eq!(birch.accesskit_node().is_selected(), Some(true));
    harness.get_by_label("Selected: Birch");
}

#[test]
fn selection_survives_a_search_that_hides_and_shows_the_record() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Birch").click();
    harness.run();
    search(&mut harness, "ce");
    assert!(harness.query_by_label("Birch").is_none());
    harness.get_by_label("Selected: Birch");
    harness.get_by_role_and_label(Role::TextInput, "Search records").focus();
    harness.run();
    harness.key_press(egui::Key::Backspace);
    harness.key_press(egui::Key::Backspace);
    harness.run();
    let birch = harness.get_by_role_and_label(Role::ListBoxOption, "Birch");
    assert_eq!(birch.accesskit_node().is_selected(), Some(true));
}

/// The template with every word left at Armature's default.
fn defaults(ui: &mut Ui, query: &mut String) {
    let items = [ListItem {
        key: 1,
        label: "Alder",
        secondary: None,
    }];
    let shown: Vec<_> = items
        .iter()
        .copied()
        .filter(|item| item.label.contains(query.as_str()))
        .collect();
    if let Some(ListInspectorIntent::QueryChanged(text)) =
        ListInspector::new("defaults", "Records").show(ui, query, &shown, None, |_| {})
    {
        *query = text;
    }
}

#[test]
fn default_words_are_armatures() {
    let mut harness = harness().build_ui_state(defaults, String::new());
    harness.run();
    harness.get_by_role_and_label(Role::Heading, "Record details");
    harness.get_by_role_and_label(Role::Status, "No record selected.");
    harness.get_by_role_and_label(Role::Status, "1 results");
    let field = harness.get_by_role_and_label(Role::TextInput, "Search records");
    field.focus();
    field.type_text("zz");
    harness.run();
    harness.get_by_label("No matching records");
    harness.get_by_label("No records match “zz”.");
    assert_eq!(harness.get_all_by_role_and_label(Role::Button, "Clear search").count(), 2);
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
    let list = narrow.get_by_role_and_label(Role::ListBoxOption, "Douglas fir").rect();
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
        let intent = ListInspector::new("arbres", "Arbres")
            .inspector_title("Détails de l'arbre")
            .selection_label("Aucun arbre sélectionné.")
            .count_label(|total| format!("{total} arbres"))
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
    harness.get_by_role_and_label(Role::Status, "Aucun arbre sélectionné.");
    harness.get_by_role_and_label(Role::Status, "0 arbres");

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
    harness
        .get_all_by_role_and_label(Role::Button, "Effacer la recherche")
        .max_by(|a, b| a.rect().top().total_cmp(&b.rect().top()))
        .expect("an empty-state clear button")
        .click();
    harness.run();
    harness.get_by_role_and_label(Role::ListBoxOption, "Érable");
}

/// A list inspector of three trees whose details hold an "Edit" button, with
/// the inspector title `title` and, when given, the skip link's words.
fn with_details(title: &'static str, skip: Option<&'static str>) -> Harness<'static> {
    harness().build_ui(move |ui| {
        let items: Vec<_> = RECORDS
            .iter()
            .map(|&(key, label, _)| ListItem {
                key,
                label,
                secondary: None,
            })
            .collect();
        let mut inspector = ListInspector::new("trees", "Trees").inspector_title(title);
        if let Some(words) = skip {
            inspector = inspector.skip_label(words);
        }
        let _ = inspector.show(ui, "", &items, None, |ui| {
            let _ = armature_egui::atoms::button(
                ui,
                "Edit",
                armature_egui::atoms::ButtonVariant::Secondary,
            );
        });
    })
}

#[test]
fn the_skip_link_comes_first_and_moves_the_focus_to_the_details_region() {
    let mut harness = with_details("Record details", None);
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::Link, "Skip to Record details").is_focused());
    keys::press(&mut harness, Key::Enter);
    let region = harness.get_by_role(Role::Complementary);
    assert!(region.is_focused(), "the details region takes the focus");
    let heading = harness.get_by_role_and_label(Role::Heading, "Record details");
    let names: Vec<_> = region.accesskit_node().labelled_by().map(|node| node.id()).collect();
    assert_eq!(names, [heading.accesskit_node().id()], "named by its heading");
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Edit").is_focused(), "Tab goes on into the details");
}

#[test]
fn the_details_region_is_no_tab_stop_of_its_own() {
    let mut harness = with_details("Record details", None);
    // The skip link, the search, the list, then the details' own control.
    for _ in 0..4 {
        keys::press(&mut harness, Key::Tab);
        assert!(!harness.get_by_role(Role::Complementary).is_focused());
    }
    assert!(harness.get_by_label("Edit").is_focused());
}

#[test]
fn the_skip_link_follows_the_inspector_title_or_takes_its_own_words() {
    let harness = with_details("Tree details", None);
    harness.get_by_role_and_label(Role::Link, "Skip to Tree details");
    let harness = with_details("Tree details", Some("Jump to the tree"));
    harness.get_by_role_and_label(Role::Link, "Jump to the tree");
}

#[test]
fn the_hidden_inspector_skip_link_takes_no_click() {
    let mut harness = with_details("Record details", None);
    harness.get_by_role_and_label(Role::Link, "Skip to Record details").click();
    harness.run();
    assert!(!harness.get_by_role(Role::Complementary).is_focused());
}

/// A list inspector `width` wide with an "Add tree" action in its toolbar.
fn with_action(width: f32) -> Harness<'static, usize> {
    harness().with_size(egui::vec2(width, 600.0)).build_ui_state(
        |ui, added: &mut usize| {
            let items: Vec<_> = RECORDS
                .iter()
                .map(|&(key, label, _)| ListItem {
                    key,
                    label,
                    secondary: None,
                })
                .collect();
            let _ = ListInspector::new("trees", "Trees")
                .actions(|ui| {
                    let add = armature_egui::atoms::button(
                        ui,
                        "Add tree",
                        armature_egui::atoms::ButtonVariant::Primary,
                    );
                    if add.clicked() {
                        *added += 1;
                    }
                })
                .show(ui, "", &items, None, |ui| {
                    ui.label("Nothing selected.");
                });
        },
        0,
    )
}

#[test]
fn toolbar_actions_sit_at_its_trailing_end_after_the_count() {
    let mut harness = with_action(900.0);
    let search = harness.get_by_role_and_label(Role::TextInput, "Search records").rect();
    let add = harness.get_by_role_and_label(Role::Button, "Add tree").rect();
    assert!((add.center().y - search.center().y).abs() < 1.0, "on the search's line");
    // The list's column ends where the 290-point details begin; the toolbar
    // stands 16 points in from it.
    let column_end = 900.0 - 8.0 - 1.0 - 290.0;
    assert!((add.right() - (column_end - 16.0)).abs() < 0.5, "{add:?}");
    harness.get_by_role_and_label(Role::TextInput, "Search records").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Add tree").is_focused(), "after the search");
    keys::press(&mut harness, Key::Enter);
    assert_eq!(*harness.state(), 1);
}

#[test]
fn toolbar_actions_that_do_not_fit_move_under_the_search_at_the_trailing_end() {
    let harness = with_action(420.0);
    let search = harness.get_by_role_and_label(Role::TextInput, "Search records").rect();
    let add = harness.get_by_role_and_label(Role::Button, "Add tree").rect();
    assert!((add.top() - search.bottom() - 12.0).abs() < 0.5, "12 below: {add:?} {search:?}");
    assert!((add.right() - (420.0 - 8.0 - 1.0 - 16.0)).abs() < 0.5, "{add:?}");
}

#[test]
fn the_focused_row_keeps_the_focus_when_rows_arrive_above_it() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Birch").click();
    harness.run();
    assert_eq!(focused_row(&harness).as_deref(), Some("Birch"));
    harness
        .state_mut()
        .records
        .splice(0..0, [(5, "Ash", "Pinnate"), (6, "Aspen", "Clonal")]);
    harness.run();
    harness.run();
    assert_eq!(focused_row(&harness).as_deref(), Some("Birch"));
    assert_eq!(harness.state().selected, Some(2));
    keys::press(&mut harness, Key::ArrowUp);
    assert_eq!(focused_row(&harness).as_deref(), Some("Alder"), "the keys go on from Birch");
}

#[test]
fn a_list_inspector_reports_the_limited_query_after_the_search_delay() {
    let mut h = harness().with_step_dt(0.025).build_ui_state(
        |ui, query: &mut String| {
            let inspector = ListInspector::new("trees", "Trees")
                .search_placeholder("Name or group")
                .search_maxlength(3)
                .search_debounce(std::time::Duration::from_millis(250));
            let items = [ListItem {
                key: 1,
                label: "Alder",
                secondary: None,
            }];
            if let Some(ListInspectorIntent::QueryChanged(value)) =
                inspector.show(ui, query, &items, None, |_| {})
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

#[test]
fn a_focused_row_has_a_square_ring_inside_its_edges() {
    let mut harness = window(App::new(&RECORDS));
    harness.get_by_role_and_label(Role::ListBoxOption, "Alder").focus();
    harness.run();
    let p = Theme::default().palette(harness.ctx.theme());
    let row = harness.get_by_role_and_label(Role::ListBoxOption, "Alder").rect();
    rings::assert_ring(&harness, p.focus, row, 0.0, egui::StrokeKind::Inside);
}
