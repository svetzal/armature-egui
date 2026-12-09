//! Organisms other than the data table, and the confirm dialog they open, observed through the accessibility tree.

#[path = "support/focus.rs"]
mod focus;
#[path = "support/keys.rs"]
mod keys;
#[path = "support/placeless.rs"]
mod placeless;
mod support;

use armature_egui::atoms::{self, ButtonVariant, MenuItem, Tone};
use armature_egui::molecules::{ConfirmDialog, ConfirmIntent};
use armature_egui::organisms::{
    ActionMenu, Dialog, Inspector, Sheet, Tabs, ToastGroup, ToastKind, panel,
};
use egui::accesskit::{HasPopup, Live};
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use keys::press;
use support::harness;

#[test]
fn panel_is_a_region_named_by_its_level_two_heading() {
    let harness = harness().build_ui(|ui| {
        panel(ui, "Usage", |_| (), |ui| ui.label("Nothing used yet."));
    });
    let region = harness.get_by_role_and_label(Role::Region, "Usage");
    let heading = region.get_by_role_and_label(Role::Heading, "Usage");
    assert_eq!(heading.accesskit_node().level(), Some(2));
    let contents = region.get_by_label("Nothing used yet.").rect();
    assert!(
        (contents.top() - heading.rect().bottom() - 16.0).abs() < 0.5,
        "contents start 16 points below the heading row"
    );
}

#[test]
fn panel_returns_what_its_actions_and_contents_return() {
    let mut harness = harness().build_ui_state(
        |ui, refreshed: &mut bool| {
            let (refresh, answer) = panel(
                ui,
                "Usage",
                |ui| atoms::button(ui, "Refresh", ButtonVariant::Secondary).clicked(),
                |_| 42,
            );
            assert_eq!(answer, 42);
            *refreshed |= refresh;
        },
        false,
    );
    let heading = harness.get_by_role_and_label(Role::Heading, "Usage").rect();
    let action = harness.get_by_role_and_label(Role::Button, "Refresh").rect();
    assert!(action.left() > heading.right(), "actions sit at the trailing edge");
    assert!((action.center().y - heading.center().y).abs() < 0.5, "{action:?} {heading:?}");
    harness.get_by_label("Refresh").click();
    harness.run();
    assert!(*harness.state());
}

#[test]
fn panels_side_by_side_settle_with_their_own_heading_rows() {
    let mut harness = harness().build_ui(|ui| {
        ui.columns(2, |columns| {
            panel(
                &mut columns[0],
                "Taller",
                |ui| atoms::button(ui, "Go", ButtonVariant::Primary),
                |ui| ui.label("First"),
            );
            panel(&mut columns[1], "Plain", |_| (), |ui| ui.label("Second"));
        });
    });
    harness.run();
    let plain = harness.get_by_role_and_label(Role::Heading, "Plain").rect();
    let second = harness.get_by_label("Second").rect();
    assert!(
        (second.top() - plain.bottom() - 16.0).abs() < 0.5,
        "each row keeps its own height"
    );
}

/// What the menu harness records: the items activated, in order.
type Activated = Vec<usize>;

/// A button before and after a menu of Rename, Archive (disabled), Restore,
/// and, in a group named "Danger", Remove… in the error tone.
fn menu_harness() -> Harness<'static, Activated> {
    harness().build_ui_state(
        |ui, activated: &mut Activated| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let chosen = ActionMenu::new("row", "Actions for Example 001")
                .item(MenuItem::new("Rename"))
                .item(MenuItem::new("Archive").disabled(true))
                .item(MenuItem::new("Restore"))
                .group("Danger")
                .item(MenuItem::new("Remove…").tone(Tone::Error))
                .show(ui)
                .inner;
            activated.extend(chosen);
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        Vec::new(),
    )
}

fn trigger<'h>(harness: &'h Harness<'_, Activated>) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::Button, "Actions for Example 001")
}

fn focused_item(harness: &Harness<'_, Activated>) -> Option<String> {
    focus::focused_label_with_role(harness, Role::MenuItem)
}

fn open_with(harness: &mut Harness<'_, Activated>, key: Key) {
    trigger(harness).focus();
    harness.run();
    press(harness, key);
}

#[test]
fn closed_menu_trigger_is_a_button_with_a_menu_popup_collapsed() {
    let harness = menu_harness();
    let node = trigger(&harness);
    assert_eq!(node.accesskit_node().has_popup(), Some(HasPopup::Menu));
    assert_eq!(node.accesskit_node().data().is_expanded(), Some(false));
    assert!(harness.query_by_role(Role::Menu).is_none());
}

#[test]
fn enter_space_and_down_open_the_menu_on_the_first_item() {
    for key in [Key::Enter, Key::Space, Key::ArrowDown] {
        let mut harness = menu_harness();
        open_with(&mut harness, key);
        assert_eq!(trigger(&harness).accesskit_node().data().is_expanded(), Some(true), "{key:?}");
        assert_eq!(focused_item(&harness).as_deref(), Some("Rename"), "{key:?}");
        assert!(harness.state().is_empty(), "{key:?} opens without activating");
    }
}

#[test]
fn up_opens_the_menu_on_the_last_item() {
    let mut harness = menu_harness();
    open_with(&mut harness, Key::ArrowUp);
    assert_eq!(focused_item(&harness).as_deref(), Some("Remove…"));
}

#[test]
fn open_menu_is_named_by_its_trigger_with_items_and_a_named_group() {
    let mut harness = menu_harness();
    open_with(&mut harness, Key::Enter);
    harness.get_by_role_and_label(Role::Menu, "Actions for Example 001");
    let items: Vec<_> = harness
        .query_all_by_role(Role::MenuItem)
        .map(|item| item.accesskit_node().label().unwrap_or_default())
        .collect();
    assert_eq!(items, ["Rename", "Archive", "Restore", "Remove…"]);
    let danger = harness.get_by_role_and_label(Role::Group, "Danger");
    danger.get_by_role_and_label(Role::MenuItem, "Remove…");
    assert!(harness.get_by_label("Archive").accesskit_node().is_disabled());
}

#[test]
fn down_and_up_move_through_every_item_and_wrap() {
    let mut harness = menu_harness();
    open_with(&mut harness, Key::Enter);
    let mut seen = Vec::new();
    for _ in 0..4 {
        press(&mut harness, Key::ArrowDown);
        seen.push(focused_item(&harness).unwrap_or_default());
    }
    assert_eq!(
        seen,
        ["Archive", "Restore", "Remove…", "Rename"],
        "disabled items are focusable"
    );
    press(&mut harness, Key::ArrowUp);
    assert_eq!(focused_item(&harness).as_deref(), Some("Remove…"));
}

#[test]
fn home_and_end_move_to_the_first_and_last_item() {
    let mut harness = menu_harness();
    open_with(&mut harness, Key::Enter);
    press(&mut harness, Key::End);
    assert_eq!(focused_item(&harness).as_deref(), Some("Remove…"));
    press(&mut harness, Key::Home);
    assert_eq!(focused_item(&harness).as_deref(), Some("Rename"));
}

