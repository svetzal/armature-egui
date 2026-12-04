//! Atoms and molecules, observed through the accessibility tree.

mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::molecules::{
    Field, ListRow, ThemeSwitchLabels, Tone, empty_state, heading, notice, theme_switch,
};
use egui::accesskit::{Invalid, Toggled};
use egui::{Key, Role, ThemePreference};
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

#[test]
fn heading_is_a_level_one_heading_with_its_description() {
    let harness = harness().build_ui(|ui| heading(ui, "Records", Some("Everything so far.")));
    let title = harness.get_by_role_and_label(Role::Heading, "Records");
    assert_eq!(title.accesskit_node().level(), Some(1));
    harness.get_by_label("Everything so far.");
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
    for (label, checked) in [
        ("Theme: System", Toggled::False),
        ("Theme: Light", Toggled::True),
        ("Theme: Dark", Toggled::False),
    ] {
        let radio = harness.get_by_role_and_label(Role::RadioButton, label);
        assert_eq!(radio.accesskit_node().toggled(), Some(checked), "{label}");
    }
}

#[test]
fn theme_switch_reports_a_clicked_choice_once() {
    let mut harness =
        harness().build_ui_state(draw_theme_switch, theme_bench(ThemePreference::System));
    harness.get_by_label("Theme: Dark").click();
    harness.run();
    harness.get_by_label("Theme: Dark").click();
    harness.run();
    assert_eq!(harness.state().chosen, vec![ThemePreference::Dark]);
}

#[test]
fn theme_switch_arrow_keys_move_the_choice_and_the_focus() {
    let mut harness =
        harness().build_ui_state(draw_theme_switch, theme_bench(ThemePreference::Light));
    harness.get_by_label("Theme: Light").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(harness.state().current, ThemePreference::Dark);
    assert!(harness.get_by_label("Theme: Dark").is_focused());
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_eq!(harness.state().current, ThemePreference::Light);
}

#[test]
fn list_row_is_a_focusable_named_button_that_reports_selection_and_clicks() {
    let mut clicks = 0;
    let mut harness = harness().build_ui(|ui| {
        let row = ListRow::new("alder", "Alder").secondary("Deciduous").selected(true);
        if ui.add(row).clicked() {
            clicks += 1;
        }
        let _ = ui.add(ListRow::new("birch", "Birch"));
    });
    let alder = harness.get_by_role_and_label(Role::Button, "Alder");
    assert_eq!(alder.accesskit_node().toggled(), Some(Toggled::True));
    assert_eq!(alder.accesskit_node().description().as_deref(), Some("Deciduous"));
    let birch = harness.get_by_role_and_label(Role::Button, "Birch");
    assert_eq!(birch.accesskit_node().toggled(), Some(Toggled::False));
    harness.get_by_label("Birch").focus();
    harness.run();
    assert!(harness.get_by_label("Birch").is_focused());
    harness.get_by_label("Alder").click();
    harness.run();
    drop(harness);
    assert_eq!(clicks, 1);
}

#[test]
fn empty_state_has_a_heading_explanation_and_reports_its_action() {
    let mut chosen = false;
    let mut harness = harness().build_ui(|ui| {
        chosen |= empty_state(ui, "No records yet", "Add one to begin.", Some("Add record"));
    });
    let title = harness.get_by_role_and_label(Role::Heading, "No records yet");
    assert_eq!(title.accesskit_node().level(), Some(2));
    harness.get_by_label("Add one to begin.");
    harness.get_by_role_and_label(Role::Button, "Add record").click();
    harness.run();
    drop(harness);
    assert!(chosen);
}

#[test]
fn empty_state_without_an_action_offers_no_button() {
    let harness = harness().build_ui(|ui| {
        assert!(!empty_state(ui, "Nothing here", "There is nothing to show.", None));
    });
    assert!(harness.query_by_role(Role::Button).is_none());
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
