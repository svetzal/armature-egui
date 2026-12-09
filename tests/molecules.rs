//! Atoms and molecules, observed through the accessibility tree.

#[path = "support/focus.rs"]
mod focus;
#[path = "support/keys.rs"]
mod keys;
#[path = "support/placeless.rs"]
mod placeless;
mod support;

use armature_egui::atoms::{self, ButtonVariant, Tone, status};
use armature_egui::icons::Icon;
use armature_egui::molecules::{
    CheckboxField, Field, IconButton, ListRow, PageHeading, Pagination, PaginationIntent,
    RecordHeader, ThemeSwitchLabels, Toolbar, empty_state, facts, notice, page_heading, pagination,
    record_header, result_notice, theme_switch,
};
use egui::accesskit::{Invalid, Toggled};
use egui::{Key, Modifiers, Role, ThemePreference};
use egui_kittest::kittest::{NodeT, Queryable};
use focus::focused_label as focused_name;
use support::harness;

#[test]
fn page_heading_is_a_level_one_heading_with_its_context_and_description() {
    let harness = harness().build_ui(|ui| {
        let heading =
            PageHeading::new("Records").eyebrow("Library").description("Everything so far.");
        page_heading(ui, &heading, |_| ());
    });
    let title = harness.get_by_role_and_label(Role::Heading, "Records");
    assert_eq!(title.accesskit_node().level(), Some(1));
    harness.get_by_label("LIBRARY");
    assert!(harness.query_by_role_and_label(Role::Heading, "LIBRARY").is_none());
    harness.get_by_label("Everything so far.");
}

#[test]
fn the_page_title_is_30_points_on_armatures_line_height_and_wraps() {
    let harness = harness().with_size(egui::vec2(240.0, 300.0)).build_ui(|ui| {
        page_heading(ui, &PageHeading::new("Records"), |_| ());
        page_heading(ui, &PageHeading::new("Records held for the library"), |_| ());
    });
    let one = harness.get_by_role_and_label(Role::Heading, "Records").rect();
    assert!((one.height() - 45.0).abs() < 0.5, "30 points at 1.5: {}", one.height());
    let two = harness
        .get_by_role_and_label(Role::Heading, "Records held for the library")
        .rect();
    assert!((two.height() - 90.0).abs() < 0.5, "two lines: {}", two.height());
}

#[test]
fn page_heading_returns_what_its_actions_return() {
    let mut added = false;
    let mut harness = harness().build_ui(|ui| {
        added |= page_heading(ui, &PageHeading::new("Records"), |ui| {
            atoms::button(ui, "Add record", ButtonVariant::Primary).clicked()
        });
    });
    let title = harness.get_by_role_and_label(Role::Heading, "Records").rect();
    let action = harness.get_by_role_and_label(Role::Button, "Add record").rect();
    assert!(action.left() > title.right(), "actions sit at the trailing edge");
    harness.get_by_label("Add record").click();
    harness.run();
    drop(harness);
    assert!(added);
}

#[derive(Default)]
struct FieldBench {
    value: String,
    hint: Option<&'static str>,
    placeholder: Option<&'static str>,
    error: Option<&'static str>,
    width: Option<f32>,
}

fn draw_field(ui: &mut egui::Ui, bench: &mut FieldBench) {
    if let Some(width) = bench.width {
        ui.set_max_width(width);
    }
    let mut field = Field::new("name", "Name", &mut bench.value).error(bench.error);
    if let Some(hint) = bench.hint {
        field = field.hint(hint);
    }
    if let Some(placeholder) = bench.placeholder {
        field = field.placeholder(placeholder);
    }
    ui.add(field);
}

#[test]
fn field_label_names_the_control_and_typing_edits_the_value() {
    let mut harness = harness().build_ui_state(draw_field, FieldBench::default());
    let input = harness.get_by_role_and_label(Role::TextInput, "Name");
    input.focus();
    input.type_text("Alder");
    harness.run();
    assert_eq!(harness.state().value, "Alder");
}

#[test]
fn field_keeps_its_hint_visible_and_describes_the_control_with_it() {
    let bench = FieldBench {
        hint: Some("Use a short name."),
        value: "Alder".into(),
        ..FieldBench::default()
    };
    let harness = harness().build_ui_state(draw_field, bench);
    harness.get_by_label("Use a short name.");
    let input = harness.get_by_role_and_label(Role::TextInput, "Name");
    assert_eq!(input.accesskit_node().description().as_deref(), Some("Use a short name."));
    assert_eq!(input.accesskit_node().data().invalid(), None);
}

#[test]
fn field_shows_an_error_beside_the_hint_and_reports_itself_invalid() {
    let bench = FieldBench {
        hint: Some("Use a short name."),
        error: Some("Enter a name."),
        ..FieldBench::default()
    };
    let harness = harness().build_ui_state(draw_field, bench);
    harness.get_by_label("Use a short name.");
    harness.get_by_label("Enter a name.");
    let input = harness.get_by_role_and_label(Role::TextInput, "Name");
    assert_eq!(input.accesskit_node().data().invalid(), Some(Invalid::True));
    assert_eq!(
        input.accesskit_node().description().as_deref(),
        Some("Use a short name. Enter a name.")
    );
}

#[test]
fn field_placeholder_is_example_text_not_a_name() {
    let bench = FieldBench {
        placeholder: Some("Alder"),
        ..FieldBench::default()
    };
    let harness = harness().build_ui_state(draw_field, bench);
    let input = harness.get_by_role_and_label(Role::TextInput, "Name");
    assert_eq!(input.accesskit_node().placeholder(), Some("Alder"));
}

#[test]
fn field_takes_the_width_its_layout_gives_it() {
    let bench = FieldBench {
        width: Some(200.0),
        ..FieldBench::default()
    };
    let harness = harness().build_ui_state(draw_field, bench);
    let width = harness.get_by_role_and_label(Role::TextInput, "Name").rect().width();
    assert!((width - 200.0).abs() < 1.0, "width was {width}");
}

#[test]
fn field_keeps_focus_across_redraws() {
    let mut harness = harness().build_ui_state(draw_field, FieldBench::default());
    harness.get_by_role_and_label(Role::TextInput, "Name").focus();
    harness.run();
    harness.run();
    assert!(harness.get_by_role_and_label(Role::TextInput, "Name").is_focused());
}

#[test]
fn notice_shows_its_title_and_content() {
    let harness = harness().build_ui(|ui| {
        notice(ui, Tone::Warning, Some("Check the dates"), |ui| {
            ui.label("Two records end before they start.");
        });
    });
    harness.get_by_label("Check the dates");
    harness.get_by_label("Two records end before they start.");
}

#[test]
fn notice_returns_what_its_content_returns() {
    let mut chosen = false;
    let mut harness = harness().build_ui(|ui| {
        chosen |= notice(ui, Tone::Error, None, |ui| {
            atoms::button(ui, "Try again", ButtonVariant::Secondary).clicked()
        });
    });
    harness.get_by_label("Try again").click();
    harness.run();
    drop(harness);
    assert!(chosen);
}

struct ThemeBench {
    current: ThemePreference,
    chosen: Vec<ThemePreference>,
}

fn draw_theme_switch(ui: &mut egui::Ui, bench: &mut ThemeBench) {
    if let Some(choice) = theme_switch(ui, bench.current, &ThemeSwitchLabels::default()) {
        bench.current = choice;
        bench.chosen.push(choice);
    }
}

fn theme_bench(current: ThemePreference) -> ThemeBench {
    ThemeBench {
        current,
        chosen: vec![],
    }
}

