//! Atoms that take input, observed through the accessibility tree.

#[path = "support/keys.rs"]
mod keys;
#[path = "support/placeless.rs"]
mod placeless;
#[path = "support/rings.rs"]
mod rings;
mod support;

use armature_egui::atoms::{
    self, Button, ButtonVariant, Input, InputType, MenuItem, OptionGroup, Select, Tab, Tone, label,
};
use armature_egui::foundations::{self, Theme};
use armature_egui::icons::Icon;
use egui::accesskit::Invalid;
use egui::{Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

fn between(ui: &mut egui::Ui, widget: impl FnOnce(&mut egui::Ui)) {
    atoms::button(ui, "Before", ButtonVariant::Secondary);
    widget(ui);
    atoms::button(ui, "After", ButtonVariant::Secondary);
}

#[test]
fn input_is_named_by_its_visible_label_and_edits_its_value() {
    let mut harness = harness().build_ui_state(
        |ui, name: &mut String| {
            let shown = label(ui, "Name");
            ui.add(Input::new("name", name).labelled_by(shown.id).placeholder("Alder"));
        },
        String::new(),
    );
    let input = harness.get_by_role_and_label(Role::TextInput, "Name");
    assert!(input.rect().height() >= 36.0, "an input is one control tall");
    input.focus();
    harness.run();
    harness.get_by_role_and_label(Role::TextInput, "Name").type_text("Birch");
    harness.run();
    assert_eq!(harness.state(), "Birch");
}

#[test]
fn input_can_be_named_for_assistive_technology_alone_and_marked_invalid() {
    let harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(Input::new("code", value).accessible_name("Postal code").invalid(true));
        },
        String::new(),
    );
    let input = harness.get_by_role_and_label(Role::TextInput, "Postal code");
    assert_eq!(input.accesskit_node().data().invalid(), Some(Invalid::True));
}

#[test]
fn password_input_hides_its_characters() {
    let harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(Input::new("secret", value).accessible_name("Password").password());
        },
        String::from("hunter2"),
    );
    assert!(harness.query_by_label_contains("hunter2").is_none());
}

#[test]
fn an_input_reports_the_role_of_its_type() {
    let types = [
        (InputType::Text, Role::TextInput),
        (InputType::Password, Role::PasswordInput),
        (InputType::Email, Role::EmailInput),
        (InputType::Url, Role::UrlInput),
        (InputType::Tel, Role::PhoneNumberInput),
        (InputType::Search, Role::SearchInput),
        (InputType::Number, Role::NumberInput),
        (InputType::Date, Role::DateInput),
        (InputType::Time, Role::TimeInput),
    ];
    let harness = harness().build_ui_state(
        move |ui, values: &mut Vec<String>| {
            for ((input_type, _), value) in types.iter().zip(values.iter_mut()) {
                let name = format!("{input_type:?}");
                ui.add(
                    Input::new(name.as_str(), value).accessible_name(&name).input_type(*input_type),
                );
            }
        },
        vec![String::new(); types.len()],
    );
    for (input_type, role) in types {
        harness.get_by_role_and_label(role, &format!("{input_type:?}"));
    }
}

#[test]
fn a_multiline_input_is_text_whatever_type_it_is_given() {
    let harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(
                Input::multiline("notes", value, 3)
                    .accessible_name("Notes")
                    .input_type(InputType::Number),
            );
        },
        String::from("12"),
    );
    let notes = harness.get_by_label("Notes");
    assert_ne!(notes.accesskit_node().role(), Role::NumberInput);
}

/// A number input whose state is its value and how many frames reported a
/// change.
fn number_input(value: &str) -> egui_kittest::Harness<'static, (String, usize)> {
    harness().build_ui_state(
        |ui, (value, changes): &mut (String, usize)| {
            let response = ui.add(
                Input::new("count", value)
                    .accessible_name("Count")
                    .input_type(InputType::Number),
            );
            if response.changed() {
                *changes += 1;
            }
        },
        (value.to_owned(), 0),
    )
}

#[test]
fn up_and_down_step_a_focused_number_input_by_one() {
    let mut harness = number_input("5");
    harness.get_by_role_and_label(Role::NumberInput, "Count").focus();
    harness.run();
    for key in [Key::ArrowUp, Key::ArrowUp, Key::ArrowDown] {
        keys::press(&mut harness, key);
    }
    assert_eq!(harness.state(), &("6".to_owned(), 3));
    let count = harness.get_by_role_and_label(Role::NumberInput, "Count");
    assert_eq!(count.accesskit_node().numeric_value(), Some(6.0));
    assert_eq!(count.accesskit_node().numeric_value_step(), Some(1.0));
}

