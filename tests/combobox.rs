//! Armature's combobox field, as its contract section "Combobox field" sets
//! it: the APG Combobox with a listbox popup, list autocomplete and manual
//! selection.

#[path = "support/placeless.rs"]
mod placeless;
mod support;

use armature_egui::foundations::{self, Theme};
use armature_egui::organisms::{ComboboxField, ComboboxOption};
use egui::accesskit::{AutoComplete, HasPopup};
use egui::epaint::Shape;
use egui::{Event, Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

const TREES: [(&str, &str); 12] = [
    ("Alder", "Wet ground"),
    ("Ash", "Upland"),
    ("Aspen", "Clearings"),
    ("Basswood", "Rich soil"),
    ("Beech", "Shade"),
    ("Birch", "Sandy soil"),
    ("Cedar", "Swamps"),
    ("Cherry", "Edges"),
    ("Elm", "Floodplains"),
    ("Fir", "Cool slopes"),
    ("Hemlock", "Ravines"),
    ("Maple", "Everywhere"),
];

/// The field's choice, how many times its response reported a change,
/// and whether the application adds an apple to the options.
#[derive(Default)]
struct Bench {
    chosen: Option<ComboboxOption<usize>>,
    changes: usize,
    apple: bool,
    /// How many times Enter asked to submit.
    submits: usize,
}

/// The options whose words start with `words`, ignoring case; with
/// `apple`, an apple first.
fn trees(words: &str, apple: bool) -> Vec<ComboboxOption<usize>> {
    let words = words.to_lowercase();
    let apple = apple.then(|| ComboboxOption::new(99, "Apple").detail("Orchards"));
    apple
        .into_iter()
        .chain(
            TREES
                .iter()
                .enumerate()
                .map(|(key, (name, ground))| ComboboxOption::new(key, *name).detail(*ground)),
        )
        .filter(|option| option.words.to_lowercase().starts_with(&words))
        .collect()
}

fn combobox() -> Harness<'static, Bench> {
    let mut harness = harness().build_ui_state(
        |ui, bench: &mut Bench| {
            let apple = bench.apple;
            let field =
                ComboboxField::new("tree", "Tree", &mut bench.chosen, move |words: &str| {
                    trees(words, apple)
                })
                .hint("Start with the first letter.");
            let shown = field.show_output(ui);
            if shown.response.changed() {
                bench.changes += 1;
            }
            if shown.submitted {
                bench.submits += 1;
            }
            let _ = ui.button("After");
        },
        Bench::default(),
    );
    harness.run();
    harness
}

fn input<'h>(harness: &'h Harness<'_, Bench>) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::ComboBox, "Tree")
}

/// Whether the focus is in the input. AccessKit reports the focus on the
/// input's active descendant while it has one, as a browser does.
fn in_input(harness: &Harness<'_, Bench>) -> bool {
    input(harness).is_focused()
        || harness.query_all_by_role(Role::ListBoxOption).any(|option| option.is_focused())
}

fn words(harness: &Harness<'_, Bench>) -> String {
    input(harness).accesskit_node().value().unwrap_or_default()
}

fn focus(harness: &mut Harness<'_, Bench>) {
    input(harness).focus();
    harness.run();
}

fn type_words(harness: &mut Harness<'_, Bench>, text: &str) {
    harness.event(Event::Text(text.to_owned()));
    harness.run();
}

fn press(harness: &mut Harness<'_, Bench>, keys: &[Key]) {
    for key in keys {
        harness.key_press(*key);
        harness.run();
    }
}

