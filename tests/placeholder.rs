//! Armature's contract, "Text field and textarea": placeholder text is
//! muted. The cases mirror Armature's placeholder.spec.js, in light and
//! dark, by the colour egui paints.

mod support;

use armature_egui::atoms::Input;
use armature_egui::foundations::Theme;
use egui::epaint::Shape;
use egui_kittest::Harness;
use support::harness;

const PLACEHOLDER: &str = "Search plants";

/// An empty input, or a text area when `rows` is given, with a placeholder,
/// in `theme`.
fn control(rows: Option<usize>, theme: egui::Theme) -> Harness<'static, String> {
    let mut harness = harness().build_ui_state(
        move |ui, value: &mut String| {
            let input = match rows {
                Some(rows) => Input::multiline("notes", value, rows),
                None => Input::new("search", value),
            };
            ui.add(input.accessible_name("Notes").placeholder(PLACEHOLDER));
        },
        String::new(),
    );
    harness.ctx.set_theme(theme);
    harness.run();
    harness
}

/// The colours the placeholder's glyphs were painted in.
fn placeholder_colours(harness: &Harness<'_, String>) -> Vec<egui::Color32> {
    harness
        .output()
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == PLACEHOLDER => Some(text),
            _ => None,
        })
        .flat_map(|text| {
            let fallback = text.fallback_color;
            text.galley.job.sections.iter().map(move |section| {
                if section.format.color == egui::Color32::PLACEHOLDER {
                    fallback
                } else {
                    section.format.color
                }
            })
        })
        .collect()
}

fn assert_muted(rows: Option<usize>, theme: egui::Theme) {
    let harness = control(rows, theme);
    let p = Theme::default().palette(theme);
    assert_ne!(p.muted, p.ink);
    let colours = placeholder_colours(&harness);
    assert!(!colours.is_empty(), "the placeholder is painted");
    assert!(
        colours.iter().all(|colour| *colour == p.muted),
        "{colours:?} against {:?}",
        p.muted
    );
}

#[test]
fn an_inputs_placeholder_is_muted_in_light() {
    assert_muted(None, egui::Theme::Light);
}

#[test]
fn an_inputs_placeholder_is_muted_in_dark() {
    assert_muted(None, egui::Theme::Dark);
}

#[test]
fn a_textareas_placeholder_is_muted_in_light() {
    assert_muted(Some(3), egui::Theme::Light);
}

#[test]
fn a_textareas_placeholder_is_muted_in_dark() {
    assert_muted(Some(3), egui::Theme::Dark);
}

#[test]
fn light_and_dark_mute_placeholders_differently() {
    let light = placeholder_colours(&control(None, egui::Theme::Light));
    let dark = placeholder_colours(&control(None, egui::Theme::Dark));
    assert_ne!(light, dark);
}