#[test]
fn up_and_down_leave_a_number_input_alone_until_it_holds_a_number() {
    let mut harness = number_input("five");
    harness.get_by_role_and_label(Role::NumberInput, "Count").focus();
    harness.run();
    keys::press(&mut harness, Key::ArrowUp);
    assert_eq!(harness.state(), &("five".to_owned(), 0));
    let count = harness.get_by_role_and_label(Role::NumberInput, "Count");
    assert_eq!(count.accesskit_node().numeric_value(), None);
}

#[test]
fn up_and_down_step_a_number_input_only_while_it_has_the_focus() {
    let mut harness = number_input("5");
    keys::press(&mut harness, Key::ArrowUp);
    assert_eq!(harness.state(), &("5".to_owned(), 0));
}

#[test]
fn up_and_down_leave_a_number_input_alone_once_it_is_disabled() {
    let mut harness = harness().build_ui_state(
        |ui, (value, enabled): &mut (String, bool)| {
            ui.add_enabled_ui(*enabled, |ui| {
                ui.add(
                    Input::new("count", value)
                        .accessible_name("Count")
                        .input_type(InputType::Number),
                );
            });
        },
        (String::from("5"), true),
    );
    harness.get_by_role_and_label(Role::NumberInput, "Count").focus();
    harness.run();
    harness.state_mut().1 = false;
    keys::press(&mut harness, Key::ArrowUp);
    assert_eq!(harness.state().0, "5");
}

#[test]
fn up_and_down_leave_a_text_input_holding_a_number_alone() {
    let mut harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(Input::new("code", value).accessible_name("Code"));
        },
        String::from("5"),
    );
    harness.get_by_role_and_label(Role::TextInput, "Code").focus();
    harness.run();
    keys::press(&mut harness, Key::ArrowUp);
    assert_eq!(harness.state(), "5");
}

#[test]
fn disabled_input_is_reported_disabled_and_is_not_a_tab_stop() {
    let mut harness = harness().build_ui_state(
        |ui, value: &mut String| {
            between(ui, |ui| {
                ui.add_enabled_ui(false, |ui| {
                    ui.add(Input::new("locked", value).accessible_name("Locked"));
                });
            });
        },
        String::from("Fixed"),
    );
    let input = harness.get_by_label("Locked");
    assert!(input.accesskit_node().is_disabled());
    assert!(input.rect().height() >= 36.0);
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused(), "Tab passes over a disabled input");
}

#[test]
fn multiline_input_takes_enter_as_a_new_line() {
    let mut harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(Input::multiline("notes", value, 3).accessible_name("Notes"));
        },
        String::from("First"),
    );
    let notes = harness.get_by_role_and_label(Role::MultilineTextInput, "Notes");
    assert!(notes.rect().height() > 36.0, "three rows are taller than one control");
    notes.focus();
    harness.run();
    harness.key_press(Key::End);
    harness.key_press(Key::Enter);
    harness.get_by_label("Notes").type_text("Second");
    harness.run();
    assert_eq!(harness.state(), "First\nSecond");
}

const GROUPS: [&str; 3] = ["Deciduous", "Evergreen", "Mixed"];

fn group_select(ui: &mut egui::Ui, chosen: &mut usize) {
    between(ui, |ui| {
        let shown = label(ui, "Group");
        if let Some(index) =
            Select::new("group", &GROUPS, *chosen).labelled_by(shown.id).show(ui).inner
        {
            *chosen = index;
        }
    });
}

#[test]
fn select_is_a_combobox_named_by_its_label_showing_the_chosen_option() {
    let harness = harness().build_ui_state(group_select, 1);
    let select = harness.get_by_role_and_label(Role::ComboBox, "Group");
    assert_eq!(select.accesskit_node().data().value(), Some("Evergreen"));
    assert_eq!(select.accesskit_node().data().is_expanded(), Some(false));
    assert!(select.rect().height() >= 36.0, "a select is one control tall");
}