fn press_with(harness: &mut Harness<'_, Bench>, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}

fn expanded(harness: &Harness<'_, Bench>) -> bool {
    input(harness).accesskit_node().data().is_expanded() == Some(true)
}

fn options(harness: &Harness<'_, Bench>) -> Vec<String> {
    harness
        .query_all_by_role(Role::ListBoxOption)
        .filter_map(|option| option.accesskit_node().label())
        .collect()
}

/// The option in visual focus: the input's active descendant, which is
/// also the one option selected.
fn active(harness: &Harness<'_, Bench>) -> Option<String> {
    let descendant = input(harness).accesskit_node().active_descendant()?.id();
    let selected: Vec<_> = harness
        .query_all_by_role(Role::ListBoxOption)
        .filter(|option| option.accesskit_node().is_selected() == Some(true))
        .collect();
    assert_eq!(selected.len(), 1, "one option is selected");
    assert_eq!(selected[0].accesskit_node().id(), descendant);
    selected[0].accesskit_node().label()
}

fn chosen<'h>(harness: &'h Harness<'_, Bench>) -> Option<&'h str> {
    harness.state().chosen.as_ref().map(|option| option.words.as_str())
}

fn status(harness: &Harness<'_, Bench>) -> Option<String> {
    harness
        .query_by_role(Role::Status)
        .and_then(|status| status.accesskit_node().label())
}

/// Focus the input and type `text`, which opens the popup.
fn typed(text: &str) -> Harness<'static, Bench> {
    let mut harness = combobox();
    focus(&mut harness);
    type_words(&mut harness, text);
    harness
}

// Semantics.

#[test]
fn the_input_is_a_combobox_with_list_autocomplete_named_and_described_by_the_field() {
    let harness = combobox();
    let node = input(&harness);
    let data = node.accesskit_node();
    assert_eq!(data.data().auto_complete(), Some(AutoComplete::List));
    assert_eq!(data.data().has_popup(), Some(HasPopup::Listbox));
    assert_eq!(data.data().is_expanded(), Some(false));
    assert_eq!(data.description().as_deref(), Some("Start with the first letter."));
}

#[test]
fn the_popup_is_a_listbox_named_by_the_label_that_the_input_controls() {
    let harness = typed("a");
    let listbox = harness.get_by_role_and_label(Role::ListBox, "Tree");
    let controls: Vec<_> =
        input(&harness).accesskit_node().controls().map(|node| node.id()).collect();
    assert_eq!(controls, [listbox.accesskit_node().id()]);
    assert_eq!(options(&harness), ["Alder", "Ash", "Aspen"]);
}

#[test]
fn each_option_is_named_by_its_words_and_described_by_its_detail() {
    let harness = typed("al");
    let option = harness.get_by_role_and_label(Role::ListBoxOption, "Alder");
    assert_eq!(option.accesskit_node().description().as_deref(), Some("Wet ground"));
}

#[test]
fn a_polite_status_counts_the_options_shown() {
    let mut harness = typed("a");
    assert_eq!(status(&harness).as_deref(), Some("3 results"));
    type_words(&mut harness, "l");
    assert_eq!(status(&harness).as_deref(), Some("1 result"));
    type_words(&mut harness, "z");
    assert_eq!(status(&harness).as_deref(), Some("No matches"));
}

#[test]
fn the_words_are_parameters() {
    let mut harness = harness().build_ui_state(
        |ui, chosen: &mut Option<ComboboxOption<usize>>| {
            let field =
                ComboboxField::new("tree", "Arbre", chosen, |words: &str| trees(words, false))
                    .no_matches_label("Aucun résultat")
                    .clear_label("Effacer")
                    .count_label(|count| format!("{count} résultats"));
            ui.add(field);
        },
        None,
    );
    harness.get_by_role_and_label(Role::ComboBox, "Arbre").focus();
    harness.run();
    harness.event(Event::Text("a".to_owned()));
    harness.run();
    assert_eq!(
        harness.get_by_role(Role::Status).accesskit_node().label().as_deref(),
        Some("3 résultats")
    );
    harness.get_by_role_and_label(Role::Button, "Effacer");
    harness.event(Event::Text("z".to_owned()));
    harness.run();
    harness.get_by_label("Aucun résultat");
}

// Opening.

#[test]
fn focus_arriving_by_tab_does_not_open_the_popup_and_typing_does() {
    let mut harness = combobox();
    press(&mut harness, &[Key::Tab]);
    assert!(in_input(&harness));
    assert!(!expanded(&harness));
    type_words(&mut harness, "b");
    assert!(expanded(&harness));
    assert_eq!(options(&harness), ["Basswood", "Beech", "Birch"]);
    assert_eq!(active(&harness), None, "typing puts visual focus on no option");
}