#[test]
fn a_character_moves_to_the_next_item_starting_with_it() {
    let mut harness = menu_harness();
    open_with(&mut harness, Key::Enter);
    harness.event(egui::Event::Text("r".to_owned()));
    harness.run();
    assert_eq!(focused_item(&harness).as_deref(), Some("Restore"));
    harness.event(egui::Event::Text("R".to_owned()));
    harness.run();
    assert_eq!(focused_item(&harness).as_deref(), Some("Remove…"));
    harness.event(egui::Event::Text("r".to_owned()));
    harness.run();
    assert_eq!(focused_item(&harness).as_deref(), Some("Rename"), "the search wraps");
    harness.event(egui::Event::Text("z".to_owned()));
    harness.run();
    assert_eq!(focused_item(&harness).as_deref(), Some("Rename"), "no match stays put");
}

#[test]
fn enter_or_space_activates_the_item_closes_and_refocuses_the_trigger() {
    for key in [Key::Enter, Key::Space] {
        let mut harness = menu_harness();
        open_with(&mut harness, Key::Enter);
        press(&mut harness, Key::End);
        press(&mut harness, key);
        assert_eq!(harness.state(), &vec![3], "{key:?}");
        assert!(harness.query_by_role(Role::Menu).is_none(), "{key:?}");
        assert!(trigger(&harness).is_focused(), "{key:?}");
        assert_eq!(trigger(&harness).accesskit_node().data().is_expanded(), Some(false));
    }
}

#[test]
fn a_disabled_item_does_nothing_and_leaves_the_menu_open() {
    let mut harness = menu_harness();
    open_with(&mut harness, Key::Enter);
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().as_slice(), []);
    assert_eq!(focused_item(&harness).as_deref(), Some("Archive"));
    harness.get_by_label("Archive").click();
    harness.run();
    assert_eq!(harness.state().as_slice(), []);
    harness.get_by_role(Role::Menu);
}

#[test]
fn escape_closes_the_menu_and_returns_focus_to_the_trigger() {
    let mut harness = menu_harness();
    open_with(&mut harness, Key::Enter);
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::Escape);
    assert!(harness.query_by_role(Role::Menu).is_none());
    assert!(trigger(&harness).is_focused());
    assert_eq!(harness.state().as_slice(), []);
}

#[test]
fn tab_and_shift_tab_close_the_menu_and_move_on_from_the_trigger() {
    let mut harness = menu_harness();
    open_with(&mut harness, Key::Enter);
    press(&mut harness, Key::Tab);
    assert!(harness.query_by_role(Role::Menu).is_none());
    assert!(harness.get_by_label("After").is_focused());

    open_with(&mut harness, Key::Enter);
    press(&mut harness, Key::ArrowDown);
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(harness.query_by_role(Role::Menu).is_none());
    assert!(harness.get_by_label("Before").is_focused());
}

#[test]
fn a_click_opens_on_the_first_item_and_a_click_on_an_item_activates_it() {
    let mut harness = menu_harness();
    trigger(&harness).click();
    harness.run();
    assert_eq!(focused_item(&harness).as_deref(), Some("Rename"));
    harness.get_by_label("Restore").click();
    harness.run();
    assert_eq!(harness.state(), &vec![2]);
    assert!(harness.query_by_role(Role::Menu).is_none());
    assert!(trigger(&harness).is_focused());
}

#[test]
fn a_click_outside_closes_the_menu() {
    let mut harness = menu_harness();
    trigger(&harness).click();
    harness.run();
    // The menu opens below the trigger, over "After"; "Before" is above it.
    harness.get_by_label("Before").click();
    harness.run();
    assert!(harness.query_by_role(Role::Menu).is_none());
    assert_eq!(harness.state().as_slice(), []);
}

#[test]
fn a_text_trigger_shows_its_words_and_names_the_menu_with_them() {
    let mut harness = harness().build_ui(|ui| {
        let _ = ActionMenu::with_text("bulk", "Bulk actions")
            .item(MenuItem::new("Export"))
            .show(ui);
    });
    let words = harness.get_by_role_and_label(Role::Button, "Bulk actions");
    let icon = harness.get_by_role_and_label(Role::Button, "Bulk actions");
    assert!(words.rect().width() > icon.rect().height(), "words and a chevron, not a square");
    words.click();
    harness.run();
    harness.get_by_role_and_label(Role::Menu, "Bulk actions");
}

#[test]
fn an_icon_trigger_is_square() {
    let harness = harness().build_ui(|ui| {
        let _ = ActionMenu::new("row", "Actions").item(MenuItem::new("Export")).show(ui);
    });
    assert_eq!(trigger_size(&harness), egui::Vec2::splat(32.0));
}

fn trigger_size(harness: &Harness<'_, ()>) -> egui::Vec2 {
    harness.get_by_role_and_label(Role::Button, "Actions").rect().size()
}

#[test]
fn a_menu_without_room_below_opens_above_its_trigger_at_its_end_edge() {
    let mut harness = harness().build_ui(|ui| {
        ui.add_space(560.0);
        ui.horizontal(|ui| {
            ui.add_space(760.0);
            let _ = ActionMenu::new("row", "Actions")
                .item(MenuItem::new("Export everything as a spreadsheet"))
                .show(ui);
        });
    });
    harness.get_by_role_and_label(Role::Button, "Actions").click();
    harness.run();
    let trigger = harness.get_by_role_and_label(Role::Button, "Actions").rect();
    let menu = harness.get_by_role(Role::MenuItem).rect();
    assert!(menu.bottom() <= trigger.top(), "{menu:?} above {trigger:?}");
    assert!(menu.right() <= trigger.right() + 1.0, "{menu:?} ends at {trigger:?}");
}

#[test]
fn focus_moving_elsewhere_closes_the_menu() {
    let mut harness = menu_harness();
    open_with(&mut harness, Key::Enter);
    harness.get_by_label("Before").focus();
    harness.run();
    assert!(harness.query_by_role(Role::Menu).is_none());
}

/// The catalogue's trees: each row's menu has "Remove…", which asks first.
#[derive(Default)]
struct Trees {
    names: Vec<&'static str>,
    confirming: Option<&'static str>,
    status: String,
    background_clicks: usize,
}

fn trees_harness() -> Harness<'static, Trees> {
    let trees = Trees {
        names: vec!["Alder", "Birch", "Cedar"],
        ..Trees::default()
    };
    harness().build_ui_state(
        |ui, trees: &mut Trees| {
            let heading =
                ui.add(egui::Label::new("Trees").sense(egui::Sense::focusable_noninteractive()));
            for name in trees.names.clone() {
                ui.horizontal(|ui| {
                    ui.label(name);
                    let label = format!("Actions for {name}");
                    let menu = ActionMenu::new(name, &label)
                        .item(MenuItem::new("Remove…").tone(Tone::Error))
                        .show(ui);
                    if menu.inner == Some(0) {
                        trees.confirming = Some(name);
                    }
                });
            }
            if atoms::button(ui, "Restore the trees", ButtonVariant::Secondary).clicked() {
                trees.background_clicks += 1;
            }
            let title = format!("Remove {}?", trees.confirming.unwrap_or_default());
            let dialog = ConfirmDialog::new("confirm", &title, "Remove")
                .tone(Tone::Error)
                .return_focus(heading.id);
            let name = trees.confirming.unwrap_or_default();
            let intent = dialog.show(ui, trees.confirming.is_some(), |ui| {
                ui.label(format!("{name} leaves the list. You can restore the trees afterwards."))
            });
            match intent {
                Some(ConfirmIntent::Confirm) => {
                    trees.names.retain(|tree| *tree != name);
                    trees.status = format!("Removed {name}.");
                    trees.confirming = None;
                }
                Some(ConfirmIntent::Cancel) => {
                    trees.status = format!("Kept {name}.");
                    trees.confirming = None;
                }
                None => {}
            }
        },
        trees,
    )
}

