//! Armature's drop zone, as its contract section "Drop zone" sets it.

#[path = "support/focus.rs"]
mod focus;
#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations::{self, Palette};
use armature_egui::organisms::DropZone;
use egui::accesskit::{Invalid, Role};
use egui::{Color32, HoveredFile, Key, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// What the drop zone reported, and what the harness draws.
#[derive(Default)]
struct Zone {
    chosen: usize,
    dropped: Vec<PathBuf>,
    error: Option<&'static str>,
    palette: Option<Palette>,
}

/// "Before", a drop zone with a hint and `zone.error`, then "After".
fn zone(error: Option<&'static str>) -> Harness<'static, Zone> {
    let mut harness = support::harness().build_ui_state(
        |ui, zone: &mut Zone| {
            zone.palette = Some(foundations::palette(ui));
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let output = DropZone::new("documents")
                .hint("PDF or image, up to 10 MB")
                .error(zone.error)
                .show(ui);
            if output.choose {
                zone.chosen += 1;
            }
            zone.dropped.extend(output.dropped.iter().map(|file| file.path().to_path_buf()));
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        Zone {
            error,
            ..Zone::default()
        },
    );
    harness.run();
    harness
}

fn group(harness: &Harness<'_, Zone>) -> Rect {
    harness.get_by_role(Role::Group).rect()
}

/// The zone's surface: the fill of the rect drawn at the zone's place, and
/// its solid border colour, if it has one.
fn surface(harness: &Harness<'_, Zone>) -> (Color32, Option<Color32>) {
    let zone = group(harness);
    let mut found = None;
    for clipped in &harness.output().shapes {
        let mut visit = |shape: &egui::Shape| {
            if let egui::Shape::Rect(rect) = shape
                && rect.rect == zone
                && rect.fill != Color32::TRANSPARENT
            {
                let border = (rect.stroke.width > 0.0).then_some(rect.stroke.color);
                found = Some((rect.fill, border));
            }
        };
        match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(&mut visit),
            shape => visit(shape),
        }
    }
    found.expect("the zone's surface is drawn")
}

#[derive(Debug)]
struct File(PathBuf);

impl egui::DroppedFile for File {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        Ok(Vec::new())
    }
}

#[test]
fn the_zone_is_a_group_named_by_its_title_and_described_by_its_hint() {
    let harness = zone(None);
    let node = harness.get_by_role(Role::Group);
    let group = node.accesskit_node();
    assert_eq!(group.label().as_deref(), Some("Drop files here"));
    assert_eq!(group.description().as_deref(), Some("PDF or image, up to 10 MB"));
    let control = harness.get_by_role_and_label(Role::Button, "Choose files");
    let control = control.accesskit_node();
    assert_eq!(control.description().as_deref(), Some("PDF or image, up to 10 MB"));
    assert_eq!(control.data().invalid(), None);
    harness.get_by_label("or");
}

#[test]
fn an_error_describes_the_zone_and_makes_the_control_invalid() {
    let harness = zone(Some("site-photos.heic is not a PDF or an image."));
    let control = harness.get_by_role_and_label(Role::Button, "Choose files");
    let control = control.accesskit_node();
    assert_eq!(
        control.description().as_deref(),
        Some("PDF or image, up to 10 MB site-photos.heic is not a PDF or an image.")
    );
    assert_eq!(control.data().invalid(), Some(Invalid::True));
}

#[test]
fn choose_files_is_the_one_tab_stop() {
    let mut harness = zone(None);
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert_eq!(focus::focused_label(&harness).as_deref(), Some("Choose files"));
    keys::press(&mut harness, Key::Tab);
    assert_eq!(focus::focused_label(&harness).as_deref(), Some("After"));
}

#[test]
fn enter_space_and_a_click_ask_for_the_file_chooser() {
    let mut harness = zone(None);
    harness.get_by_label("Choose files").focus();
    harness.run();
    keys::press(&mut harness, Key::Enter);
    assert_eq!(harness.state().chosen, 1);
    keys::press(&mut harness, Key::Space);
    assert_eq!(harness.state().chosen, 2);
    harness.get_by_label("Choose files").click();
    harness.run();
    assert_eq!(harness.state().chosen, 3);
}

#[test]
fn the_zone_is_dashed_canvas_and_solid_selected_while_files_hover_over_it() {
    let mut harness = zone(None);
    let p = harness.state().palette.expect("drawn");
    assert_eq!(surface(&harness), (p.canvas, None), "a dashed border is no solid stroke");
    let inside = group(&harness).center();
    harness.hover_at(inside);
    harness.input_mut().hovered_files.push(HoveredFile::default());
    harness.step();
    assert_eq!(surface(&harness), (p.selected, Some(p.selected_cue)));
    harness.input_mut().hovered_files.clear();
    harness.step();
    assert_eq!(surface(&harness), (p.canvas, None), "the state ends when the files leave");
}

#[test]
fn files_hovering_elsewhere_leave_the_zone_at_rest() {
    let mut harness = zone(None);
    let p = harness.state().palette.expect("drawn");
    let below = group(&harness).center_bottom() + egui::vec2(0.0, 60.0);
    harness.hover_at(below);
    harness.input_mut().hovered_files.push(HoveredFile::default());
    harness.step();
    assert_eq!(surface(&harness), (p.canvas, None));
}

#[test]
fn files_dropped_on_the_zone_are_reported_and_elsewhere_are_not() {
    let mut harness = zone(None);
    let inside = group(&harness).center();
    harness.hover_at(inside);
    let file: egui::DroppedFileHandle = Arc::new(File(PathBuf::from("/tmp/invoice.pdf")));
    harness.input_mut().dropped_files.push(file.clone());
    harness.step();
    assert_eq!(harness.state().dropped, [PathBuf::from("/tmp/invoice.pdf")]);
    let below = group(&harness).center_bottom() + egui::vec2(0.0, 60.0);
    harness.hover_at(below);
    harness.input_mut().dropped_files.push(file);
    harness.step();
    assert_eq!(harness.state().dropped.len(), 1, "a drop elsewhere is not the zone's");
}

#[test]
fn the_words_are_parameters() {
    let mut harness = support::harness().build_ui(|ui| {
        let _ = DropZone::new("files")
            .title("Déposez les fichiers ici")
            .or_label("ou")
            .choose_label("Choisir des fichiers")
            .show(ui);
    });
    harness.run();
    let group = harness.get_by_role(Role::Group);
    assert_eq!(group.accesskit_node().label().as_deref(), Some("Déposez les fichiers ici"));
    harness.get_by_label("ou");
    harness.get_by_role_and_label(Role::Button, "Choisir des fichiers");
}