#[test]
fn a_click_in_the_input_opens_the_popup() {
    let mut harness = combobox();
    input(&harness).click();
    harness.run();
    assert!(expanded(&harness));
    assert_eq!(options(&harness).len(), 12);
}

#[test]
fn the_popup_shows_no_matches_and_stays_open_when_there_are_no_options() {
    let harness = typed("z");
    assert!(expanded(&harness));
    assert_eq!(options(&harness).len(), 0);
    harness.get_by_label("No matches");
}

// Keys.

#[test]
fn down_opens_on_the_first_option_moves_on_and_wraps_to_the_first() {
    let mut harness = combobox();
    focus(&mut harness);
    type_words(&mut harness, "a");
    press_with(&mut harness, Modifiers::ALT, Key::ArrowUp);
    press(&mut harness, &[Key::ArrowDown]);
    assert!(expanded(&harness));
    assert_eq!(active(&harness).as_deref(), Some("Alder"));
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(active(&harness).as_deref(), Some("Aspen"));
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(active(&harness).as_deref(), Some("Alder"));
    assert!(in_input(&harness), "the focus stays in the input");
}

#[test]
fn up_opens_on_the_last_option_moves_back_and_wraps_to_the_last() {
    let mut harness = combobox();
    focus(&mut harness);
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(active(&harness).as_deref(), Some("Maple"));
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(active(&harness).as_deref(), Some("Hemlock"));
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(active(&harness).as_deref(), Some("Alder"));
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(active(&harness).as_deref(), Some("Maple"));
}

#[test]
fn visual_focus_changes_neither_the_words_nor_the_choice() {
    let mut harness = typed("a");
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(words(&harness), "a");
    assert_eq!(chosen(&harness), None);
    assert_eq!(harness.state().changes, 0);
}

#[test]
fn alt_down_opens_with_no_option_in_visual_focus_and_alt_up_closes_without_choosing() {
    let mut harness = combobox();
    focus(&mut harness);
    press_with(&mut harness, Modifiers::ALT, Key::ArrowDown);
    assert!(expanded(&harness));
    assert_eq!(active(&harness), None);
    press(&mut harness, &[Key::ArrowDown]);
    assert_eq!(active(&harness).as_deref(), Some("Alder"));
    press_with(&mut harness, Modifiers::ALT, Key::ArrowUp);
    assert!(!expanded(&harness));
    assert_eq!(chosen(&harness), None);
    assert!(in_input(&harness));
}

#[test]
fn enter_on_an_option_chooses_it_closes_the_popup_and_keeps_the_focus() {
    let mut harness = typed("b");
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown, Key::Enter]);
    assert_eq!(chosen(&harness), Some("Beech"));
    assert_eq!(harness.state().chosen.as_ref().map(|option| option.value), Some(4));
    assert_eq!(words(&harness), "Beech");
    assert!(!expanded(&harness));
    assert!(in_input(&harness));
    assert_eq!(harness.state().changes, 1);
}

#[test]
fn enter_with_the_popup_open_and_no_option_in_visual_focus_closes_it() {
    let mut harness = typed("b");
    press(&mut harness, &[Key::Enter]);
    assert!(!expanded(&harness));
    assert_eq!(chosen(&harness), None);
    assert_eq!(words(&harness), "b");
    assert!(in_input(&harness), "enter on an open popup is not a submit");
}

#[test]
fn enter_with_the_popup_closed_submits_and_keeps_the_focus() {
    let mut harness = typed("b");
    press(&mut harness, &[Key::ArrowDown, Key::Enter]);
    assert_eq!(harness.state().submits, 0, "choosing is not submitting");
    press(&mut harness, &[Key::Enter]);
    assert_eq!(harness.state().submits, 1);
    assert!(!expanded(&harness), "it opens nothing");
    assert!(in_input(&harness), "the focus stays, as in a browser");
    assert_eq!(words(&harness), "Basswood");
    assert_eq!(chosen(&harness), Some("Basswood"));
    assert_eq!(harness.state().changes, 1, "submitting is no change");
}

