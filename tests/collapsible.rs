//! The collapsible and its disclosure button, observed through the
//! accessibility tree.

#[path = "support/keys.rs"]
mod keys;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::molecules::collapsible;
use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// Which of the catalogue's three sections are open.
type Sections = [bool; 3];

/// "Before", the accordion Shipping, Returns and Care, and "After".
fn accordion(open: Sections) -> Harness<'static, Sections> {
    harness().build_ui_state(
        |ui, open: &mut Sections| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let [shipping, returns, care] = open;
            ui.spacing_mut().item_spacing.y = 0.0;
            collapsible(ui, "shipping", "Shipping", shipping, |ui| {
                ui.label("Orders leave the warehouse within two working days.");
                atoms::button(ui, "Read the shipping terms", ButtonVariant::Secondary);
            });
            collapsible(ui, "returns", "Returns", returns, |ui| {
                ui.label("Return an unused item within thirty days for a refund.");
            });
            collapsible(ui, "care", "Care", care, |ui| {
                ui.label("Wipe clean with a damp cloth.");
            });
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        open,
    )
}

fn button<'h>(harness: &'h Harness<'_, Sections>, words: &'h str) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::Button, words)
}

#[test]
fn the_button_is_named_by_its_words_and_reports_collapsed_with_no_content() {
    let harness = accordion([false; 3]);
    let shipping = button(&harness, "Shipping");
    assert_eq!(shipping.accesskit_node().data().is_expanded(), Some(false));
    assert!(
        harness
            .query_by_label("Orders leave the warehouse within two working days.")
            .is_none()
    );
    assert!(shipping.rect().height() >= 24.0, "the button meets the target size");
    assert_eq!(shipping.rect().width(), 800.0 - 16.0, "the button spans its row");
}

#[test]
fn an_open_button_reports_expanded_and_controls_its_content() {
    let harness = accordion([true, false, false]);
    let shipping = button(&harness, "Shipping").accesskit_node();
    assert_eq!(shipping.data().is_expanded(), Some(true));
    let words = harness.get_by_label("Orders leave the warehouse within two working days.");
    let controlled: Vec<_> = shipping.controls().map(|node| node.id()).collect();
    let content = words.accesskit_node().parent().expect("the words sit in the content");
    assert_eq!(controlled, [content.id()], "the button controls the content region");
}

#[test]
fn enter_and_space_show_and_hide_the_content_and_the_focus_stays() {
    let mut harness = accordion([false; 3]);
    button(&harness, "Returns").focus();
    harness.run();
    keys::press(&mut harness, Key::Enter);
    assert_eq!(*harness.state(), [false, true, false]);
    harness.get_by_label("Return an unused item within thirty days for a refund.");
    assert!(button(&harness, "Returns").is_focused());
    keys::press(&mut harness, Key::Space);
    assert_eq!(*harness.state(), [false; 3]);
    assert!(button(&harness, "Returns").is_focused());
}

#[test]
fn a_click_shows_the_content_and_a_redraw_keeps_it_open() {
    let mut harness = accordion([false; 3]);
    button(&harness, "Care").click();
    harness.run();
    harness.run();
    assert_eq!(*harness.state(), [false, false, true]);
    harness.get_by_label("Wipe clean with a damp cloth.");
}

#[test]
fn each_button_is_a_tab_stop_and_tab_moves_into_open_content() {
    let mut harness = accordion([true, false, false]);
    harness.get_by_label("Before").focus();
    harness.run();
    let order = [
        "Shipping",
        "Read the shipping terms",
        "Returns",
        "Care",
        "After",
    ];
    for label in order {
        keys::press(&mut harness, Key::Tab);
        assert!(harness.get_by_label(label).is_focused(), "Tab reaches {label}");
    }
}

#[test]
fn the_content_is_indented_to_the_buttons_words() {
    let harness = accordion([true, false, false]);
    let shipping = button(&harness, "Shipping").rect();
    let words = harness
        .get_by_label("Orders leave the warehouse within two working days.")
        .rect();
    assert_eq!(words.left() - shipping.left(), 8.0 + 16.0 + 6.0);
    assert_eq!(words.top() - shipping.bottom(), 8.0, "the content's block padding");
}

#[test]
fn stacked_collapsibles_sit_flush_and_open_content_pushes_the_next_down() {
    let closed = accordion([false; 3]);
    let (shipping, returns) =
        (button(&closed, "Shipping").rect(), button(&closed, "Returns").rect());
    assert_eq!(returns.top(), shipping.bottom(), "an accordion has no gaps");
    let open = accordion([false, true, false]);
    let words = open
        .get_by_label("Return an unused item within thirty days for a refund.")
        .rect();
    assert_eq!(button(&open, "Care").rect().top() - words.bottom(), 8.0);
}