fn ask_to_remove_birch(harness: &mut Harness<'_, Trees>) {
    harness.get_by_role_and_label(Role::Button, "Actions for Birch").focus();
    harness.run();
    press(harness, Key::Enter);
    press(harness, Key::Enter);
}

#[test]
fn opening_the_dialog_focuses_cancel_which_comes_before_confirm() {
    let mut harness = trees_harness();
    ask_to_remove_birch(&mut harness);
    let dialog = harness.get_by_role_and_label(Role::AlertDialog, "Remove Birch?");
    assert!(
        !dialog.accesskit_node().data().described_by().is_empty(),
        "the explanation describes it"
    );
    dialog.get_by_role_and_label(Role::Heading, "Remove Birch?");
    let cancel = harness.get_by_role_and_label(Role::Button, "Cancel");
    let confirm = harness.get_by_role_and_label(Role::Button, "Remove");
    assert!(cancel.is_focused());
    assert!(cancel.rect().right() < confirm.rect().left(), "Cancel comes first");
}

#[test]
fn tab_and_shift_tab_wrap_inside_the_dialog() {
    let mut harness = trees_harness();
    ask_to_remove_birch(&mut harness);
    let focused = |h: &Harness<'_, Trees>, name: &str| {
        h.get_by_role_and_label(Role::Button, name).is_focused()
    };
    press(&mut harness, Key::Tab);
    assert!(focused(&harness, "Remove"));
    press(&mut harness, Key::Tab);
    assert!(focused(&harness, "Cancel"), "Tab wraps to the first control");
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(focused(&harness, "Remove"), "Shift+Tab wraps to the last control");
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(focused(&harness, "Cancel"));
}

#[test]
fn the_page_behind_the_dialog_takes_no_input() {
    let mut harness = trees_harness();
    ask_to_remove_birch(&mut harness);
    harness.get_by_label("Restore the trees").click();
    harness.run();
    assert_eq!(harness.state().background_clicks, 0);
    harness.get_by_role_and_label(Role::AlertDialog, "Remove Birch?");
}

#[test]
fn escape_cancels_and_returns_focus_to_the_opener() {
    let mut harness = trees_harness();
    ask_to_remove_birch(&mut harness);
    press(&mut harness, Key::Escape);
    assert_eq!(harness.state().status, "Kept Birch.");
    assert!(harness.query_by_role(Role::AlertDialog).is_none());
    assert!(harness.get_by_role_and_label(Role::Button, "Actions for Birch").is_focused());
}

#[test]
fn cancel_keeps_the_tree_and_returns_focus_to_the_opener() {
    let mut harness = trees_harness();
    ask_to_remove_birch(&mut harness);
    press(&mut harness, Key::Space);
    assert_eq!(harness.state().names, ["Alder", "Birch", "Cedar"]);
    assert!(harness.get_by_role_and_label(Role::Button, "Actions for Birch").is_focused());
}

#[test]
fn confirm_removes_the_tree_and_focus_goes_to_the_named_return_target() {
    let mut harness = trees_harness();
    ask_to_remove_birch(&mut harness);
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().status, "Removed Birch.");
    assert_eq!(harness.state().names, ["Alder", "Cedar"]);
    assert!(harness.query_by_role(Role::AlertDialog).is_none());
    assert!(harness.get_by_label("Trees").is_focused(), "the opener is gone");
}

#[test]
fn a_dialog_can_name_its_cancel_action() {
    let harness = harness().build_ui(|ui| {
        let dialog =
            ConfirmDialog::new("leave", "Leave without saving?", "Leave").cancel_label("Stay");
        let _ = dialog.show(ui, true, |ui| ui.label("Your changes will be lost."));
    });
    harness.get_by_role_and_label(Role::Button, "Stay");
    harness.get_by_role_and_label(Role::Button, "Leave");
}

/// The application's flash: one message per kind, and the connection.
#[derive(Default)]
struct Flash {
    error: Option<String>,
    warning: Option<String>,
    success: Option<String>,
    info: Option<String>,
    disconnected: bool,
    cleared: Vec<ToastKind>,
}

impl Flash {
    fn slot(&mut self, kind: ToastKind) -> &mut Option<String> {
        match kind {
            ToastKind::Error => &mut self.error,
            ToastKind::Warning => &mut self.warning,
            ToastKind::Success => &mut self.success,
            ToastKind::Info => &mut self.info,
        }
    }
}

/// Seconds of egui input time per harness step.
const STEP: f32 = 0.5;

/// A "Before" button, the toast group, then an "After" button. Each step
/// advances egui's input time by half a second, within egui's click time.
fn toast_harness(flash: Flash) -> Harness<'static, Flash> {
    harness().with_step_dt(STEP).build_ui_state(
        |ui, flash: &mut Flash| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let group = ToastGroup::new("toasts")
                .message(ToastKind::Error, flash.error.as_deref())
                .message(ToastKind::Warning, flash.warning.as_deref())
                .message(ToastKind::Success, flash.success.as_deref())
                .message(ToastKind::Info, flash.info.as_deref())
                .disconnected(flash.disconnected);
            if let Some(kind) = group.show(ui) {
                *flash.slot(kind) = None;
                flash.cleared.push(kind);
            }
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        flash,
    )
}

fn saved() -> Flash {
    Flash {
        success: Some("Saved.".to_owned()),
        ..Flash::default()
    }
}

/// A harness that has settled with no toasts, then shows `flash` from the
/// next step, so the steps that follow count a toast's seconds exactly.
fn arriving(flash: Flash) -> Harness<'static, Flash> {
    let mut harness = toast_harness(Flash::default());
    *harness.state_mut() = flash;
    harness.step();
    harness
}

#[test]
fn both_live_regions_exist_before_any_toast_arrives() {
    let harness = toast_harness(Flash::default());
    let alerts = harness.get_by_role(Role::Alert);
    assert_eq!(alerts.accesskit_node().data().live(), Some(Live::Assertive));
    let statuses = harness.get_by_role(Role::Status);
    assert_eq!(statuses.accesskit_node().data().live(), Some(Live::Polite));
    assert!(harness.query_by_label("Dismiss").is_none());
}

#[test]
fn each_live_region_is_named_by_the_words_it_announces() {
    let harness = toast_harness(Flash {
        error: Some("Not saved.".to_owned()),
        success: Some("Saved.".to_owned()),
        info: Some("Two new records.".to_owned()),
        ..Flash::default()
    });
    let alerts = harness.get_by_role(Role::Alert).accesskit_node();
    assert_eq!(alerts.label().as_deref(), Some("Error Not saved."));
    let statuses = harness.get_by_role(Role::Status).accesskit_node();
    assert_eq!(statuses.label().as_deref(), Some("Success Saved. Two new records."));
}