#[test]
fn enter_never_submits_while_the_popup_is_open() {
    let mut harness = typed("b");
    press(&mut harness, &[Key::Enter]);
    assert_eq!(harness.state().submits, 0, "it closes the popup");
    press(&mut harness, &[Key::ArrowDown, Key::Enter]);
    assert_eq!(harness.state().submits, 0, "it chooses");
}

#[test]
fn escape_closes_the_popup_and_keeps_the_words_then_empties_and_clears() {
    let mut harness = typed("b");
    press(&mut harness, &[Key::ArrowDown, Key::Enter]);
    assert_eq!(chosen(&harness), Some("Basswood"));
    type_words(&mut harness, "x");
    press(&mut harness, &[Key::Escape]);
    assert!(!expanded(&harness));
    assert_eq!(words(&harness), "Basswoodx");
    assert_eq!(chosen(&harness), Some("Basswood"));
    assert!(in_input(&harness));
    press(&mut harness, &[Key::Escape]);
    assert_eq!(words(&harness), "");
    assert_eq!(chosen(&harness), None);
    assert!(in_input(&harness));
    assert_eq!(harness.state().changes, 2);
}

#[test]
fn home_end_left_and_right_take_visual_focus_back_to_the_input() {
    for key in [Key::Home, Key::End, Key::ArrowLeft, Key::ArrowRight] {
        let mut harness = typed("a");
        press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
        press(&mut harness, &[key]);
        assert_eq!(active(&harness), None, "{key:?}");
        assert!(expanded(&harness), "{key:?} keeps the popup open");
    }
}

#[test]
fn typing_takes_visual_focus_back_to_the_input() {
    let mut harness = typed("a");
    press(&mut harness, &[Key::ArrowDown]);
    type_words(&mut harness, "s");
    assert_eq!(active(&harness), None);
    assert_eq!(options(&harness), ["Ash", "Aspen"]);
}

#[test]
fn backspace_edits_the_words_and_the_popup_shows_the_new_options() {
    let mut harness = typed("as");
    press(&mut harness, &[Key::Backspace]);
    assert_eq!(words(&harness), "a");
    assert_eq!(options(&harness), ["Alder", "Ash", "Aspen"]);
}

#[test]
fn new_options_from_the_application_take_visual_focus_back_to_the_input() {
    let mut harness = typed("a");
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    assert_eq!(active(&harness).as_deref(), Some("Ash"));
    harness.state_mut().apple = true;
    harness.run();
    assert_eq!(options(&harness), ["Apple", "Alder", "Ash", "Aspen"]);
    assert_eq!(active(&harness), None);
}

// Leaving.

#[test]
fn tab_never_chooses_and_leaving_empties_words_that_were_not_chosen() {
    let mut harness = typed("a");
    press(&mut harness, &[Key::ArrowDown]);
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("After").is_focused());
    assert_eq!(chosen(&harness), None);
    assert_eq!(words(&harness), "");
    assert!(!expanded(&harness));
}

#[test]
fn leaving_shows_the_chosen_words_again() {
    let mut harness = typed("c");
    press(&mut harness, &[Key::ArrowDown, Key::Enter]);
    type_words(&mut harness, "x");
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert_eq!(words(&harness), "Cedar");
    assert_eq!(chosen(&harness), Some("Cedar"));
    assert_eq!(harness.state().changes, 1);
}

#[test]
fn leaving_an_empty_input_clears_the_choice() {
    let mut harness = typed("c");
    press(&mut harness, &[Key::ArrowDown, Key::Enter]);
    for _ in 0.."Cedar".len() {
        press(&mut harness, &[Key::Backspace]);
    }
    assert_eq!(chosen(&harness), Some("Cedar"), "emptying alone keeps the choice");
    press(&mut harness, &[Key::Tab]);
    assert_eq!(chosen(&harness), None);
    assert_eq!(harness.state().changes, 2);
}