#[test]
fn theme_switch_offers_three_named_radios_with_the_current_one_checked() {
    let harness = harness().build_ui_state(draw_theme_switch, theme_bench(ThemePreference::Light));
    let group = harness.get_by_role_and_label(Role::RadioGroup, "Theme");
    assert_eq!(group.query_all_by_role(Role::RadioButton).count(), 3);
    for (label, checked) in [
        ("System", Toggled::False),
        ("Light", Toggled::True),
        ("Dark", Toggled::False),
    ] {
        let radio = harness.get_by_role_and_label(Role::RadioButton, label);
        assert_eq!(radio.accesskit_node().toggled(), Some(checked), "{label}");
    }
}

#[test]
fn theme_switch_reports_a_clicked_choice_once() {
    let mut harness =
        harness().build_ui_state(draw_theme_switch, theme_bench(ThemePreference::System));
    harness.get_by_label("Dark").click();
    harness.run();
    harness.get_by_label("Dark").click();
    harness.run();
    assert_eq!(harness.state().chosen, vec![ThemePreference::Dark]);
}

#[test]
fn a_theme_chosen_by_assistive_technology_is_checked_in_the_next_tree() {
    let mut harness =
        harness().build_ui_state(draw_theme_switch, theme_bench(ThemePreference::System));
    harness.get_by_role_and_label(Role::RadioButton, "Dark").click_accesskit();
    harness.run();
    let dark = harness.get_by_role_and_label(Role::RadioButton, "Dark");
    assert_eq!(dark.accesskit_node().toggled(), Some(Toggled::True));
}

#[test]
fn theme_switch_arrow_keys_move_the_choice_and_the_focus() {
    let mut harness =
        harness().build_ui_state(draw_theme_switch, theme_bench(ThemePreference::Light));
    harness.get_by_label("Light").focus();
    harness.run();
    keys::press(&mut harness, Key::ArrowRight);
    assert_eq!(harness.state().current, ThemePreference::Dark);
    assert!(harness.get_by_label("Dark").is_focused());
    keys::press(&mut harness, Key::ArrowLeft);
    assert_eq!(harness.state().current, ThemePreference::Light);
}

#[test]
fn theme_switch_up_and_down_move_too_and_the_ends_wrap() {
    let mut harness =
        harness().build_ui_state(draw_theme_switch, theme_bench(ThemePreference::Dark));
    harness.get_by_label("Dark").focus();
    harness.run();
    keys::press(&mut harness, Key::ArrowDown);
    assert_eq!(harness.state().current, ThemePreference::System, "Down wraps to the first");
    assert!(harness.get_by_label("System").is_focused());
    keys::press(&mut harness, Key::ArrowUp);
    assert_eq!(harness.state().current, ThemePreference::Dark, "Up wraps to the last");
    assert!(harness.get_by_label("Dark").is_focused());
}

/// A focusable button on each side of a widget, so Tab traversal shows how
/// many stops the widget takes.
fn between(ui: &mut egui::Ui, widget: impl FnOnce(&mut egui::Ui)) {
    atoms::button(ui, "Before", ButtonVariant::Secondary);
    widget(ui);
    atoms::button(ui, "After", ButtonVariant::Secondary);
}

#[test]
fn theme_switch_is_one_tab_stop_that_lands_on_the_checked_choice() {
    let mut harness = harness().build_ui_state(
        |ui, bench: &mut ThemeBench| between(ui, |ui| draw_theme_switch(ui, bench)),
        theme_bench(ThemePreference::Dark),
    );
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Dark").is_focused());
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused());
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(harness.get_by_label("Dark").is_focused());
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(harness.get_by_label("Before").is_focused());
}

#[test]
fn theme_switch_space_keeps_the_focused_choice_checked_without_reporting_again() {
    let mut harness =
        harness().build_ui_state(draw_theme_switch, theme_bench(ThemePreference::Light));
    harness.get_by_label("Light").focus();
    harness.run();
    keys::press(&mut harness, Key::Space);
    assert_eq!(harness.state().current, ThemePreference::Light);
    assert!(harness.state().chosen.iter().all(|choice| *choice == ThemePreference::Light));
    assert!(harness.get_by_label("Light").is_focused());
}

#[test]
fn list_row_is_a_focusable_named_option_that_reports_selection_and_clicks() {
    let mut clicks = 0;
    let mut harness = harness().build_ui(|ui| {
        let row = ListRow::new("alder", "Alder").secondary("Deciduous").selected(true);
        if ui.add(row).clicked() {
            clicks += 1;
        }
        let _ = ui.add(ListRow::new("birch", "Birch"));
    });
    let alder = harness.get_by_role_and_label(Role::ListBoxOption, "Alder");
    assert_eq!(alder.accesskit_node().is_selected(), Some(true));
    assert_eq!(alder.accesskit_node().description().as_deref(), Some("Deciduous"));
    let birch = harness.get_by_role_and_label(Role::ListBoxOption, "Birch");
    assert_eq!(birch.accesskit_node().is_selected(), Some(false));
    harness.get_by_label("Birch").focus();
    harness.run();
    assert!(harness.get_by_label("Birch").is_focused());
    harness.get_by_label("Alder").click();
    harness.run();
    drop(harness);
    assert_eq!(clicks, 1);
}

#[test]
fn list_rows_are_at_least_the_row_height_and_grow_with_wrapped_text() {
    let long = "A record whose name is far too long to fit on one line of a narrow list";
    let harness = harness().with_size(egui::vec2(200.0, 600.0)).build_ui(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let _ = ui.add(ListRow::new("one", "Alder"));
        let _ = ui.add(ListRow::new("two", "Birch").secondary("Pioneer species"));
        let _ = ui.add(ListRow::new("long", long));
    });
    let one = harness.get_by_role_and_label(Role::ListBoxOption, "Alder").rect();
    let two = harness.get_by_role_and_label(Role::ListBoxOption, "Birch").rect();
    let wrapped = harness.get_by_role_and_label(Role::ListBoxOption, long).rect();
    // 12 + 19.5 + 12 and a 1-point divider, above the 44-point minimum.
    assert!((one.height() - 44.5).abs() < 0.5, "one line is {}", one.height());
    assert!((two.height() - 61.0).abs() < 0.5, "two lines are {}", two.height());
    assert!(wrapped.height() > 61.0, "wrapped label is {}", wrapped.height());
    assert!((two.top() - one.bottom()).abs() < 0.5, "rows meet; the divider is in the row");
}

#[test]
fn empty_state_title_is_emphasised_words_not_a_heading() {
    let harness = harness().build_ui(|ui| {
        empty_state(ui, "No records yet", "Add one to begin.", |_| ());
    });
    harness.get_by_label("No records yet");
    harness.get_by_label("Add one to begin.");
    assert!(harness.query_by_role(Role::Heading).is_none());
    assert!(harness.query_by_role(Role::Button).is_none());
}

/// The colour `words` were drawn in this frame.
fn drawn_colour(harness: &egui_kittest::Harness<'_>, words: &str) -> egui::Color32 {
    let text = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == words => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{words:?} is drawn"));
    let colour = text.galley.job.sections[0].format.color;
    if colour == egui::Color32::PLACEHOLDER {
        text.fallback_color
    } else {
        colour
    }
}