#[test]
fn an_empty_live_region_has_no_name() {
    let harness = toast_harness(Flash::default());
    assert_eq!(harness.get_by_role(Role::Alert).accesskit_node().label(), None);
    assert_eq!(harness.get_by_role(Role::Status).accesskit_node().label(), None);
}

#[test]
fn toasts_stack_by_kind_with_errors_in_the_alert_region() {
    let harness = toast_harness(Flash {
        error: Some("Not saved.".to_owned()),
        warning: Some("Check the dates.".to_owned()),
        success: Some("Saved.".to_owned()),
        info: Some("Two new records.".to_owned()),
        ..Flash::default()
    });
    harness.get_by_role(Role::Alert).get_by_label("Not saved.");
    let statuses = harness.get_by_role(Role::Status);
    let order: Vec<f32> = ["Check the dates.", "Saved.", "Two new records."]
        .iter()
        .map(|words| statuses.get_by_label(words).rect().top())
        .collect();
    assert!(harness.get_by_role_and_label(Role::Label, "Not saved.").rect().top() < order[0]);
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "warning, success, info");
    assert_eq!(harness.query_all_by_role_and_label(Role::Button, "Dismiss").count(), 4);
}

#[test]
fn the_stack_sits_in_the_top_trailing_corner() {
    let harness = toast_harness(saved());
    let dismiss = harness.get_by_label("Dismiss").rect();
    assert!(dismiss.top() < 100.0, "{dismiss:?}");
    assert!(
        (800.0 - 28.0 - dismiss.right() - 9.0).abs() < 1.0,
        "{dismiss:?} inside the corner"
    );
}

#[test]
fn a_toast_never_takes_the_focus() {
    let mut harness = toast_harness(Flash::default());
    harness.get_by_label("Before").focus();
    harness.run();
    harness.state_mut().success = Some("Saved.".to_owned());
    harness.run();
    assert!(harness.get_by_label("Before").is_focused());
}

#[test]
fn dismissing_from_the_button_clears_the_kind_and_returns_the_focus() {
    let mut harness = toast_harness(saved());
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Dismiss").is_focused(), "the button is the next Tab stop");
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().cleared, [ToastKind::Success]);
    assert!(harness.query_by_role_and_label(Role::Label, "Saved.").is_none());
    assert!(harness.get_by_label("Before").is_focused());
}

#[test]
fn a_focused_dismiss_keeps_the_focus_when_toasts_arrive_above_it() {
    let mut harness = toast_harness(saved());
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    let flash = harness.state_mut();
    flash.error = Some("Not saved.".to_owned());
    flash.warning = Some("Saving slowly.".to_owned());
    harness.run();
    harness.run();
    let focused = focus::focused(&harness).expect("one Dismiss keeps the focus");
    assert_eq!(focused.accesskit_node().role(), Role::Button);
    assert_eq!(focused.accesskit_node().label().as_deref(), Some("Dismiss"));
    let saved = harness.get_by_role_and_label(Role::Label, "Saved.").rect();
    assert!(focused.rect().top() < saved.bottom() && focused.rect().bottom() > saved.top());
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().cleared, [ToastKind::Success], "the success toast's button");
    assert!(harness.get_by_label("Before").is_focused());
}

#[test]
fn a_click_on_dismiss_clears_the_toast() {
    let mut harness = toast_harness(saved());
    harness.get_by_label("Dismiss").click();
    harness.run();
    assert_eq!(harness.state().cleared, [ToastKind::Success]);
}

#[test]
fn a_toast_other_than_an_error_dismisses_itself_after_eight_seconds() {
    let mut harness = arriving(Flash {
        error: Some("Not saved.".to_owned()),
        ..saved()
    });
    harness.run_steps(14);
    assert!(
        harness.query_by_role_and_label(Role::Label, "Saved.").is_some(),
        "still showing within 8 seconds"
    );
    harness.run_steps(4);
    assert!(harness.query_by_role_and_label(Role::Label, "Saved.").is_none());
    assert_eq!(harness.state().cleared, [ToastKind::Success]);
    harness.run_steps(60);
    assert!(
        harness.query_by_role_and_label(Role::Label, "Not saved.").is_some(),
        "an error stays"
    );
}

#[test]
fn focus_in_a_toast_pauses_its_time() {
    let mut harness = arriving(saved());
    harness.get_by_label("Dismiss").focus();
    harness.run_steps(40);
    assert!(harness.query_by_role_and_label(Role::Label, "Saved.").is_some());
    harness.key_press(Key::Tab);
    harness.run_steps(18);
    assert!(
        harness.query_by_role_and_label(Role::Label, "Saved.").is_none(),
        "the time resumes once focus leaves"
    );
}

#[test]
fn the_pointer_over_a_toast_pauses_its_time() {
    let mut harness = arriving(saved());
    harness.get_by_role_and_label(Role::Label, "Saved.").hover();
    harness.run_steps(40);
    assert!(harness.query_by_role_and_label(Role::Label, "Saved.").is_some());
}

#[test]
fn a_new_message_of_a_kind_replaces_it_and_restarts_its_time() {
    let mut harness = arriving(saved());
    harness.run_steps(12);
    harness.state_mut().success = Some("Saved again.".to_owned());
    harness.run_steps(12);
    assert!(harness.query_by_role_and_label(Role::Label, "Saved.").is_none());
    assert!(
        harness.query_by_role_and_label(Role::Label, "Saved again.").is_some(),
        "its time restarted"
    );
    assert_eq!(harness.state().cleared, []);
}

#[test]
fn the_connection_toast_shows_while_disconnected_without_a_button() {
    let mut harness = toast_harness(Flash {
        disconnected: true,
        ..Flash::default()
    });
    let alerts = harness.get_by_role(Role::Alert);
    alerts.get_by_label("Connection lost");
    alerts.get_by_label("Reconnecting…");
    assert_eq!(
        alerts.accesskit_node().label().as_deref(),
        Some("Warning Connection lost Reconnecting…")
    );
    assert!(harness.query_by_label("Dismiss").is_none());
    harness.run_steps(60);
    assert!(
        harness.query_by_label("Connection lost").is_some(),
        "it leaves only on reconnection"
    );
    harness.state_mut().disconnected = false;
    harness.run();
    assert!(harness.query_by_label("Connection lost").is_none());
}

#[test]
fn at_a_narrow_window_the_stack_spans_the_width_inside_the_gutter() {
    let harness = Harness::builder()
        .with_size(egui::vec2(400.0, 600.0))
        .with_context_setup(|ctx| {
            armature_egui::foundations::install(ctx, armature_egui::foundations::Theme::default());
        })
        .build_ui(|ui| {
            let _ = ToastGroup::new("toasts")
                .message(ToastKind::Info, Some("Two new records."))
                .show(ui);
        });
    let dismiss = harness.get_by_label("Dismiss").rect();
    assert!((400.0 - 16.0 - dismiss.right() - 9.0).abs() < 1.0, "{dismiss:?}");
    let words = harness.get_by_role_and_label(Role::Label, "Two new records.").rect();
    assert!(words.left() < 16.0 + 9.0 + 3.0 + 14.0 + 1.0, "{words:?} starts at the gutter");
}