#[test]
fn a_click_outside_closes_the_popup_as_leaving_does() {
    let mut harness = typed("a");
    // The popup lies over what is below the field, so click to its side.
    let field = input(&harness).rect();
    let outside = egui::pos2(field.left() + 10.0, 590.0);
    harness.event(Event::PointerMoved(outside));
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: outside,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run();
    assert!(!expanded(&harness));
    assert!(!in_input(&harness));
    assert_eq!(words(&harness), "");
}

// Pointer.

#[test]
fn a_click_on_an_option_chooses_it_and_the_focus_stays_in_the_input() {
    let mut harness = typed("a");
    harness.get_by_role_and_label(Role::ListBoxOption, "Aspen").click();
    harness.run();
    assert_eq!(chosen(&harness), Some("Aspen"));
    assert_eq!(words(&harness), "Aspen");
    assert!(!expanded(&harness));
    assert!(in_input(&harness));
    assert_eq!(harness.state().changes, 1);
}

// Clearing.

#[test]
fn the_clear_button_shows_while_there_are_words_or_a_choice() {
    let mut harness = combobox();
    assert!(harness.query_by_role_and_label(Role::Button, "Clear").is_none());
    focus(&mut harness);
    type_words(&mut harness, "e");
    harness.get_by_role_and_label(Role::Button, "Clear");
}

#[test]
fn the_clear_button_is_not_a_tab_stop() {
    let mut harness = typed("e");
    press(&mut harness, &[Key::Tab]);
    assert!(harness.get_by_label("After").is_focused());
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert!(in_input(&harness));
}

#[test]
fn the_clear_button_empties_clears_closes_and_puts_the_focus_in_the_input() {
    let mut harness = typed("e");
    press(&mut harness, &[Key::ArrowDown, Key::Enter]);
    type_words(&mut harness, "x");
    assert!(expanded(&harness));
    harness.get_by_role_and_label(Role::Button, "Clear").click();
    harness.run();
    assert_eq!(words(&harness), "");
    assert_eq!(chosen(&harness), None);
    assert!(!expanded(&harness));
    assert!(in_input(&harness));
    assert_eq!(harness.state().changes, 2);
}

// The application's choice.

#[test]
fn the_input_shows_the_choice_the_application_sets() {
    let mut harness = combobox();
    harness.state_mut().chosen = Some(ComboboxOption::new(8, "Elm"));
    harness.run();
    assert_eq!(words(&harness), "Elm");
    assert_eq!(harness.state().changes, 0, "a choice set by the application is no change");
    harness.state_mut().chosen = None;
    harness.run();
    assert_eq!(words(&harness), "");
}

// Appearance.

#[test]
fn the_popup_opens_below_the_input_as_wide_as_the_fields_row() {
    let harness = typed("a");
    let field = input(&harness).rect();
    let listbox = harness.get_by_role(Role::ListBox).rect();
    assert!(listbox.top() > field.bottom(), "{listbox:?} below {field:?}");
    let option = harness.get_by_role_and_label(Role::ListBoxOption, "Alder").rect();
    assert!((option.left() - field.left()).abs() <= foundations::SPACE_1 + 1.0);
    let clear = harness.get_by_role_and_label(Role::Button, "Clear").rect();
    let border = foundations::BORDER_WIDTH;
    assert!(
        (listbox.right() + border - clear.right()).abs() < 0.5,
        "{listbox:?} to {clear:?}"
    );
}

#[test]
fn options_are_at_least_the_target_size_tall() {
    let harness = typed("a");
    for option in harness.query_all_by_role(Role::ListBoxOption) {
        assert!(option.rect().height() >= foundations::TARGET_SIZE, "{:?}", option.rect());
    }
}

#[test]
fn the_popup_shows_eight_options_then_scrolls_and_keeps_visual_focus_in_view() {
    let mut harness = combobox();
    focus(&mut harness);
    press_with(&mut harness, Modifiers::ALT, Key::ArrowDown);
    let listbox = harness.get_by_role(Role::ListBox).rect();
    let rows: Vec<_> =
        harness.query_all_by_role(Role::ListBoxOption).map(|row| row.rect()).collect();
    let eight: f32 = rows.iter().take(8).map(egui::Rect::height).sum();
    assert!((listbox.height() - eight).abs() < 1.0, "{listbox:?} holds eight of {rows:?}");
    press(&mut harness, &[Key::ArrowUp]);
    assert_eq!(active(&harness).as_deref(), Some("Maple"));
    let listbox = harness.get_by_role(Role::ListBox).rect();
    let maple = harness.get_by_role_and_label(Role::ListBoxOption, "Maple").rect();
    assert!(listbox.contains_rect(maple.shrink(0.5)), "{maple:?} in view of {listbox:?}");
}