#[test]
fn an_empty_states_title_is_optional_and_its_explanation_alone_is_ink() {
    let mut harness = harness().build_ui(|ui| {
        empty_state(ui, "No records yet", "Add one to begin.", |_| ());
        empty_state(ui, None, "Nothing is waiting for you.", |_| ());
    });
    harness.run();
    let p = armature_egui::foundations::Theme::default().palette(harness.ctx.theme());
    assert_eq!(drawn_colour(&harness, "Add one to begin."), p.muted, "after a title, muted");
    assert_eq!(drawn_colour(&harness, "Nothing is waiting for you."), p.ink, "alone, ink");
    assert!(harness.query_by_role(Role::Heading).is_none(), "neither is a heading");
    let alone = harness.get_by_label("Nothing is waiting for you.").rect();
    assert!((alone.center().x - 400.0).abs() < 2.0, "centred");
}

#[test]
fn empty_states_side_by_side_each_keep_their_own_actions() {
    let mut harness = harness().build_ui(|ui| {
        ui.columns(2, |columns| {
            empty_state(&mut columns[0], "No records yet", "Add one.", |actions| {
                actions.add(|ui| atoms::button(ui, "Add record", ButtonVariant::Primary));
            });
            empty_state(&mut columns[1], None, "Enquiries appear here.", |_| ());
        });
    });
    harness.run();
    let add = harness.get_by_label("Add record").rect();
    let words = harness.get_by_label("Add one.").rect();
    assert!(
        (add.center().x - words.center().x).abs() < 2.0,
        "the action is centred in its column"
    );
}

#[test]
fn empty_state_centres_its_words_and_actions() {
    let harness = harness().build_ui(|ui| {
        empty_state(ui, "No records yet", "Add one to begin.", |actions| {
            actions.add(|ui| atoms::button(ui, "Add record", ButtonVariant::Secondary));
        });
    });
    let centre = 400.0;
    for label in ["No records yet", "Add one to begin.", "Add record"] {
        let x = harness.get_by_label(label).rect().center().x;
        assert!((x - centre).abs() < 2.0, "{label} centred at {x}");
    }
}

#[test]
fn empty_state_actions_wrap_in_centred_lines_8_points_apart() {
    let harness = harness().with_size(egui::vec2(260.0, 400.0)).build_ui(|ui| {
        empty_state(ui, "No records yet", "Add one to begin.", |actions| {
            actions.add(|ui| atoms::button(ui, "Add record", ButtonVariant::Primary));
            actions.add(|ui| atoms::button(ui, "Import records", ButtonVariant::Secondary));
            actions.add(|ui| atoms::button(ui, "Read the guide", ButtonVariant::Secondary));
        });
    });
    let add = harness.get_by_label("Add record").rect();
    let import = harness.get_by_label("Import records").rect();
    let guide = harness.get_by_label("Read the guide").rect();
    assert!((import.top() - add.top()).abs() < 0.01, "the first two share a line");
    assert!((import.left() - add.right() - 8.0).abs() < 0.01, "8 points apart");
    assert!((guide.top() - add.bottom() - 8.0).abs() < 0.01, "the third wraps 8 below");
    let centre = 130.0;
    assert!(
        (f32::midpoint(add.left(), import.right()) - centre).abs() < 0.5,
        "the first line is centred"
    );
    assert!((guide.center().x - centre).abs() < 0.5, "and so is the second");
}

#[test]
fn empty_state_returns_what_its_actions_return() {
    let mut chosen = false;
    let mut harness = harness().build_ui(|ui| {
        chosen |= empty_state(ui, "No records yet", "Add one to begin.", |actions| {
            actions
                .add(|ui| atoms::button(ui, "Add record", ButtonVariant::Secondary))
                .clicked()
        });
    });
    harness.get_by_role_and_label(Role::Button, "Add record").click();
    harness.run();
    drop(harness);
    assert!(chosen);
}

#[test]
fn button_variants_are_named_by_their_words() {
    let mut harness = harness().build_ui(|ui| {
        atoms::button(ui, "Save", ButtonVariant::Primary);
        atoms::button(ui, "Cancel", ButtonVariant::Secondary);
    });
    harness.get_by_role_and_label(Role::Button, "Save").focus();
    harness.run();
    assert!(harness.get_by_role_and_label(Role::Button, "Save").is_focused());
    harness.get_by_role_and_label(Role::Button, "Cancel");
}

#[test]
fn buttons_are_tab_stops_that_enter_and_space_activate() {
    for key in [Key::Enter, Key::Space] {
        let mut presses = 0;
        let mut harness = harness().build_ui(|ui| {
            between(ui, |ui| {
                if atoms::button(ui, "Save", ButtonVariant::Primary).clicked() {
                    presses += 1;
                }
            });
        });
        harness.get_by_label("Before").focus();
        harness.run();
        keys::press(&mut harness, Key::Tab);
        assert!(harness.get_by_label("Save").is_focused());
        keys::press(&mut harness, key);
        drop(harness);
        assert_eq!(presses, 1, "{key:?}");
    }
}

#[test]
fn a_disabled_button_is_named_but_skipped_by_tab_and_cannot_be_activated() {
    let mut presses = 0;
    let mut harness = harness().build_ui(|ui| {
        between(ui, |ui| {
            let save =
                ui.add_enabled_ui(false, |ui| atoms::button(ui, "Save", ButtonVariant::Primary));
            if save.inner.clicked() {
                presses += 1;
            }
        });
    });
    let save = harness.get_by_role_and_label(Role::Button, "Save");
    assert!(save.accesskit_node().is_disabled());
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused());
    harness.get_by_label("Save").click();
    harness.run();
    drop(harness);
    assert_eq!(presses, 0);
}

#[test]
fn field_is_one_tab_stop_that_takes_typing() {
    let mut harness = harness().build_ui_state(
        |ui, bench: &mut FieldBench| between(ui, |ui| draw_field(ui, bench)),
        FieldBench::default(),
    );
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::TextInput, "Name").is_focused());
    harness.get_by_role_and_label(Role::TextInput, "Name").type_text("Alder");
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused());
    assert_eq!(harness.state().value, "Alder");
}

#[test]
fn empty_state_actions_are_tab_stops_in_reading_order() {
    let mut harness = harness().build_ui(|ui| {
        between(ui, |ui| {
            empty_state(ui, "No records yet", "Add one to begin.", |actions| {
                actions.add(|ui| atoms::button(ui, "Add record", ButtonVariant::Primary));
                actions.add(|ui| atoms::button(ui, "Import", ButtonVariant::Secondary));
            });
        });
    });
    harness.get_by_label("Before").focus();
    harness.run();
    for expected in ["Add record", "Import", "After"] {
        keys::press(&mut harness, Key::Tab);
        assert!(harness.get_by_label(expected).is_focused(), "{expected}");
    }
}

struct PageBench {
    page: usize,
    page_size: usize,
    intents: Vec<PaginationIntent>,
}

fn draw_pagination(ui: &mut egui::Ui, bench: &mut PageBench) {
    let total: usize = 2_000;
    let pages = total.div_ceil(bench.page_size);
    let first = (bench.page - 1) * bench.page_size + 1;
    let last = (bench.page * bench.page_size).min(total);
    let controls = Pagination::new(bench.page, pages, first, last, total)
        .page_sizes(&[10, 25, 50], bench.page_size);
    if let Some(intent) = pagination(ui, &controls) {
        match intent {
            PaginationIntent::Page(page) => bench.page = page,
            PaginationIntent::PageSize(size) => {
                bench.page_size = size;
                bench.page = 1;
            }
        }
        bench.intents.push(intent);
    }
}

fn page_bench(page: usize) -> PageBench {
    PageBench {
        page,
        page_size: 25,
        intents: vec![],
    }
}