#[test]
fn select_opens_with_down_moves_and_chooses_with_enter() {
    let mut harness = harness().build_ui_state(group_select, 0);
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::ComboBox, "Group").is_focused());
    keys::press(&mut harness, Key::ArrowDown);
    let select = harness.get_by_role_and_label(Role::ComboBox, "Group");
    assert_eq!(select.accesskit_node().data().is_expanded(), Some(true));
    assert_eq!(harness.query_all_by_role(Role::ListBoxOption).count(), 3);
    harness.key_press(Key::ArrowDown);
    harness.key_press(Key::ArrowDown);
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*harness.state(), 2);
    let select = harness.get_by_role_and_label(Role::ComboBox, "Group");
    assert!(select.is_focused(), "the focus stays on the select");
    assert_eq!(select.accesskit_node().data().is_expanded(), Some(false));
}

#[test]
fn select_escape_closes_without_choosing_and_keeps_the_focus() {
    let mut harness = harness().build_ui_state(group_select, 0);
    harness.get_by_role_and_label(Role::ComboBox, "Group").focus();
    harness.run();
    keys::press(&mut harness, Key::End);
    keys::press(&mut harness, Key::Escape);
    assert_eq!(*harness.state(), 0);
    assert!(harness.get_by_role_and_label(Role::ComboBox, "Group").is_focused());
}

const TREES: [&str; 5] = ["Choose a tree", "Alder", "Birch", "Fir", "Pine"];

#[derive(Default)]
struct Picked {
    chosen: usize,
    submitted: usize,
}

/// A submitting select of trees, a prompt and then two named groups.
fn tree_select(ui: &mut egui::Ui, picked: &mut Picked) {
    let groups = [
        OptionGroup {
            label: "Deciduous",
            options: 1..3,
        },
        OptionGroup {
            label: "Evergreen",
            options: 3..5,
        },
    ];
    let name = label(ui, "Tree");
    let shown = Select::new("tree", &TREES, picked.chosen)
        .labelled_by(name.id)
        .groups(&groups)
        .submits()
        .fill()
        .show_output(ui);
    if let Some(choice) = shown.choice {
        picked.chosen = choice;
    }
    if shown.submitted {
        picked.submitted += 1;
    }
}

#[test]
fn select_groups_its_options_under_named_groups() {
    let mut harness = harness().build_ui_state(tree_select, Picked::default());
    harness.get_by_role_and_label(Role::ComboBox, "Tree").click();
    harness.run();
    let evergreen = harness.get_by_role_and_label(Role::Group, "Evergreen");
    evergreen.get_by_role_and_label(Role::ListBoxOption, "Fir");
    evergreen.get_by_role_and_label(Role::ListBoxOption, "Pine");
    assert!(evergreen.query_by_label("Alder").is_none());
    harness.get_by_role_and_label(Role::Group, "Deciduous");
    harness.get_by_role_and_label(Role::ListBoxOption, "Choose a tree");
}

#[test]
fn a_submitting_select_submits_on_enter_while_closed_and_opens_on_down() {
    let mut harness = harness().build_ui_state(tree_select, Picked::default());
    let tree = |harness: &egui_kittest::Harness<'_, Picked>| {
        harness
            .get_by_role_and_label(Role::ComboBox, "Tree")
            .accesskit_node()
            .data()
            .is_expanded()
    };
    harness.get_by_role_and_label(Role::ComboBox, "Tree").focus();
    harness.run();
    keys::press(&mut harness, Key::Enter);
    assert_eq!(harness.state().submitted, 1);
    assert_eq!(tree(&harness), Some(false), "Enter submits rather than opens");
    keys::press(&mut harness, Key::ArrowDown);
    assert_eq!(tree(&harness), Some(true));
    harness.key_press(Key::ArrowDown);
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(
        (harness.state().chosen, harness.state().submitted),
        (1, 1),
        "open, Enter chooses"
    );
}

#[test]
fn a_filling_select_takes_the_width_it_is_given() {
    let harness = harness().build_ui_state(tree_select, Picked::default());
    let width = harness.get_by_role_and_label(Role::ComboBox, "Tree").rect().width();
    assert!((width - (800.0 - 16.0)).abs() < 0.5, "{width}");
}

#[test]
fn select_option_click_chooses_it() {
    let mut harness = harness().build_ui_state(group_select, 0);
    harness.get_by_role_and_label(Role::ComboBox, "Group").click();
    harness.run();
    harness.get_by_role_and_label(Role::ListBoxOption, "Mixed").click();
    harness.run();
    assert_eq!(*harness.state(), 2);
}