/// The text the last frame drew, with its colour and size.
fn texts(harness: &Harness<'_, Bench>) -> Vec<(String, egui::Color32, f32)> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) => {
                let colour = text.galley.job.sections.first().map(|section| section.format.color);
                let size =
                    text.galley.job.sections.first().map(|section| section.format.font_id.size);
                Some((text.galley.text().to_owned(), colour?, size?))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn an_option_has_ink_words_and_a_muted_small_detail() {
    let harness = typed("al");
    let p = Theme::default().palette(harness.ctx.theme());
    let drawn = texts(&harness);
    let find = |words: &str| drawn.iter().find(|(text, ..)| text == words).cloned();
    assert_eq!(find("Alder").map(|(_, colour, _)| colour), Some(p.ink));
    assert_eq!(
        find("Wet ground"),
        Some(("Wet ground".to_owned(), p.muted, foundations::TEXT_SMALL))
    );
}

#[test]
fn no_matches_is_muted() {
    let harness = typed("z");
    let p = Theme::default().palette(harness.ctx.theme());
    let drawn = texts(&harness);
    let colour = drawn
        .iter()
        .find(|(text, ..)| text == "No matches")
        .map(|(_, colour, _)| *colour);
    assert_eq!(colour, Some(p.muted));
}

#[test]
fn the_option_in_visual_focus_has_the_selected_background() {
    let mut harness = typed("a");
    press(&mut harness, &[Key::ArrowDown, Key::ArrowDown]);
    let p = Theme::default().palette(harness.ctx.theme());
    let ash = harness.get_by_role_and_label(Role::ListBoxOption, "Ash").rect();
    let filled = harness.output().shapes.iter().any(|clipped| match &clipped.shape {
        Shape::Rect(rect) => {
            rect.fill == p.selected && (rect.rect.center() - ash.center()).length() < 0.5
        }
        _ => false,
    });
    assert!(filled, "Ash has the selected surface");
}

/// A combobox of `TREES` with no details, and the state its choice.
fn plain() -> Harness<'static, Option<ComboboxOption<usize>>> {
    let mut harness = harness().build_ui_state(
        |ui, chosen: &mut Option<ComboboxOption<usize>>| {
            let field = ComboboxField::new("tree", "Tree", chosen, |words: &str| {
                let words = words.to_lowercase();
                TREES
                    .iter()
                    .enumerate()
                    .filter(|(_, (name, _))| name.to_lowercase().starts_with(&words))
                    .map(|(key, (name, _))| ComboboxOption::new(key, *name))
                    .collect()
            });
            ui.add(field);
        },
        None,
    );
    harness.get_by_role_and_label(Role::ComboBox, "Tree").focus();
    harness.run();
    harness.event(Event::Text("a".to_owned()));
    harness.run();
    harness
}

#[test]
fn a_row_is_one_line_of_base_text_or_two_with_details_with_space_above_and_below() {
    let line = |size: f32| size * foundations::LINE_HEIGHT;
    let padding = foundations::SPACE_1 * 2.0;
    let detailed = typed("a");
    for option in detailed.query_all_by_role(Role::ListBoxOption) {
        let height = option.rect().height();
        let want = line(foundations::TEXT_BASE) + line(foundations::TEXT_SMALL) + padding;
        assert!((height - want).abs() < 0.5, "{height} with details");
    }
    let plain = plain();
    for option in plain.query_all_by_role(Role::ListBoxOption) {
        let height = option.rect().height();
        let want = (line(foundations::TEXT_BASE) + padding).max(foundations::TARGET_SIZE);
        assert!((height - want).abs() < 0.5, "{height} without details");
    }
}