#[test]
fn pagination_announces_its_range_in_a_named_group() {
    let harness = harness().build_ui_state(draw_pagination, page_bench(2));
    harness.get_by_role_and_label(Role::Navigation, "Table pages");
    let status = harness.get_by_role_and_label(Role::Status, "26–50 of 2,000");
    assert_eq!(status.accesskit_node().live(), egui::accesskit::Live::Polite);
}

#[test]
fn pagination_previous_is_disabled_on_the_first_page_and_next_on_the_last() {
    let first = harness().build_ui_state(draw_pagination, page_bench(1));
    assert!(
        first
            .get_by_role_and_label(Role::Button, "Previous")
            .accesskit_node()
            .is_disabled()
    );
    assert!(!first.get_by_role_and_label(Role::Button, "Next").accesskit_node().is_disabled());
    let last = harness().build_ui_state(draw_pagination, page_bench(80));
    assert!(
        !last
            .get_by_role_and_label(Role::Button, "Previous")
            .accesskit_node()
            .is_disabled()
    );
    assert!(last.get_by_role_and_label(Role::Button, "Next").accesskit_node().is_disabled());
}

#[test]
fn pagination_reports_the_page_the_person_asks_for() {
    let mut harness = harness().build_ui_state(draw_pagination, page_bench(2));
    harness.get_by_label("Next").click();
    harness.run();
    harness.get_by_label("Previous").click();
    harness.run();
    harness.get_by_label("Previous").click();
    harness.run();
    assert_eq!(
        harness.state().intents,
        vec![
            PaginationIntent::Page(3),
            PaginationIntent::Page(2),
            PaginationIntent::Page(1)
        ]
    );
}

#[test]
fn pagination_spreads_its_controls_across_the_row_and_tabs_in_reading_order() {
    let mut harness = harness().build_ui_state(
        |ui, bench: &mut PageBench| between(ui, |ui| draw_pagination(ui, bench)),
        page_bench(2),
    );
    // The harness draws in an 800-point window with an 8-point margin.
    let group = egui::Rect::from_x_y_ranges(8.0..=792.0, 0.0..=600.0);
    let range = harness.get_by_role(Role::Status).rect();
    let previous = harness.get_by_role_and_label(Role::Button, "Previous").rect();
    let next = harness.get_by_role_and_label(Role::Button, "Next").rect();
    assert!((range.left() - group.left() - 16.0).abs() < 0.5, "range starts 16 in");
    assert!((group.right() - next.right() - 16.0).abs() < 0.5, "Next ends 16 in");
    assert!((next.center().y - range.center().y).abs() < 1.0, "one line");
    let between_buttons = next.left() - previous.right();
    let select = harness.get_by_role(Role::ComboBox).rect();
    let before_previous = previous.left() - select.right();
    assert!((between_buttons - before_previous).abs() < 0.5, "equal space between controls");
    assert!(between_buttons >= 12.0);
    harness.get_by_label("Before").focus();
    harness.run();
    for expected in ["Records per page", "Previous", "Next", "After"] {
        keys::press(&mut harness, Key::Tab);
        let focused = harness.query_all_by_label(expected).any(|node| node.is_focused());
        assert!(focused, "{expected}");
    }
}

#[test]
fn pagination_page_size_select_is_labelled_and_reports_the_size_chosen() {
    let mut harness = harness().build_ui_state(draw_pagination, page_bench(3));
    let select = harness.get_by_role(Role::ComboBox);
    assert_eq!(select.accesskit_node().label().as_deref(), Some("Records per page"));
    select.click();
    harness.run();
    harness.get_by_label("50").click();
    harness.run();
    assert_eq!(harness.state().intents, vec![PaginationIntent::PageSize(50)]);
    assert_eq!(harness.state().page, 1);
}

fn focus_page_size(harness: &mut egui_kittest::Harness<'_, PageBench>) {
    harness.get_by_role(Role::ComboBox).focus();
    harness.run();
}

fn expanded(harness: &egui_kittest::Harness<'_, PageBench>) -> bool {
    harness.get_by_role(Role::ComboBox).accesskit_node().data().is_expanded() == Some(true)
}

#[test]
fn pagination_page_size_opens_at_the_chosen_size_and_enter_chooses_the_active_one() {
    let mut harness = harness().build_ui_state(draw_pagination, page_bench(3));
    focus_page_size(&mut harness);
    assert!(!expanded(&harness));
    keys::press(&mut harness, Key::ArrowDown);
    assert!(expanded(&harness));
    let select = harness.get_by_role(Role::ComboBox);
    let active = select.accesskit_node().active_descendant().expect("an active option");
    assert_eq!(active.label().as_deref(), Some("25"), "opens at the chosen size");
    keys::press(&mut harness, Key::ArrowDown);
    keys::press(&mut harness, Key::ArrowDown);
    let select = harness.get_by_role(Role::ComboBox);
    let active = select.accesskit_node().active_descendant().expect("an active option");
    assert_eq!(active.label().as_deref(), Some("50"), "Down stops at the last option");
    assert_eq!(harness.state().intents, vec![], "moving does not choose");
    keys::press(&mut harness, Key::Enter);
    assert!(!expanded(&harness));
    assert!(harness.get_by_role(Role::ComboBox).is_focused(), "focus stays on the select");
    assert_eq!(harness.state().intents, vec![PaginationIntent::PageSize(50)]);
}

#[test]
fn pagination_page_size_home_end_and_escape() {
    let mut harness = harness().build_ui_state(draw_pagination, page_bench(3));
    focus_page_size(&mut harness);
    keys::press(&mut harness, Key::End);
    let active = |harness: &egui_kittest::Harness<'_, PageBench>| {
        let select = harness.get_by_role(Role::ComboBox);
        select.accesskit_node().active_descendant().and_then(|node| node.label())
    };
    assert_eq!(active(&harness).as_deref(), Some("50"));
    keys::press(&mut harness, Key::Home);
    assert_eq!(active(&harness).as_deref(), Some("10"));
    keys::press(&mut harness, Key::ArrowUp);
    assert_eq!(active(&harness).as_deref(), Some("10"), "Up stops at the first option");
    keys::press(&mut harness, Key::Escape);
    assert!(!expanded(&harness));
    assert!(harness.get_by_role(Role::ComboBox).is_focused());
    assert_eq!(harness.state().intents, vec![], "Escape does not choose");
    assert_eq!(
        harness.get_by_role(Role::ComboBox).accesskit_node().value().as_deref(),
        Some("25")
    );
}

#[test]
fn pagination_page_size_tab_chooses_the_active_option_and_moves_on() {
    let mut harness = harness().build_ui_state(draw_pagination, page_bench(3));
    focus_page_size(&mut harness);
    keys::press(&mut harness, Key::Space);
    keys::press(&mut harness, Key::ArrowUp);
    keys::press(&mut harness, Key::Tab);
    assert!(!expanded(&harness));
    assert_eq!(harness.state().intents, vec![PaginationIntent::PageSize(10)]);
    assert!(!harness.get_by_role(Role::ComboBox).is_focused());
}

#[test]
fn pagination_page_size_closes_without_choosing_when_clicked_again_or_left() {
    let mut harness = harness().build_ui_state(draw_pagination, page_bench(3));
    harness.get_by_role(Role::ComboBox).click();
    harness.run();
    assert!(expanded(&harness));
    harness.get_by_role(Role::ComboBox).click();
    harness.run();
    assert!(!expanded(&harness), "a second click closes");
    harness.get_by_role(Role::ComboBox).click();
    harness.run();
    harness.get_by_label("Next").focus();
    harness.run();
    assert!(!expanded(&harness), "moving focus away closes");
    assert_eq!(harness.state().intents, vec![]);
}

