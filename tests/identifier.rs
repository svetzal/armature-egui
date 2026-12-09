//! Armature's identifier, as its contract section "Identifier" sets it.

#[path = "support/focus.rs"]
mod focus;
#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations::{self, Palette};
use armature_egui::molecules::Identifier;
use egui::accesskit::{Live, Role};
use egui::epaint::{Shape, TextShape};
use egui::{Key, OutputCommand};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

const SHA: &str = "4864f0e3b1c2a9d7e5f60718293a4b5c6d7e8f90";

/// Whether the clipboard takes a copy.
struct Clipboard {
    takes: bool,
    palette: Option<Palette>,
}

/// "Before", a plain identifier, an identifier with copy, then "After".
/// Each step is half a second of egui's input time.
fn identifiers(takes: bool) -> Harness<'static, Clipboard> {
    let mut harness = support::harness().with_step_dt(0.5).build_ui_state(
        |ui, clipboard: &mut Clipboard| {
            clipboard.palette = Some(foundations::palette(ui));
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            ui.add(Identifier::new("R-2026-00412"));
            if clipboard.takes {
                ui.add(Identifier::new(SHA).copy("commit SHA"));
            } else {
                let _ = Identifier::new(SHA).copy("commit SHA").show_with_clipboard(ui, |_| false);
            }
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        Clipboard {
            takes,
            palette: None,
        },
    );
    harness.run();
    harness
}

fn status(harness: &Harness<'_, Clipboard>) -> String {
    let node = harness.get_by_role(Role::Status);
    node.accesskit_node().label().unwrap_or_default()
}

fn text(harness: &Harness<'_, Clipboard>, words: &str) -> TextShape {
    harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == words => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{words:?} is drawn"))
}

#[test]
fn an_identifier_is_code_in_the_monospace_face() {
    let harness = identifiers(true);
    for value in ["R-2026-00412", SHA] {
        assert_eq!(harness.get_by_label(value).accesskit_node().role(), Role::Code);
        let font = &text(&harness, value).galley.job.sections[0].format.font_id;
        assert_eq!(font.family, egui::FontFamily::Monospace);
        assert_eq!(font.size, foundations::TEXT_BASE);
    }
}

#[test]
fn only_the_copy_button_is_a_tab_stop() {
    let mut harness = identifiers(true);
    harness.get_by_label("Before").focus();
    harness.run();
    keys::press(&mut harness, Key::Tab);
    assert_eq!(focus::focused_label(&harness).as_deref(), Some("Copy commit SHA"));
    keys::press(&mut harness, Key::Tab);
    assert_eq!(focus::focused_label(&harness).as_deref(), Some("After"));
}

#[test]
fn enter_copies_the_exact_value_says_copied_and_keeps_the_focus() {
    let mut harness = identifiers(true);
    assert_eq!(status(&harness), "", "the status is in place and empty before a copy");
    assert_eq!(harness.get_by_role(Role::Status).accesskit_node().live(), Live::Polite);
    harness.get_by_label("Copy commit SHA").focus();
    harness.run();
    // Enter clicks as it goes down; look at that frame's output.
    harness.key_down(Key::Enter);
    harness.step();
    let copied = harness
        .output()
        .platform_output
        .commands
        .contains(&OutputCommand::CopyText(SHA.to_owned()));
    harness.key_up(Key::Enter);
    assert!(copied, "the value goes to the clipboard");
    harness.run();
    assert_eq!(status(&harness), "Copied");
    let p = harness.state().palette.expect("drawn");
    assert_eq!(text(&harness, "Copied").galley.job.sections[0].format.color, p.muted);
    assert_eq!(focus::focused_label(&harness).as_deref(), Some("Copy commit SHA"));
}

#[test]
fn space_copies_too() {
    let mut harness = identifiers(true);
    harness.get_by_label("Copy commit SHA").focus();
    harness.run();
    keys::press(&mut harness, Key::Space);
    assert_eq!(status(&harness), "Copied");
}

#[test]
fn the_words_clear_four_seconds_after_they_show() {
    let mut harness = identifiers(true);
    harness.get_by_label("Copy commit SHA").click();
    harness.run();
    assert_eq!(status(&harness), "Copied");
    harness.run_steps(4);
    assert_eq!(status(&harness), "Copied", "a redraw does not clear them");
    harness.run_steps(6);
    assert_eq!(status(&harness), "");
}

#[test]
fn a_refused_copy_says_so_in_the_error_emphasis_colour() {
    let mut harness = identifiers(false);
    harness.get_by_label("Copy commit SHA").click();
    harness.run();
    let failed = "Could not copy. Select the text to copy it.";
    assert_eq!(status(&harness), failed);
    let p = harness.state().palette.expect("drawn");
    let shape = harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text().starts_with("Could not copy.") => {
                Some(text.clone())
            }
            _ => None,
        })
        .expect("the failure words are drawn");
    assert_eq!(shape.galley.job.sections[0].format.color, p.error_emphasis);
}

#[test]
fn a_long_value_wraps_beside_the_button_and_never_widens_its_container() {
    let long = "sha256:".to_owned() + &"0123456789abcdef".repeat(12);
    let mut harness = support::harness().with_size(egui::vec2(320.0, 400.0)).build_ui(move |ui| {
        ui.add(Identifier::new(&long).copy("digest"));
    });
    harness.run();
    let code = harness.get_by_role(Role::Code).rect();
    let button = harness.get_by_label("Copy digest").rect();
    assert!(code.height() > 3.0 * foundations::TEXT_BASE, "it wraps: {code:?}");
    assert!(button.right() <= 320.0, "the button stays in the window: {button:?}");
    assert!(
        button.left() >= code.right(),
        "the button follows the value: {code:?} {button:?}"
    );
    assert!(button.top() > code.top(), "the button is centred on the value");
}