#[test]
fn the_option_words_are_base_text() {
    let harness = typed("al");
    let size = texts(&harness)
        .into_iter()
        .find(|(text, ..)| text == "Alder")
        .map(|(_, _, size)| size);
    assert_eq!(size, Some(foundations::TEXT_BASE));
}

#[test]
fn the_popup_has_no_padding_and_sits_space_1_below_the_input() {
    let harness = typed("a");
    let field = input(&harness).rect();
    let listbox = harness.get_by_role(Role::ListBox).rect();
    let border = foundations::BORDER_WIDTH;
    let gap = listbox.top() - border - field.bottom();
    assert!((gap - foundations::SPACE_1).abs() < 0.5, "gap {gap}");
    let first = harness.get_by_role_and_label(Role::ListBoxOption, "Alder").rect();
    assert!((first.left() - field.left() - border).abs() < 0.5, "{first:?} {field:?}");
    assert!((first.top() - listbox.top()).abs() < 0.5, "{first:?} {listbox:?}");
}

#[test]
fn the_popup_casts_the_overlay_shadow() {
    let harness = typed("a");
    let p = Theme::default().palette(harness.ctx.theme());
    let listbox = harness.get_by_role(Role::ListBox).rect();
    let panel_top = listbox.top() - foundations::BORDER_WIDTH;
    // A frame paints its shadow and its panel as one list of shapes.
    let shadow = harness
        .output()
        .shapes
        .iter()
        .flat_map(|clipped| match &clipped.shape {
            Shape::Vec(shapes) => shapes.clone(),
            shape => vec![shape.clone()],
        })
        .find_map(|shape| match shape {
            Shape::Rect(rect) if rect.blur_width > 0.0 && rect.fill == p.shadow => Some(rect),
            _ => None,
        })
        .expect("a shadow");
    assert!((shadow.blur_width - foundations::SPACE_3).abs() < 0.01, "{shadow:?}");
    assert!(
        (shadow.rect.top() - panel_top - foundations::SPACE_1).abs() < 0.5,
        "down by space-1"
    );
    assert!(
        (shadow.rect.left() - (listbox.left() - foundations::BORDER_WIDTH)).abs() < 0.5,
        "none across"
    );
}

/// A combobox in an open dialog; the state counts the dialog's close
/// requests.
fn in_dialog() -> Harness<'static, (Option<ComboboxOption<usize>>, usize)> {
    let mut harness = harness().build_ui_state(
        |ui, (chosen, closes): &mut (Option<ComboboxOption<usize>>, usize)| {
            let shown =
                armature_egui::organisms::Dialog::new("dialog", "Plant").show(ui, true, |ui| {
                    ui.add(ComboboxField::new("tree", "Tree", chosen, |words: &str| {
                        trees(words, false)
                    }));
                });
            if shown.close {
                *closes += 1;
            }
        },
        (None, 0),
    );
    harness.run();
    harness.get_by_role_and_label(Role::ComboBox, "Tree").focus();
    harness.run();
    harness
}

#[test]
fn escape_is_the_comboboxs_only_while_it_closes_or_clears_and_then_passes_to_the_dialog() {
    let mut harness = in_dialog();
    harness.event(Event::Text("a".to_owned()));
    harness.run();
    let escape = |harness: &mut Harness<'_, (Option<ComboboxOption<usize>>, usize)>| {
        harness.key_press(Key::Escape);
        harness.run();
        harness.state().1
    };
    assert_eq!(escape(&mut harness), 0, "the first closes the popup");
    assert_eq!(escape(&mut harness), 0, "the second empties the input");
    assert_eq!(escape(&mut harness), 1, "the third, with nothing to clear, closes the dialog");
}

#[test]
fn every_node_of_an_open_combobox_has_a_place_on_screen() {
    let mut harness = combobox();
    focus(&mut harness);
    press(&mut harness, &[Key::ArrowDown]);
    assert!(expanded(&harness));
    let found = placeless::placeless(&harness);
    assert!(found.is_empty(), "nodes without a place on screen:\n{}", found.join("\n"));
}