#[test]
fn pagination_next_keeps_the_focus_when_it_reaches_the_last_page() {
    let mut harness = harness().build_ui_state(draw_pagination, page_bench(79));
    harness.get_by_role_and_label(Role::Button, "Next").focus();
    harness.run();
    keys::press(&mut harness, Key::Enter);
    assert_eq!(harness.state().page, 80);
    let next = harness.get_by_role_and_label(Role::Button, "Next");
    assert!(next.is_focused(), "focus stays on Next");
    assert!(next.accesskit_node().is_disabled());
    keys::press(&mut harness, Key::Enter);
    assert_eq!(
        harness.state().intents,
        vec![PaginationIntent::Page(80)],
        "a disabled Next does nothing"
    );
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::Button, "Previous").is_focused());
    keys::press(&mut harness, Key::Tab);
    assert!(
        !harness.get_by_role_and_label(Role::Button, "Next").is_focused(),
        "once left, it is no Tab stop"
    );
}

#[test]
fn pagination_words_follow_their_translation() {
    let harness = harness().build_ui(|ui| {
        let words = Pagination::new(2, 3, 11, 20, 1_500)
            .page_sizes(&[10, 20], 10)
            .label("Pages du tableau")
            .previous_label("Précédent")
            .next_label("Suivant")
            .page_size_label("Lignes par page")
            .range_label(|first, last, total| format!("{first} à {last} sur {total}"));
        let _ = pagination(ui, &words);
    });
    harness.get_by_role_and_label(Role::Navigation, "Pages du tableau");
    harness.get_by_role_and_label(Role::Status, "11 à 20 sur 1500");
    harness.get_by_role_and_label(Role::Button, "Précédent");
    harness.get_by_role_and_label(Role::Button, "Suivant");
    let select = harness.get_by_role(Role::ComboBox);
    assert_eq!(select.accesskit_node().label().as_deref(), Some("Lignes par page"));
}

#[test]
fn pagination_page_size_home_and_end_open_the_options_at_the_ends() {
    let mut harness = harness().build_ui_state(draw_pagination, page_bench(3));
    focus_page_size(&mut harness);
    let active = |harness: &egui_kittest::Harness<'_, PageBench>| {
        let select = harness.get_by_role(Role::ComboBox);
        select.accesskit_node().active_descendant().and_then(|node| node.label())
    };
    keys::press(&mut harness, Key::Home);
    assert_eq!(active(&harness).as_deref(), Some("10"));
    keys::press(&mut harness, Key::Escape);
    keys::press(&mut harness, Key::End);
    assert_eq!(active(&harness).as_deref(), Some("50"));
    keys::press(&mut harness, Key::ArrowUp);
    keys::press(&mut harness, Key::End);
    assert_eq!(active(&harness).as_deref(), Some("50"), "End goes to the last option");
}

#[test]
fn status_shows_its_words_as_a_label_that_is_not_a_tab_stop() {
    let mut harness = harness().build_ui(|ui| {
        atoms::button(ui, "Before", ButtonVariant::Secondary);
        status(ui, "Available", Tone::Success);
        atoms::button(ui, "After", ButtonVariant::Secondary);
    });
    let label = harness.get_by_role_and_label(Role::Label, "Available");
    assert!(!label.accesskit_node().data().supports_action(egui::accesskit::Action::Focus));
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused(), "Tab passes over the status");
}

#[test]
fn status_is_eleven_point_text_inside_armature_insets() {
    let harness = harness().build_ui(|ui| {
        for tone in [Tone::Neutral, Tone::Success, Tone::Warning, Tone::Error] {
            status(ui, "Ready", tone);
        }
    });
    let badges = harness.query_all_by_label("Ready").collect::<Vec<_>>();
    assert_eq!(badges.len(), 4);
    for node in badges {
        // 11pt at line height 1.5, 2pt above and below, and a 1pt border.
        assert!((node.rect().height() - 22.5).abs() < 0.01, "height {}", node.rect().height());
    }
}

#[test]
fn link_is_a_named_tab_stop_that_enter_activates_and_space_does_not() {
    let mut harness = harness().build_ui_state(
        |ui, followed: &mut i32| {
            between(ui, |ui| {
                if atoms::link(ui, "Billing history").clicked() {
                    *followed += 1;
                }
            });
        },
        0,
    );
    let link = harness.get_by_role_and_label(Role::Link, "Billing history");
    assert!(link.rect().height() >= 24.0 && link.rect().width() >= 24.0);
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Billing history").is_focused());
    keys::press(&mut harness, Key::Space);
    assert_eq!(*harness.state(), 0, "Space does not follow a link");
    keys::press(&mut harness, Key::Enter);
    assert_eq!(*harness.state(), 1, "Enter follows a link");
    harness.get_by_label("Billing history").click();
    harness.run();
    assert_eq!(*harness.state(), 2, "a click follows a link");
}

#[test]
fn facts_are_a_description_list_of_terms_and_definitions() {
    let harness = harness().build_ui(|ui| {
        facts(ui, |list| {
            list.text("Group", "Evergreen");
            list.fact("State", |ui| status(ui, "Available", Tone::Success));
        });
    });
    let list = harness.get_by_role(Role::DescriptionList);
    let terms: Vec<_> = list.query_all_by_role(Role::Term).collect();
    assert_eq!(terms.len(), 2);
    terms[0].get_by_label("Group");
    terms[1].get_by_label("State");
    let definitions: Vec<_> = list.query_all_by_role(Role::Definition).collect();
    assert_eq!(definitions.len(), 2);
    definitions[0].get_by_label("Evergreen");
    definitions[1].get_by_label("Available");
    let label = harness.get_by_label("Group").rect();
    let value = harness.get_by_label("Evergreen").rect();
    assert!(value.top() >= label.bottom(), "the value sits beneath its label");
    let next = harness.get_by_label("State").rect();
    assert!((next.top() - value.bottom() - 10.0).abs() < 0.5, "facts are 10 points apart");
}

#[test]
fn record_header_shows_a_level_two_title_context_status_and_actions() {
    let mut harness = harness().build_ui_state(
        |ui, reviewed: &mut bool| {
            let header = RecordHeader::new("Cedar").context("T-003").status("Available");
            *reviewed |= record_header(ui, &header, |ui| {
                atoms::button(ui, "Review", ButtonVariant::Secondary).clicked()
            });
        },
        false,
    );
    let title = harness.get_by_role_and_label(Role::Heading, "Cedar");
    assert_eq!(title.accesskit_node().level(), Some(2));
    let context = harness.get_by_label("T-003").rect();
    let status = harness.get_by_role_and_label(Role::Label, "Available").rect();
    assert!(context.top() >= title.rect().bottom() && status.top() >= context.bottom());
    let action = harness.get_by_role_and_label(Role::Button, "Review").rect();
    assert!(action.left() > title.rect().right(), "actions sit at the trailing edge");
    harness.get_by_label("Review").click();
    harness.run();
    assert!(*harness.state());
}

