//! Where a single-line input's text sits.

use armature_egui::atoms::Input;

/// One frame of `add` in a viewport `width` wide.
fn frame(width: f32, add: impl FnOnce(&mut egui::Ui)) -> egui::FullOutput {
    let ctx = egui::Context::default();
    armature_egui::foundations::install(&ctx, armature_egui::foundations::Theme::default());
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 600.0))),
        ..Default::default()
    };
    let mut add = Some(add);
    let mut output = ctx.run_ui(input, |ui| {
        if let Some(add) = add.take() {
            add(ui);
        }
    });
    output.textures_delta.clear();
    output
}

#[test]
fn a_single_line_sits_in_the_middle_of_its_input() {
    // 800 points wide the input is one control tall; 480 wide its target is
    // enlarged and it is taller than its line.
    for width in [800.0, 480.0] {
        let mut input_rect = egui::Rect::NOTHING;
        let output = frame(width, |ui| {
            let mut value = String::from("Alder");
            input_rect = ui.add(Input::new("name", &mut value).accessible_name("Name")).rect;
        });
        let words = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == "Alder" => {
                    Some(text.visual_bounding_rect())
                }
                _ => None,
            })
            .expect("the words");
        let off = (words.center().y - input_rect.center().y).abs();
        assert!(off <= 1.0, "{width} wide: the line is {off} from the middle of {input_rect:?}");
    }
}
