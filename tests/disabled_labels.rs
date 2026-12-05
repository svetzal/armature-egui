//! A disabled checkbox, switch or radio draws its label in muted ink.

use armature_egui::foundations;
use armature_egui::molecules::{CheckboxField, RadioGroup, RadioOption, SwitchField};
use egui::epaint::Shape;

/// The colour each text shape in one pass of `draw` is painted in, by its
/// words.
fn text_colours(mut draw: impl FnMut(&mut egui::Ui)) -> Vec<(String, egui::Color32)> {
    let ctx = egui::Context::default();
    let mut colours = vec![];
    for _ in 0..2 {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| draw(ui));
        output.textures_delta.clear();
        colours = output
            .shapes
            .into_iter()
            .filter_map(|clipped| match clipped.shape {
                Shape::Text(text) => Some((text.galley.text().to_owned(), text.fallback_color)),
                _ => None,
            })
            .collect();
    }
    colours
}

fn colour_of(colours: &[(String, egui::Color32)], words: &str) -> egui::Color32 {
    colours
        .iter()
        .find(|(text, _)| text == words)
        .unwrap_or_else(|| panic!("{words} is drawn"))
        .1
}

#[test]
fn disabled_checkbox_switch_and_radio_labels_are_muted_and_enabled_ones_ink() {
    const OPTIONS: [RadioOption<'static>; 2] = [
        RadioOption::new("Standard"),
        RadioOption::disabled("Express"),
    ];
    let mut palette = None;
    let colours = text_colours(|ui| {
        palette = Some(foundations::palette(ui));
        let (mut on, mut checked, mut choice) = (false, false, Some(0));
        ui.add(SwitchField::new("Notifications", &mut on));
        ui.add_enabled_ui(false, |ui| {
            ui.add(CheckboxField::new("Subscribe", &mut checked));
            ui.add(SwitchField::new("Locked setting", &mut on));
        });
        ui.add(RadioGroup::new("Delivery", &OPTIONS, &mut choice));
    });
    let p = palette.expect("drawn");
    assert_eq!(colour_of(&colours, "Notifications"), p.ink);
    assert_eq!(colour_of(&colours, "Standard"), p.ink);
    assert_eq!(colour_of(&colours, "Subscribe"), p.muted);
    assert_eq!(colour_of(&colours, "Locked setting"), p.muted);
    assert_eq!(colour_of(&colours, "Express"), p.muted);
}