#[test]
fn icon_button_is_a_square_button_named_by_its_label() {
    let mut harness = harness().build_ui_state(
        |ui, added: &mut usize| {
            if ui.add(IconButton::new("Add example", Icon::Plus)).clicked() {
                *added += 1;
            }
        },
        0,
    );
    let add = harness.get_by_role_and_label(Role::Button, "Add example");
    assert_eq!(add.rect().size(), egui::Vec2::splat(32.0));
    assert_eq!(add.accesskit_node().toggled(), None, "an ordinary action is no toggle");
    add.focus();
    harness.run();
    keys::press(&mut harness, Key::Enter);
    keys::press(&mut harness, Key::Space);
    assert_eq!(*harness.state(), 2);
}

#[test]
fn pressed_icon_button_reports_its_toggled_state_and_flips_on_activation() {
    let mut harness = harness().build_ui_state(
        |ui, shown: &mut bool| {
            let button = IconButton::new("Show hidden items", Icon::Eye).pressed(*shown);
            if ui.add(button).clicked() {
                *shown = !*shown;
            }
        },
        false,
    );
    let toggle = |h: &egui_kittest::Harness<'_, bool>| {
        h.get_by_role_and_label(Role::Button, "Show hidden items")
            .accesskit_node()
            .toggled()
    };
    assert_eq!(toggle(&harness), Some(Toggled::False));
    harness.get_by_label("Show hidden items").click();
    harness.run();
    assert_eq!(toggle(&harness), Some(Toggled::True));
}

#[test]
fn disabled_icon_button_is_reported_disabled_and_does_nothing() {
    let mut harness = harness().build_ui_state(
        |ui, removed: &mut bool| {
            ui.add_enabled_ui(false, |ui| {
                let button =
                    IconButton::new("Delete example", Icon::Trash2).variant(ButtonVariant::Primary);
                *removed |= ui.add(button).clicked();
            });
        },
        false,
    );
    let delete = harness.get_by_label("Delete example");
    assert!(delete.accesskit_node().is_disabled());
    delete.click();
    harness.run();
    assert!(!*harness.state());
}

/// "Before", the checkbox "Accept terms", and a disabled "Subscribe".
fn checkbox_harness() -> egui_kittest::Harness<'static, (bool, bool, usize)> {
    harness().build_ui_state(
        |ui, (accepted, subscribed, changes): &mut (bool, bool, usize)| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let error = (!*accepted).then_some("Accept the terms to continue.");
            let field = CheckboxField::new("Accept terms", accepted)
                .hint("You can read them first.")
                .error(error);
            if ui.add(field).changed() {
                *changes += 1;
            }
            ui.add_enabled_ui(false, |ui| ui.add(CheckboxField::new("Subscribe", subscribed)));
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        (false, false, 0),
    )
}

#[test]
fn checkbox_is_named_by_its_label_described_by_its_hint_and_error_and_invalid() {
    let harness = checkbox_harness();
    let accept = harness.get_by_role_and_label(Role::CheckBox, "Accept terms");
    let node = accept.accesskit_node();
    assert_eq!(node.toggled(), Some(Toggled::False));
    assert_eq!(
        node.description().as_deref(),
        Some("You can read them first. Accept the terms to continue.")
    );
    assert_eq!(node.data().invalid(), Some(Invalid::True));
    assert!(accept.rect().height() >= 24.0, "the row meets the target size");
}

#[test]
fn a_click_on_the_label_checks_and_unchecks_the_box() {
    let mut harness = checkbox_harness();
    harness.get_by_label("Accept terms").click();
    harness.run();
    let accept = harness.get_by_role_and_label(Role::CheckBox, "Accept terms");
    assert_eq!(accept.accesskit_node().toggled(), Some(Toggled::True));
    assert_eq!(accept.accesskit_node().data().invalid(), None, "the error went with the check");
    harness.get_by_label("Accept terms").click();
    harness.run();
    assert!(!harness.state().0);
    assert_eq!(harness.state().2, 2, "each toggle is a change");
}

#[test]
fn space_toggles_the_checkbox_and_enter_does_not() {
    let mut harness = checkbox_harness();
    harness.get_by_label("Accept terms").focus();
    harness.run();
    keys::press(&mut harness, Key::Enter);
    assert!(!harness.state().0, "Enter submits a form; it does not check");
    keys::press(&mut harness, Key::Space);
    assert!(harness.state().0);
    keys::press(&mut harness, Key::Space);
    assert!(!harness.state().0);
}

#[test]
fn checkbox_is_one_tab_stop_and_a_disabled_one_is_none() {
    let mut harness = checkbox_harness();
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::CheckBox, "Accept terms").is_focused());
    keys::press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("After").is_focused(), "Tab passes the disabled box");
    let subscribe = harness.get_by_role_and_label(Role::CheckBox, "Subscribe");
    assert!(subscribe.accesskit_node().is_disabled());
    subscribe.click();
    harness.run();
    assert!(!harness.state().1);
}

struct Editing {
    items: usize,
    hidden_shown: bool,
    arranged: usize,
}

/// The catalogue's toolbar example between two buttons, and a vertical one.
fn toolbar_harness() -> egui_kittest::Harness<'static, Editing> {
    harness().build_ui_state(
        |ui, state: &mut Editing| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            Toolbar::new("actions", "Item actions").show(ui, |bar| {
                bar.group(|group| {
                    if group.add(IconButton::new("Add", Icon::Plus)).clicked() {
                        state.items += 1;
                    }
                    group.add(IconButton::new("Edit", Icon::Pencil));
                    let delete = state.items > 0;
                    if group
                        .add(|ui: &mut egui::Ui| {
                            ui.add_enabled(delete, IconButton::new("Delete", Icon::Trash2))
                        })
                        .clicked()
                    {
                        state.items -= 1;
                    }
                });
                bar.named_group("View", |group| {
                    let shown =
                        IconButton::new("Show hidden items", Icon::Eye).pressed(state.hidden_shown);
                    if group.add(shown).clicked() {
                        state.hidden_shown = !state.hidden_shown;
                    }
                });
                bar.group(|group| group.add(IconButton::new("More actions", Icon::Ellipsis)));
            });
            atoms::button(ui, "After", ButtonVariant::Secondary);
            Toolbar::new("arrangement", "Arrangement").vertical().show(ui, |bar| {
                bar.group(|group| {
                    for words in ["Move up", "Move down"] {
                        if group.add(atoms::Button::new(words)).clicked() {
                            state.arranged += 1;
                        }
                    }
                });
                bar.group(|group| group.add(IconButton::new("Duplicate", Icon::Copy)));
            });
        },
        Editing {
            items: 1,
            hidden_shown: false,
            arranged: 0,
        },
    )
}

fn press<State>(
    harness: &mut egui_kittest::Harness<'_, State>,
    modifiers: Modifiers,
    key: Key,
) -> Option<String> {
    keys::press_with(harness, modifiers, key);
    focused_name(harness)
}

#[test]
fn toolbar_is_named_with_its_orientation_and_named_groups() {
    let harness = toolbar_harness();
    let before = harness.get_by_label("Before").rect();
    let add = harness.get_by_label("Add").rect();
    assert!(add.top() - before.bottom() < 16.0, "the row follows, not centred in the window");
    let toolbar = harness.get_by_role_and_label(Role::Toolbar, "Item actions");
    assert_eq!(
        toolbar.accesskit_node().data().orientation(),
        Some(egui::accesskit::Orientation::Horizontal)
    );
    toolbar
        .get_by_role_and_label(Role::Group, "View")
        .get_by_label("Show hidden items");
    let vertical = harness.get_by_role_and_label(Role::Toolbar, "Arrangement");
    assert_eq!(
        vertical.accesskit_node().data().orientation(),
        Some(egui::accesskit::Orientation::Vertical)
    );
}