/// A record the dialog renames, opened by "Rename", and what happened.
#[derive(Default)]
struct Renaming {
    open: bool,
    name: String,
    saved: Vec<String>,
    background_clicks: usize,
    /// Draw the "Rename" opener; turned off to remove it while the dialog is open.
    opener: bool,
    /// Draw a text control in the dialog.
    with_field: bool,
}

fn rename_harness(with_field: bool) -> Harness<'static, Renaming> {
    harness().build_ui_state(
        |ui, state: &mut Renaming| {
            let heading =
                ui.add(egui::Label::new("Records").sense(egui::Sense::focusable_noninteractive()));
            // The opener has its own id, so removing it gives no other
            // widget its automatic id.
            let opened = state.opener
                && ui
                    .push_id("rename", |ui| atoms::button(ui, "Rename", ButtonVariant::Secondary))
                    .inner
                    .clicked();
            if opened {
                state.open = true;
            }
            if atoms::button(ui, "Elsewhere", ButtonVariant::Secondary).clicked() {
                state.background_clicks += 1;
            }
            let with_field = state.with_field;
            let shown = Dialog::new("rename", "Rename the record")
                .return_focus(heading.id)
                .show_with_actions(
                    ui,
                    state.open,
                    |ui| {
                        ui.label("The new name shows everywhere.");
                        if with_field {
                            ui.add(egui::TextEdit::singleline(&mut state.name).hint_text("Name"));
                        }
                    },
                    |ui| {
                        let cancel =
                            atoms::button(ui, "Cancel", ButtonVariant::Secondary).clicked();
                        let save = atoms::button(ui, "Save", ButtonVariant::Primary).clicked();
                        (cancel, save)
                    },
                );
            if let Some(((), (cancel, save))) = shown.inner {
                if save {
                    state.saved.push(state.name.clone());
                }
                if cancel || save {
                    state.open = false;
                }
            }
            if shown.close {
                state.open = false;
            }
        },
        Renaming {
            opener: true,
            with_field,
            ..Renaming::default()
        },
    )
}

fn open_rename(harness: &mut Harness<'_, Renaming>) {
    harness.get_by_label("Rename").focus();
    harness.run();
    press(harness, Key::Enter);
}

fn focused_label<State>(harness: &Harness<'_, State>) -> Option<String> {
    focus::focused(harness)
        .and_then(|node| node.accesskit_node().label().or_else(|| node.accesskit_node().value()))
}

#[test]
fn dialog_is_modal_and_named_by_its_title_with_a_close_button() {
    let mut harness = rename_harness(true);
    open_rename(&mut harness);
    let dialog = harness.get_by_role_and_label(Role::Dialog, "Rename the record");
    assert!(dialog.accesskit_node().data().is_modal());
    dialog.get_by_role_and_label(Role::Heading, "Rename the record");
    let close = dialog.get_by_role_and_label(Role::Button, "Close");
    let save = harness.get_by_label("Save").rect();
    let cancel = harness.get_by_label("Cancel").rect();
    assert!(cancel.right() < save.left(), "actions in reading order");
    let close = close.rect();
    assert!(
        (close.right() - save.right()).abs() < 1.0,
        "{close:?} and {save:?} end together"
    );
}

#[test]
fn opening_focuses_the_first_control_after_the_title_bar() {
    let mut harness = rename_harness(true);
    open_rename(&mut harness);
    assert!(harness.get_by_role(Role::TextInput).is_focused());
}

#[test]
fn opening_focuses_close_when_nothing_follows_it() {
    let harness = harness().build_ui(|ui| {
        let _ = Dialog::new("about", "About").show(ui, true, |ui| ui.label("Version 1."));
    });
    assert!(harness.get_by_role_and_label(Role::Button, "Close").is_focused());
}

#[test]
fn opening_focuses_the_named_widget() {
    let harness = harness().build_ui(|ui| {
        let target = egui::Id::unique("second");
        let _ = Dialog::new("pick", "Pick one").initial_focus(target).show(ui, true, |ui| {
            atoms::button(ui, "First", ButtonVariant::Secondary);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(80.0, 32.0), egui::Sense::hover());
            let second = ui.interact(rect, target, egui::Sense::click());
            second.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, "Second"));
        });
    });
    assert!(harness.get_by_label("Second").is_focused());
}

#[test]
fn tab_and_shift_tab_wrap_inside_the_dialog_and_the_page_takes_no_input() {
    let mut harness = rename_harness(true);
    open_rename(&mut harness);
    let mut seen = Vec::new();
    for _ in 0..4 {
        press(&mut harness, Key::Tab);
        seen.push(focused_label(&harness).unwrap_or_default());
    }
    assert_eq!(seen, ["Cancel", "Save", "Close", ""], "wraps to Close, then the text input");
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Close"));
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_label(&harness).as_deref(), Some("Save"), "Shift+Tab wraps to the last");
    harness.get_by_label("Elsewhere").click();
    harness.run();
    assert_eq!(harness.state().background_clicks, 0);
}

#[test]
fn escape_and_close_ask_to_close_and_focus_returns_to_the_opener() {
    for how in ["Escape", "Close"] {
        let mut harness = rename_harness(false);
        open_rename(&mut harness);
        if how == "Escape" {
            harness.key_press(Key::Escape);
        } else {
            harness.get_by_label("Close").click();
        }
        harness.run();
        assert!(harness.query_by_role(Role::Dialog).is_none(), "{how}");
        assert!(harness.get_by_label("Rename").is_focused(), "{how}");
    }
}

#[test]
fn an_action_finishes_the_task_and_focus_goes_to_the_named_target_when_the_opener_is_gone() {
    let mut harness = rename_harness(true);
    open_rename(&mut harness);
    harness.get_by_role(Role::TextInput).type_text("Alder");
    harness.run();
    harness.state_mut().opener = false;
    harness.get_by_label("Save").click();
    harness.run();
    assert_eq!(harness.state().saved, ["Alder"]);
    assert!(harness.query_by_role(Role::Dialog).is_none());
    assert!(harness.get_by_label("Records").is_focused());
}

#[derive(Default)]
struct Browsing {
    selected: Option<&'static str>,
    filters_open: bool,
    evergreen: bool,
    applied: usize,
}

const SHEET_TREES: [&str; 3] = ["Alder", "Birch", "Cedar"];