#[test]
fn select_can_be_named_for_assistive_technology_alone() {
    let harness = harness().build_ui(|ui| {
        let _ = Select::new("sort", &["Name", "Height"], 0).accessible_name("Sort by").show(ui);
    });
    harness.get_by_role_and_label(Role::ComboBox, "Sort by");
}

#[test]
fn select_without_options_shows_no_value() {
    let harness = harness().build_ui(|ui| {
        let _ = Select::new("none", &[], 0).accessible_name("Nothing").show(ui);
    });
    let select = harness.get_by_role_and_label(Role::ComboBox, "Nothing");
    assert_eq!(select.accesskit_node().data().value(), Some(""));
}

#[test]
fn icon_is_a_sixteen_point_glyph_hidden_from_assistive_technology() {
    let plain = harness().build_ui(|_| ());
    let with_icon = harness().build_ui_state(
        |ui, drawn: &mut egui::Rect| *drawn = atoms::icon(ui, Icon::Plus),
        egui::Rect::NOTHING,
    );
    assert_eq!(with_icon.state().size(), egui::vec2(16.0, 16.0));
    assert_eq!(
        with_icon.root().query_all(egui_kittest::kittest::By::new()).count(),
        plain.root().query_all(egui_kittest::kittest::By::new()).count(),
        "an icon adds nothing to the accessibility tree"
    );
}

#[test]
fn button_is_named_by_its_words_and_its_icons_widen_it() {
    let harness = harness().build_ui(|ui| {
        ui.add(Button::new("Actions"));
        ui.add(Button::new("Menu").icon(Icon::Plus).trailing_icon(Icon::ChevronDown));
    });
    let plain = harness.get_by_role_and_label(Role::Button, "Actions").rect();
    let iconic = harness.get_by_role_and_label(Role::Button, "Menu").rect();
    assert!(
        (plain.height() - 33.5).abs() < 0.01,
        "13-point words, 6 above and below, a border"
    );
    assert!(iconic.width() > plain.width() + 30.0, "each glyph adds 22 points");
}

#[test]
fn error_tone_button_activates_like_any_button_and_not_when_disabled() {
    let mut harness = harness().build_ui_state(
        |ui, removed: &mut usize| {
            if ui.add(Button::new("Remove").tone(Tone::Error)).clicked() {
                *removed += 1;
            }
            ui.add_enabled_ui(false, |ui| {
                if ui.add(Button::new("Remove all").tone(Tone::Error)).clicked() {
                    *removed += 10;
                }
            });
        },
        0,
    );
    harness.get_by_label("Remove").click();
    harness.run();
    let all = harness.get_by_label("Remove all");
    assert!(all.accesskit_node().is_disabled());
    all.click();
    harness.run();
    assert_eq!(*harness.state(), 1);
}

#[test]
fn menu_item_is_a_menuitem_and_a_disabled_one_keeps_the_focus_but_does_nothing() {
    let mut harness = harness().build_ui_state(
        |ui, activated: &mut Vec<&'static str>| {
            if ui.add(MenuItem::new("Remove…").tone(Tone::Error)).clicked() {
                activated.push("Remove…");
            }
            if ui.add(MenuItem::new("Archive").disabled(true)).clicked() {
                activated.push("Archive");
            }
        },
        Vec::new(),
    );
    let remove = harness.get_by_role_and_label(Role::MenuItem, "Remove…");
    assert!(remove.rect().height() >= 24.0);
    remove.click();
    harness.run();
    harness.get_by_label("Remove…").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    let archive = harness.get_by_role_and_label(Role::MenuItem, "Archive");
    assert!(archive.is_focused(), "a disabled item is still focusable");
    assert!(archive.accesskit_node().is_disabled());
    keys::press(&mut harness, Key::Enter);
    assert_eq!(harness.state(), &vec!["Remove…"]);
}

#[test]
fn a_focused_menu_item_has_its_ring_inside_its_edges() {
    let mut harness = harness().build_ui(|ui| {
        ui.add(MenuItem::new("Archive"));
    });
    harness.get_by_label("Archive").focus();
    harness.run();
    let p = Theme::default().palette(harness.ctx.theme());
    let item = harness.get_by_role_and_label(Role::MenuItem, "Archive").rect();
    let radius = foundations::RADIUS_SMALL;
    rings::assert_ring(&harness, p.focus, item, radius, egui::StrokeKind::Inside);
}