#[test]
fn toolbar_is_one_tab_stop() {
    let mut harness = toolbar_harness();
    harness.get_by_label("Before").focus();
    harness.run();
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::Tab).as_deref(), Some("Add"));
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::Tab).as_deref(), Some("After"));
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert_eq!(focused_name(&harness).as_deref(), Some("Add"));
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert_eq!(focused_name(&harness).as_deref(), Some("Before"));
}

#[test]
fn arrows_move_between_enabled_controls_and_wrap() {
    let mut harness = toolbar_harness();
    harness.get_by_label("Add").focus();
    harness.run();
    let right = |harness: &mut egui_kittest::Harness<'_, Editing>| {
        press(harness, Modifiers::NONE, Key::ArrowRight)
    };
    assert_eq!(right(&mut harness).as_deref(), Some("Edit"));
    assert_eq!(right(&mut harness).as_deref(), Some("Delete"));
    assert_eq!(right(&mut harness).as_deref(), Some("Show hidden items"));
    assert_eq!(right(&mut harness).as_deref(), Some("More actions"));
    assert_eq!(right(&mut harness).as_deref(), Some("Add"), "wraps");
    assert_eq!(
        press(&mut harness, Modifiers::NONE, Key::ArrowLeft).as_deref(),
        Some("More actions")
    );
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::Home).as_deref(), Some("Add"));
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::End).as_deref(), Some("More actions"));
    assert_eq!(
        press(&mut harness, Modifiers::NONE, Key::ArrowDown).as_deref(),
        Some("More actions")
    );
    harness.state_mut().items = 0;
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Home);
    assert_eq!(right(&mut harness).as_deref(), Some("Edit"));
    assert_eq!(
        right(&mut harness).as_deref(),
        Some("Show hidden items"),
        "disabled Delete is skipped"
    );
}

#[test]
fn tab_returns_to_the_control_last_focused_and_enter_activates_it() {
    let mut harness = toolbar_harness();
    harness.get_by_label("Add").focus();
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::End);
    press(&mut harness, Modifiers::NONE, Key::ArrowLeft);
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::Tab).as_deref(), Some("After"));
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert_eq!(focused_name(&harness).as_deref(), Some("Show hidden items"));
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert!(harness.state().hidden_shown);
    harness.get_by_label("Before").focus();
    harness.run();
    assert_eq!(
        press(&mut harness, Modifiers::NONE, Key::Tab).as_deref(),
        Some("Show hidden items")
    );
}

#[test]
fn a_disabled_stop_gives_way_to_the_first_control() {
    let mut harness = toolbar_harness();
    harness.get_by_label("Add").focus();
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::Tab).as_deref(), Some("After"));
    harness.state_mut().items = 0;
    harness.run();
    harness.get_by_label("Before").focus();
    harness.run();
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::Tab).as_deref(), Some("Add"));
}

#[test]
fn a_vertical_toolbar_moves_with_up_and_down_and_its_word_buttons_share_a_width() {
    let mut harness = toolbar_harness();
    let up = harness.get_by_label("Move up").rect();
    let down = harness.get_by_label("Move down").rect();
    let duplicate = harness.get_by_label("Duplicate").rect();
    assert!((up.width() - down.width()).abs() < 0.5, "{up:?} and {down:?}");
    assert!(down.top() > up.bottom(), "stacked");
    assert!(
        duplicate.width() < up.width(),
        "the icon button keeps its size: {duplicate:?} {up:?}"
    );
    harness.get_by_label("Move up").focus();
    harness.run();
    assert_eq!(
        press(&mut harness, Modifiers::NONE, Key::ArrowDown).as_deref(),
        Some("Move down")
    );
    assert_eq!(
        press(&mut harness, Modifiers::NONE, Key::ArrowDown).as_deref(),
        Some("Duplicate")
    );
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::ArrowDown).as_deref(), Some("Move up"));
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::ArrowUp).as_deref(), Some("Duplicate"));
    assert_eq!(
        press(&mut harness, Modifiers::NONE, Key::ArrowRight).as_deref(),
        Some("Duplicate")
    );
    harness.get_by_label("Move up").focus();
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(harness.state().arranged, 1);
}

#[test]
fn a_field_in_a_toolbar_keeps_its_own_keys() {
    let mut harness = harness().build_ui_state(
        |ui, query: &mut String| {
            Toolbar::new("search", "Search tools").show(ui, |bar| {
                bar.group(|group| {
                    group.add_field(egui::TextEdit::singleline(query).hint_text("Search"));
                    group.add(IconButton::new("Find", Icon::Search));
                });
            });
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        "ab".to_owned(),
    );
    harness.get_by_role(Role::TextInput).click();
    harness.run();
    assert!(harness.get_by_role(Role::TextInput).is_focused());
    for key in [Key::ArrowLeft, Key::ArrowRight, Key::End, Key::Home] {
        press(&mut harness, Modifiers::NONE, key);
        let field = harness.get_by_role(Role::TextInput);
        assert!(field.is_focused(), "the field keeps {key:?}");
    }
    assert_eq!(press(&mut harness, Modifiers::NONE, Key::Tab).as_deref(), Some("After"));
}

#[test]
fn a_result_notice_is_a_polite_atomic_status_and_an_error_result_an_alert() {
    use egui::accesskit::Live;
    let harness = harness().build_ui(|ui| {
        result_notice(ui, Tone::Success, Some("Record saved"), "Birch is in.", |_| ());
        result_notice(ui, Tone::Error, Some("Not saved"), "Try again.", |ui| {
            atoms::button(ui, "Retry", ButtonVariant::Secondary)
        });
    });
    let saved = harness.get_by_role(Role::Status);
    assert_eq!(saved.accesskit_node().live(), Live::Polite);
    assert!(saved.accesskit_node().is_live_atomic());
    saved.get_by_label("Record saved");
    let failed = harness.get_by_role(Role::Alert);
    assert_eq!(failed.accesskit_node().live(), Live::Assertive);
    assert!(failed.accesskit_node().is_live_atomic());
    failed.get_by_label("Try again.");
    failed.get_by_role_and_label(Role::Button, "Retry");
}

#[test]
fn a_result_notice_is_named_by_the_words_it_announces() {
    let harness = harness().build_ui(|ui| {
        result_notice(ui, Tone::Success, Some("Record saved"), "Birch is in.", |_| ());
        result_notice(ui, Tone::Error, None, "Try again.", |_| ());
    });
    let saved = harness.get_by_role(Role::Status).accesskit_node();
    assert_eq!(saved.label().as_deref(), Some("Success Record saved Birch is in."));
    let failed = harness.get_by_role(Role::Alert).accesskit_node();
    assert_eq!(failed.label().as_deref(), Some("Error Try again."));
}

#[test]
fn a_plain_notice_is_static_even_when_it_is_an_error() {
    let harness = harness().build_ui(|ui| {
        notice(ui, Tone::Error, Some("Dates must be in order"), |ui| ui.label("Fix them."));
    });
    assert!(harness.query_by_role(Role::Alert).is_none());
    assert!(harness.query_by_role(Role::Status).is_none());
}

#[test]
fn a_record_header_stands_20_points_in_except_in_an_inspectors_details() {
    use armature_egui::templates::{ListInspector, ListItem};
    let alone = harness().build_ui(|ui| {
        record_header(ui, &RecordHeader::new("Birch"), |_| ());
    });
    let title = alone.get_by_role_and_label(Role::Heading, "Birch").rect();
    assert!((title.left() - (8.0 + 20.0)).abs() < 0.5, "{title:?}");
    assert!((title.top() - (8.0 + 20.0)).abs() < 0.5, "{title:?}");

    let inspected = harness().with_size(egui::vec2(900.0, 600.0)).build_ui(|ui| {
        let items = [ListItem {
            key: 1,
            label: "Birch",
            secondary: None,
        }];
        let _ = ListInspector::new("trees", "Trees").show(ui, "", &items, None, |ui| {
            record_header(ui, &RecordHeader::new("Birch details"), |_| ());
        });
    });
    let heading = inspected.get_by_role_and_label(Role::Heading, "Record details").rect();
    let title = inspected.get_by_role_and_label(Role::Heading, "Birch details").rect();
    assert!((title.left() - heading.left()).abs() < 0.5, "lines up with the details");
}

#[test]
fn every_node_of_a_toolbar_has_a_place_on_screen() {
    let mut harness = toolbar_harness();
    harness.run();
    let found = placeless::placeless(&harness);
    assert!(found.is_empty(), "nodes without a place on screen:\n{}", found.join("\n"));
}

#[test]
fn a_fields_parts_are_space_2_apart_whatever_the_layout_around_it() {
    let mut harness = harness().build_ui(|ui| {
        ui.spacing_mut().item_spacing.y = armature_egui::foundations::SPACE_4;
        let mut notes = String::new();
        ui.add(
            Field::new("notes", "Notes", &mut notes)
                .textarea(3)
                .hint("Shown on the invoice.")
                .error(Some("Write a note.")),
        );
    });
    harness.run();
    let label = harness.get_by_role_and_label(Role::Label, "Notes").rect();
    let text_box = harness.get_by_role_and_label(Role::MultilineTextInput, "Notes").rect();
    let hint = harness.get_by_label("Shown on the invoice.").rect();
    let error = harness.get_by_label("Write a note.").rect();
    let space_2 = armature_egui::foundations::SPACE_2;
    assert_eq!(text_box.top() - label.bottom(), space_2);
    assert_eq!(hint.top() - text_box.bottom(), space_2);
    assert_eq!(error.top() - hint.bottom(), space_2);
}

/// The node that says a notice's tone in `words`.
fn tone_words<'h>(
    harness: &'h egui_kittest::Harness<'_>,
    words: &str,
) -> Option<egui_kittest::Node<'h>> {
    harness.query_all(egui_kittest::kittest::by()).find(|node| {
        node.accesskit_node().role() == Role::Label
            && node.accesskit_node().label().as_deref() == Some(words)
    })
}