/// The catalogue's sheet example: each tree opens a non-modal sheet beside
/// the list, and Filters opens a modal sheet.
fn sheet_harness() -> Harness<'static, Browsing> {
    harness().with_size(egui::vec2(1000.0, 600.0)).build_ui_state(
        |ui, state: &mut Browsing| {
            for tree in SHEET_TREES {
                if atoms::button(ui, tree, ButtonVariant::Secondary).clicked() {
                    state.selected = Some(tree);
                }
            }
            if atoms::button(ui, "Filters", ButtonVariant::Primary).clicked() {
                state.filters_open = true;
            }
            let shown = Sheet::new("tree", state.selected.unwrap_or("Tree")).modal(false).show(
                ui,
                state.selected.is_some(),
                |ui| {
                    ui.label("One of three example trees.");
                    atoms::button(ui, "Read more", ButtonVariant::Secondary);
                },
            );
            if shown.close {
                state.selected = None;
            }
            let shown = Sheet::new("filters", "Filters").show_with_actions(
                ui,
                state.filters_open,
                |ui| ui.checkbox(&mut state.evergreen, "Evergreen only"),
                |ui| atoms::button(ui, "Apply", ButtonVariant::Primary).clicked(),
            );
            if shown.inner.is_some_and(|(_, applied)| applied) {
                state.applied += 1;
                state.filters_open = false;
            }
            if shown.close {
                state.filters_open = false;
            }
        },
        Browsing::default(),
    )
}

fn activate(harness: &mut Harness<'_, Browsing>, label: &str) {
    harness.get_by_label(label).focus();
    harness.run();
    press(harness, Key::Enter);
}

fn tab(harness: &mut Harness<'_, Browsing>, modifiers: Modifiers) -> Option<String> {
    keys::press_with(harness, modifiers, Key::Tab);
    focused_label(harness)
}

#[test]
fn sheet_is_a_dialog_the_full_height_of_the_window_at_its_trailing_edge() {
    let mut harness = sheet_harness();
    activate(&mut harness, "Alder");
    let sheet = harness.get_by_role_and_label(Role::Dialog, "Alder");
    assert!(!sheet.accesskit_node().data().is_modal());
    sheet.get_by_role_and_label(Role::Heading, "Alder");
    let close = sheet.get_by_role_and_label(Role::Button, "Close").rect();
    let read_more = sheet.get_by_label("Read more").rect();
    let edge = read_more.left() - 20.0;
    assert!((edge - 520.0).abs() < 1.0, "480 wide at the trailing edge, not {edge}");
    assert!((close.right() - 980.0).abs() < 1.0, "{close:?} sits inside the panel space");
    assert!(read_more.top() > close.bottom() + 20.0, "contents start under the title bar");
}

#[test]
fn non_modal_sheet_leaves_the_focus_and_follows_a_new_selection() {
    let mut harness = sheet_harness();
    activate(&mut harness, "Alder");
    assert_eq!(focused_label(&harness).as_deref(), Some("Alder"));
    activate(&mut harness, "Cedar");
    harness.get_by_role_and_label(Role::Dialog, "Cedar");
    assert!(harness.query_by_role_and_label(Role::Dialog, "Alder").is_none());
}

#[test]
fn non_modal_sheet_lets_tab_leave_it_in_the_page_order() {
    let mut harness = sheet_harness();
    activate(&mut harness, "Alder");
    harness.get_by_label("Filters").focus();
    harness.run();
    assert_eq!(tab(&mut harness, Modifiers::NONE).as_deref(), Some("Close"));
    assert_eq!(tab(&mut harness, Modifiers::NONE).as_deref(), Some("Read more"));
    let after = tab(&mut harness, Modifiers::NONE);
    assert_ne!(after.as_deref(), Some("Close"), "Tab does not wrap inside the sheet");
    harness.get_by_label("Close").focus();
    harness.run();
    assert_eq!(tab(&mut harness, Modifiers::SHIFT).as_deref(), Some("Filters"));
}

#[test]
fn escape_closes_a_non_modal_sheet_only_while_the_focus_is_in_it() {
    let mut harness = sheet_harness();
    activate(&mut harness, "Birch");
    press(&mut harness, Key::Escape);
    assert_eq!(harness.state().selected, Some("Birch"), "the focus was in the page");
    harness.get_by_label("Read more").focus();
    harness.run();
    press(&mut harness, Key::Escape);
    harness.run();
    assert_eq!(harness.state().selected, None);
    assert_eq!(focused_label(&harness).as_deref(), Some("Birch"), "back to the opener");
}

#[test]
fn closing_a_non_modal_sheet_leaves_a_focus_that_is_elsewhere() {
    let mut harness = sheet_harness();
    activate(&mut harness, "Alder");
    harness.get_by_label("Close").focus();
    harness.run();
    harness.get_by_label("Cedar").focus();
    harness.run();
    harness.state_mut().selected = None;
    harness.run();
    harness.run();
    assert_eq!(focused_label(&harness).as_deref(), Some("Cedar"));
}

#[test]
fn modal_sheet_dims_the_page_holds_the_focus_and_gives_it_back() {
    let mut harness = sheet_harness();
    activate(&mut harness, "Filters");
    let sheet = harness.get_by_role_and_label(Role::Dialog, "Filters");
    assert!(sheet.accesskit_node().data().is_modal());
    assert_eq!(focused_label(&harness).as_deref(), Some("Evergreen only"));
    assert_eq!(tab(&mut harness, Modifiers::NONE).as_deref(), Some("Apply"));
    assert_eq!(tab(&mut harness, Modifiers::NONE).as_deref(), Some("Close"));
    assert_eq!(tab(&mut harness, Modifiers::SHIFT).as_deref(), Some("Apply"));
    harness.get_by_label("Alder").click();
    harness.run();
    assert_eq!(harness.state().selected, None, "the page takes no input");
    press(&mut harness, Key::Escape);
    harness.run();
    assert!(!harness.state().filters_open);
    assert_eq!(focused_label(&harness).as_deref(), Some("Filters"));
}

#[test]
fn modal_sheet_actions_finish_the_task() {
    let mut harness = sheet_harness();
    activate(&mut harness, "Filters");
    harness.get_by_label("Apply").click();
    harness.run();
    assert_eq!(harness.state().applied, 1);
    assert!(!harness.state().filters_open);
}

#[test]
fn modal_sheet_focuses_the_named_widget_and_names_close_as_asked() {
    let harness = harness().build_ui(|ui| {
        let target = egui::Id::unique("later");
        let _ = Sheet::new("pick", "Pick one").close_label("Done").initial_focus(target).show(
            ui,
            true,
            |ui| {
                atoms::button(ui, "First", ButtonVariant::Secondary);
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(80.0, 32.0), egui::Sense::hover());
                let later = ui.interact(rect, target, egui::Sense::click());
                later.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, "Later"));
            },
        );
    });
    harness.get_by_role_and_label(Role::Button, "Done");
    assert!(harness.get_by_label("Later").is_focused());
}

struct Inspecting {
    open: bool,
    opener: bool,
}

#[test]
fn non_modal_sheet_gives_the_focus_to_return_focus_when_the_opener_is_gone() {
    let mut harness = harness().build_ui_state(
        |ui, state: &mut Inspecting| {
            let heading =
                ui.add(egui::Label::new("Photos").sense(egui::Sense::focusable_noninteractive()));
            let opened = state.opener
                && ui
                    .push_id("inspect", |ui| atoms::button(ui, "Inspect", ButtonVariant::Secondary))
                    .inner
                    .clicked();
            state.open |= opened;
            let shown = Sheet::new("photo", "Photo").modal(false).return_focus(heading.id).show(
                ui,
                state.open,
                |ui| ui.label("Taken in May."),
            );
            if shown.close {
                state.open = false;
            }
        },
        Inspecting {
            open: false,
            opener: true,
        },
    );
    harness.get_by_label("Inspect").focus();
    harness.run();
    press(&mut harness, Key::Enter);
    harness.get_by_label("Close").focus();
    harness.run();
    harness.state_mut().opener = false;
    harness.run();
    harness.get_by_label("Close").click();
    harness.run();
    harness.run();
    assert!(!harness.state().open);
    assert_eq!(focused_label(&harness).as_deref(), Some("Photos"));
}