#[test]
fn tab_is_a_tab_with_a_selected_state_and_only_the_selected_one_is_a_tab_stop() {
    let mut harness = harness().build_ui_state(
        |ui, selected: &mut usize| {
            between(ui, |ui| {
                ui.horizontal(|ui| {
                    for (index, words) in ["First", "Second"].into_iter().enumerate() {
                        if ui.add(Tab::new(words).selected(index == *selected)).clicked() {
                            *selected = index;
                        }
                    }
                });
            });
        },
        0,
    );
    let first = harness.get_by_role_and_label(Role::Tab, "First");
    assert_eq!(first.accesskit_node().data().is_selected(), Some(true));
    assert!((first.rect().height() - 33.5).abs() < 0.5, "at least the target size tall");
    let second = harness.get_by_role_and_label(Role::Tab, "Second");
    assert_eq!(second.accesskit_node().data().is_selected(), Some(false));
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("First").is_focused());
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused(), "Second is not a Tab stop");
}

#[test]
fn clicking_a_tab_reports_it_and_gives_it_the_focus() {
    let mut harness = harness().build_ui_state(
        |ui, selected: &mut usize| {
            ui.horizontal(|ui| {
                for (index, words) in ["First", "Second"].into_iter().enumerate() {
                    if ui.add(Tab::new(words).selected(index == *selected)).clicked() {
                        *selected = index;
                    }
                }
            });
        },
        0,
    );
    harness.get_by_label("Second").click();
    harness.run();
    assert_eq!(*harness.state(), 1);
    assert!(harness.get_by_label("Second").is_focused());
    keys::press(&mut harness, Key::Tab);
    keys::press_with(&mut harness, egui::Modifiers::SHIFT, Key::Tab);
    assert!(harness.get_by_label("Second").is_focused(), "the selected tab is the Tab stop");
}

#[test]
fn a_button_with_words_fills_a_justified_layout_and_an_icon_button_keeps_its_size() {
    let harness = harness().build_ui(|ui| {
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
            ui.set_max_width(300.0);
            ui.add(Button::new("Move up"));
            ui.add(armature_egui::molecules::IconButton::new("Duplicate", Icon::Copy));
        });
    });
    assert!((harness.get_by_label("Move up").rect().width() - 300.0).abs() < 0.5);
    assert!(harness.get_by_label("Duplicate").rect().width() < 40.0);
}

#[test]
fn eyebrow_is_upper_case_text_one_line_of_armature_line_height_tall() {
    let harness = harness().build_ui(|ui| {
        atoms::eyebrow(ui, "Library");
    });
    let eyebrow = harness.get_by_label("LIBRARY");
    assert_eq!(eyebrow.accesskit_node().role(), Role::Label);
    assert!((eyebrow.rect().height() - 15.0).abs() < 0.01, "10 point text at 1.5");
}

#[test]
fn every_node_of_an_open_select_has_a_place_on_screen() {
    let mut harness = harness().build_ui_state(group_select, 0);
    harness.get_by_role_and_label(Role::ComboBox, "Group").focus();
    harness.run();
    keys::press(&mut harness, Key::ArrowDown);
    let found = placeless::placeless(&harness);
    assert!(found.is_empty(), "nodes without a place on screen:\n{}", found.join("\n"));
}

#[test]
fn a_text_area_shows_its_rows_at_armatures_line_height() {
    let mut harness = harness().build_ui_state(
        |ui, value: &mut String| {
            ui.add(Input::multiline("notes", value, 3).accessible_name("Notes"));
            ui.add(Input::new("name", &mut String::new()).accessible_name("Name"));
        },
        String::new(),
    );
    harness.run();
    let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
    let inset = (foundations::SPACE_INPUT + foundations::BORDER_WIDTH) * 2.0;
    let notes = harness.get_by_label("Notes").rect();
    assert_eq!(notes.height(), 3.0 * line + inset, "three lines, the inset and the border");
    assert_eq!(
        harness.get_by_label("Name").rect().height(),
        foundations::CONTROL_HEIGHT,
        "a single line keeps the control height"
    );
    harness.state_mut().push_str("one\ntwo\nthree\nfour");
    harness.run();
    let grown = harness.get_by_label("Notes").rect();
    assert_eq!(grown.height(), 4.0 * line + inset, "each further line is one line height");
}