/// The colours of the strokes and dots drawn this frame, leaving out filled
/// rectangles (surfaces and rules) and text: the icons' ink.
fn glyph_shapes(harness: &egui_kittest::Harness<'_>) -> Vec<(egui::Color32, egui::Rect)> {
    let mut found = Vec::new();
    for clipped in &harness.output().shapes {
        let mut visit = |shape: &egui::Shape| {
            let colour = match shape {
                egui::Shape::Path(path) => match path.stroke.color {
                    egui::epaint::ColorMode::Solid(colour) => colour,
                    egui::epaint::ColorMode::UV(_) => return,
                },
                egui::Shape::LineSegment { stroke, .. } => stroke.color,
                egui::Shape::Circle(circle) => circle.fill,
                _ => return,
            };
            found.push((colour, shape.visual_bounding_rect()));
        };
        match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(&mut visit),
            shape => visit(shape),
        }
    }
    found
}

#[test]
fn a_success_warning_or_error_notice_shows_its_tone_icon_in_its_emphasis_titled_or_not() {
    for (tone, title) in [
        (Tone::Success, None),
        (Tone::Warning, None),
        (Tone::Error, None),
        (Tone::Success, Some("Saved")),
        (Tone::Error, Some("Could not save")),
    ] {
        let mut harness = harness().build_ui(move |ui| {
            notice(ui, tone, title, |ui| ui.add(atoms::Paragraph::new("Words.")));
        });
        harness.run();
        let p = armature_egui::foundations::Theme::default().palette(harness.ctx.theme());
        let emphasis = match tone {
            Tone::Success => p.success_emphasis,
            Tone::Warning => p.warning_emphasis,
            _ => p.error_emphasis,
        };
        let glyph = glyph_shapes(&harness);
        assert!(!glyph.is_empty(), "{tone:?} draws an icon");
        assert!(glyph.iter().all(|(colour, _)| *colour == emphasis), "{tone:?} in its emphasis");
    }
}

#[test]
fn a_neutral_notice_has_no_icon_and_no_tone_words() {
    let harness = harness().build_ui(|ui| {
        notice(ui, Tone::Neutral, Some("Information"), |ui| {
            ui.add(atoms::Paragraph::new("Words."))
        });
    });
    assert_eq!(glyph_shapes(&harness), Vec::new());
    for words in ["Success", "Warning", "Error"] {
        assert!(harness.query_by_label(words).is_none());
    }
}

#[test]
fn a_toned_notice_starts_with_its_tone_in_words_out_of_sight() {
    let harness = harness().build_ui(|ui| {
        notice(ui, Tone::Warning, Some("Review"), |ui| {
            ui.add(atoms::Paragraph::new("Check it."))
        });
    });
    let labels: Vec<String> = harness
        .query_all(egui_kittest::kittest::by())
        .filter(|node| node.accesskit_node().role() == Role::Label)
        .filter_map(|node| node.accesskit_node().label().or_else(|| node.accesskit_node().value()))
        .collect();
    assert_eq!(labels, ["Warning", "Review", "Check it."]);
    let words = tone_words(&harness, "Warning").expect("the tone words").rect();
    assert!(words.area() <= 1.0, "{words:?}");
}

#[test]
fn the_icon_is_centred_on_the_first_line_and_the_words_start_after_it() {
    let harness = harness().build_ui(|ui| {
        notice(ui, Tone::Neutral, None, |ui| ui.add(atoms::Paragraph::new("Plain.")));
        notice(ui, Tone::Warning, None, |ui| ui.add(atoms::Paragraph::new("Not checked yet.")));
    });
    let plain = harness.get_by_label("Plain.").rect();
    let words = harness.get_by_label("Not checked yet.").rect();
    assert!(
        (words.left() - plain.left() - 24.0).abs() < 0.5,
        "16 for the icon and 8 after it"
    );
    let icon = glyph_shapes(&harness)
        .into_iter()
        .map(|(_, rect)| rect)
        .reduce(egui::Rect::union)
        .expect("an icon");
    assert!(
        (icon.left() - plain.left()).abs() < 1.0,
        "the icon stands where the words would"
    );
    let line = 13.0 * 1.5;
    let middle = words.top() + line / 2.0;
    assert!((icon.center().y - middle).abs() <= 1.0, "{icon:?} against {words:?}");
}

#[test]
fn the_tone_words_are_parameters() {
    use armature_egui::molecules::{NoticeWords, notice_with_words, result_notice_with_words};
    let words = NoticeWords {
        success: "Réussite",
        warning: "Avertissement",
        error: "Erreur",
    };
    let harness = harness().build_ui(move |ui| {
        notice_with_words(ui, Tone::Warning, None, &words, |ui| ui.label("Vérifiez."));
        result_notice_with_words(ui, Tone::Error, None, "Échec.", &words, |_| ());
    });
    assert!(tone_words(&harness, "Avertissement").is_some());
    let alert = harness.get_by_role(Role::Alert).accesskit_node();
    assert_eq!(alert.label().as_deref(), Some("Erreur Échec."));
}