struct Tabbing {
    tab: usize,
    tree: usize,
    refreshed: usize,
    /// A notice the application shows above the tabs.
    notice: bool,
}

const RECORD_TABS: [&str; 3] = ["Overview", "Growth", "Notes"];

/// The catalogue's tabs example: a Refresh button, a row of tabs, and a
/// vertical tab list of trees.
fn tabs_harness() -> Harness<'static, Tabbing> {
    harness().build_ui_state(
        |ui, state: &mut Tabbing| {
            if state.notice {
                ui.label("Two records changed.");
            }
            if atoms::button(ui, "Refresh", ButtonVariant::Secondary).clicked() {
                state.refreshed += 1;
            }
            let refreshed = state.refreshed;
            let shown = Tabs::new("record", "Example record", &RECORD_TABS, state.tab).show(
                ui,
                |ui, index| match index {
                    0 => {
                        ui.label(format!("Refreshed {refreshed} times."));
                    }
                    1 => {
                        atoms::link(ui, "Read about growth");
                    }
                    _ => {
                        ui.label("No notes yet.");
                    }
                },
            );
            if let Some(chosen) = shown.chosen {
                state.tab = chosen;
            }
            let shown = Tabs::new("trees", "Trees", &SHEET_TREES, state.tree).vertical().show(
                ui,
                |ui, index| {
                    ui.label(format!("{} is one of three example trees.", SHEET_TREES[index]));
                },
            );
            if let Some(chosen) = shown.chosen {
                state.tree = chosen;
            }
        },
        Tabbing {
            tab: 0,
            tree: 0,
            refreshed: 0,
            notice: false,
        },
    )
}

/// The focused tab's words; `None` when the focus is not on a tab.
fn focused_tab<State>(harness: &Harness<'_, State>) -> Option<String> {
    focus::focused_label_with_role(harness, Role::Tab)
}

fn key(harness: &mut Harness<'_, Tabbing>, key: Key) -> Option<String> {
    press(harness, key);
    focused_tab(harness)
}

fn tab_named<'h, State>(harness: &'h Harness<'_, State>, words: &'h str) -> egui_kittest::Node<'h> {
    harness.get_by_role_and_label(Role::Tab, words)
}

#[test]
fn tabs_are_a_named_tablist_whose_selected_tab_controls_its_labelled_panel() {
    let harness = tabs_harness();
    let list = harness.get_by_role_and_label(Role::TabList, "Example record");
    assert_eq!(
        list.accesskit_node().data().orientation(),
        Some(egui::accesskit::Orientation::Horizontal)
    );
    let overview = list.get_by_role_and_label(Role::Tab, "Overview");
    assert_eq!(overview.accesskit_node().data().is_selected(), Some(true));
    assert_eq!(
        list.get_by_role_and_label(Role::Tab, "Growth")
            .accesskit_node()
            .data()
            .is_selected(),
        Some(false)
    );
    let panels: Vec<_> = harness.get_all_by_role(Role::TabPanel).collect();
    assert_eq!(panels.len(), 2, "one panel for each tab list");
    let panel = &panels[0];
    let panel_id = panel.accesskit_node().locate().0;
    assert_eq!(overview.accesskit_node().data().controls(), [panel_id]);
    let overview_id = overview.accesskit_node().locate().0;
    assert_eq!(panel.accesskit_node().data().labelled_by(), [overview_id]);
    panel.get_by_label("Refreshed 0 times.");
    assert!(harness.query_by_label("Read about growth").is_none(), "only the selected panel");
    let trees = harness.get_by_role_and_label(Role::TabList, "Trees");
    assert_eq!(
        trees.accesskit_node().data().orientation(),
        Some(egui::accesskit::Orientation::Vertical)
    );
}

#[test]
fn tabs_sit_above_their_panel_and_a_vertical_list_stands_at_its_leading_edge() {
    let harness = tabs_harness();
    let overview = tab_named(&harness, "Overview").rect();
    let growth = tab_named(&harness, "Growth").rect();
    assert!((growth.left() - overview.right()).abs() < 0.5, "tabs touch in a row");
    let words = harness.get_by_label("Refreshed 0 times.").rect();
    assert!((words.top() - overview.bottom() - 17.0).abs() < 0.5, "the line, then 16 points");
    let alder = tab_named(&harness, "Alder").rect();
    let birch = tab_named(&harness, "Birch").rect();
    let cedar = tab_named(&harness, "Cedar").rect();
    assert!((birch.top() - alder.bottom()).abs() < 0.5, "tabs stack");
    assert!((alder.width() - cedar.width()).abs() < 0.5, "as wide as the list");
    let words = harness.get_by_label("Alder is one of three example trees.").rect();
    assert!((words.left() - alder.right() - 17.0).abs() < 0.5, "the line, then 16 points");
}

#[test]
fn the_tab_list_is_one_tab_stop_and_tab_moves_into_the_panel() {
    let mut harness = tabs_harness();
    harness.get_by_label("Refresh").focus();
    harness.run();
    assert_eq!(key(&mut harness, Key::Tab).as_deref(), Some("Overview"));
    key(&mut harness, Key::Tab);
    let panel = harness.get_all_by_role(Role::TabPanel).next().map(|panel| panel.is_focused());
    assert_eq!(panel, Some(true), "the panel takes the focus");
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_tab(&harness).as_deref(), Some("Overview"));
}

#[test]
fn arrows_move_the_focus_and_wrap_without_selecting() {
    let mut harness = tabs_harness();
    tab_named(&harness, "Overview").focus();
    harness.run();
    assert_eq!(key(&mut harness, Key::ArrowRight).as_deref(), Some("Growth"));
    assert_eq!(key(&mut harness, Key::ArrowRight).as_deref(), Some("Notes"));
    assert_eq!(key(&mut harness, Key::ArrowRight).as_deref(), Some("Overview"));
    assert_eq!(key(&mut harness, Key::ArrowLeft).as_deref(), Some("Notes"));
    assert_eq!(key(&mut harness, Key::Home).as_deref(), Some("Overview"));
    assert_eq!(key(&mut harness, Key::End).as_deref(), Some("Notes"));
    assert_eq!(key(&mut harness, Key::ArrowDown).as_deref(), Some("Notes"), "Down stays");
    assert_eq!(harness.state().tab, 0, "moving the focus does not select");
    key(&mut harness, Key::Tab);
    assert!(
        harness
            .get_all_by_role(Role::TabPanel)
            .next()
            .is_some_and(|panel| panel.is_focused())
    );
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert_eq!(focused_tab(&harness).as_deref(), Some("Overview"), "back on the selected tab");
}

#[test]
fn enter_or_space_selects_the_focused_tab_and_the_focus_stays_on_it() {
    let mut harness = tabs_harness();
    tab_named(&harness, "Overview").focus();
    harness.run();
    key(&mut harness, Key::ArrowRight);
    key(&mut harness, Key::Enter);
    assert_eq!(harness.state().tab, 1);
    harness.get_by_label("Read about growth");
    assert_eq!(focused_tab(&harness).as_deref(), Some("Growth"));
    key(&mut harness, Key::ArrowRight);
    assert_eq!(key(&mut harness, Key::Space).as_deref(), Some("Notes"));
    assert_eq!(harness.state().tab, 2);
    harness.state_mut().refreshed += 1;
    harness.run();
    assert_eq!(focused_tab(&harness).as_deref(), Some("Notes"), "across a redraw");
}

#[test]
fn a_focused_tab_keeps_the_focus_when_the_page_redraws_around_it() {
    let mut harness = tabs_harness();
    tab_named(&harness, "Overview").focus();
    harness.run();
    key(&mut harness, Key::ArrowRight);
    assert_eq!(focused_tab(&harness).as_deref(), Some("Growth"));
    let state = harness.state_mut();
    state.refreshed += 1;
    state.notice = true;
    harness.run();
    harness.run();
    assert_eq!(focused_tab(&harness).as_deref(), Some("Growth"), "not selected, still focused");
    assert_eq!(harness.state().tab, 0);
    key(&mut harness, Key::Enter);
    assert_eq!(harness.state().tab, 1, "the keys go on from the focused tab");
}

#[test]
fn clicking_a_tab_selects_it() {
    let mut harness = tabs_harness();
    tab_named(&harness, "Notes").click();
    harness.run();
    assert_eq!(harness.state().tab, 2);
    harness.get_by_label("No notes yet.");
}

#[test]
fn a_vertical_tab_list_moves_with_up_and_down() {
    let mut harness = tabs_harness();
    tab_named(&harness, "Alder").focus();
    harness.run();
    assert_eq!(key(&mut harness, Key::ArrowDown).as_deref(), Some("Birch"));
    assert_eq!(key(&mut harness, Key::ArrowUp).as_deref(), Some("Alder"));
    assert_eq!(key(&mut harness, Key::ArrowUp).as_deref(), Some("Cedar"));
    assert_eq!(key(&mut harness, Key::ArrowRight).as_deref(), Some("Cedar"), "Right stays");
    key(&mut harness, Key::Enter);
    assert_eq!(harness.state().tree, 2);
}

#[test]
fn tabs_select_the_last_tab_past_the_end_and_show_nothing_without_tabs() {
    let harness = harness().build_ui(|ui| {
        let shown = Tabs::new("past", "Past", &["One", "Two"], 9).show(ui, |_, index| index);
        assert_eq!(shown.inner, Some(1));
        let none = Tabs::new("none", "None", &[], 0).show(ui, |_, index| index);
        assert_eq!(none.inner, None);
    });
    let two = tab_named(&harness, "Two");
    assert_eq!(two.accesskit_node().data().is_selected(), Some(true));
}

/// "Before", an inspector titled "Tree details" holding an "Edit" button,
/// and "After". The state asks the inspector to take the focus.
fn inspector_harness() -> Harness<'static, bool> {
    harness().build_ui_state(
        |ui, focus: &mut bool| {
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            Inspector::new("details", "Tree details")
                .focus(std::mem::take(focus))
                .show(ui, |ui| atoms::button(ui, "Edit", ButtonVariant::Secondary));
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        false,
    )
}

#[test]
fn an_inspector_is_a_complementary_landmark_named_by_its_level_two_heading() {
    let harness = inspector_harness();
    let region = harness.get_by_role(Role::Complementary);
    let heading = harness.get_by_role_and_label(Role::Heading, "Tree details");
    assert_eq!(heading.accesskit_node().level(), Some(2));
    let names: Vec<_> = region.accesskit_node().labelled_by().map(|node| node.id()).collect();
    assert_eq!(names, [heading.accesskit_node().id()]);
    assert_eq!(region.accesskit_node().live(), Live::Off, "never a live region");
    region.get_by_role_and_label(Role::Button, "Edit");
}

#[test]
fn an_inspector_is_no_tab_stop_until_asked_to_take_the_focus() {
    let mut harness = inspector_harness();
    harness.get_by_label("Before").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Edit").is_focused(), "Tab passes the region");
    *harness.state_mut() = true;
    harness.run();
    assert!(harness.get_by_role(Role::Complementary).is_focused());
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Edit").is_focused(), "Tab goes on into the details");
}

/// Assert that every node in `harness` has a place on screen.
fn assert_placed<State>(harness: &Harness<'_, State>, what: &str) {
    let found = placeless::placeless(harness);
    assert!(
        found.is_empty(),
        "{what}: nodes without a place on screen:\n{}",
        found.join("\n")
    );
}

#[test]
fn every_node_of_an_open_menu_dialog_sheet_tab_set_and_toast_has_a_place_on_screen() {
    let mut menu = menu_harness();
    open_with(&mut menu, Key::Enter);
    assert_placed(&menu, "open menu");
    let mut confirm = trees_harness();
    ask_to_remove_birch(&mut confirm);
    assert_placed(&confirm, "confirm dialog");
    let mut dialog = rename_harness(true);
    open_rename(&mut dialog);
    assert_placed(&dialog, "dialog");
    let mut sheets = sheet_harness();
    activate(&mut sheets, "Birch");
    assert_placed(&sheets, "non-modal sheet");
    activate(&mut sheets, "Filters");
    assert_placed(&sheets, "modal sheet");
    assert_placed(&tabs_harness(), "tabs");
    let toasts = arriving(Flash {
        error: Some("Not saved.".to_owned()),
        disconnected: true,
        ..saved()
    });
    assert_placed(&toasts, "toasts");
}

#[test]
fn a_toast_shows_its_tone_icon_and_its_tone_words_are_parameters() {
    use armature_egui::molecules::NoticeWords;
    let harness = harness().build_ui(|ui| {
        let words = NoticeWords {
            success: "Réussite",
            ..NoticeWords::ENGLISH
        };
        let _ = ToastGroup::new("toasts")
            .message(ToastKind::Success, Some("Enregistré."))
            .tone_words(words)
            .show(ui);
    });
    let statuses = harness.get_by_role(Role::Status);
    assert_eq!(statuses.accesskit_node().label().as_deref(), Some("Réussite Enregistré."));
    let said = harness.query_all(egui_kittest::kittest::by()).any(|node| {
        node.accesskit_node().label().as_deref() == Some("Réussite")
            && node.accesskit_node().role() == Role::Label
    });
    assert!(said, "the toast starts with its tone words");
    let p = armature_egui::foundations::Theme::default().palette(harness.ctx.theme());
    let ink = harness.output().shapes.iter().any(|clipped| {
        let check = |shape: &egui::Shape| matches!(shape, egui::Shape::Path(path) if path.stroke.color == egui::epaint::ColorMode::Solid(p.success_emphasis));
        match &clipped.shape {
            egui::Shape::Vec(shapes) => shapes.iter().any(check),
            shape => check(shape),
        }
    });
    assert!(ink, "the circle-check icon in the success emphasis");
}
