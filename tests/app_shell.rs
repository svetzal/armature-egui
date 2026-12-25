//! The application shell, observed through the accessibility tree.

#[path = "support/keys.rs"]
mod keys;
#[path = "support/placeless.rs"]
mod placeless;
#[path = "support/rings.rs"]
mod rings;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations::{self, Theme};
use armature_egui::molecules::PageHeading;
use armature_egui::organisms::{GroupedNav, NavGroup, SideNav};
use armature_egui::templates::{AppShell, ShellPart};
use egui::{Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use keys::press;
use support::harness;

const SECTIONS: [&str; 2] = ["Overview", "Guidance"];
const GROUPS: [NavGroup<'static>; 1] = [NavGroup {
    label: "Examples",
    links: &["Overview", "Guidance"],
}];

/// The margin kittest's panel leaves around the shell.
const EDGE: f32 = 8.0;

#[derive(Default)]
struct Page {
    current: usize,
    activated: usize,
    added: usize,
}

/// The catalogue's app shell example in a window `width` wide, with a top
/// bar action, a heading action, and a grouped navigation in the content.
fn shell(width: f32) -> Harness<'static, Page> {
    harness().with_size(egui::vec2(width, 700.0)).build_ui_state(
        |ui, page: &mut Page| {
            let nav = SideNav::new("rail", &SECTIONS)
                .title("Library")
                .subtitle("Example application")
                .section_label("Sections")
                .footnote("Synthetic content")
                .current(page.current);
            let heading = PageHeading::new(SECTIONS[page.current]).eyebrow("Library");
            let shown =
                AppShell::new("shell", nav, "Library / Examples", heading).show(ui, |ui, part| {
                    match part {
                        ShellPart::TopActions => {
                            if atoms::button(ui, "Activate", ButtonVariant::Primary).clicked() {
                                page.activated += 1;
                            }
                        }
                        ShellPart::HeadingActions => {
                            if atoms::button(ui, "Add record", ButtonVariant::Secondary).clicked() {
                                page.added += 1;
                            }
                        }
                        ShellPart::Content => {
                            ui.label("Activated 0 times.");
                            let _ = GroupedNav::new("components", "Example components", &GROUPS)
                                .show(ui);
                        }
                    }
                });
            if let Some(chosen) = shown.chosen {
                page.current = chosen;
            }
        },
        Page::default(),
    )
}

/// The rail's link to `section`; the page heading and the grouped
/// navigation name sections too.
fn rail_link(harness: &Harness<'_, Page>, section: &str) -> egui::Rect {
    harness
        .get_by_role_and_label(Role::Navigation, "Main")
        .get_by_role_and_label(Role::Link, section)
        .rect()
}

fn heading(harness: &Harness<'_, Page>) -> egui::Rect {
    harness.get_by_role(Role::Heading).rect()
}

#[test]
fn the_shell_has_a_rail_a_banner_and_a_main_region_named_by_the_page_heading() {
    let harness = shell(1024.0);
    let rail = harness.get_by_role_and_label(Role::Navigation, "Main");
    rail.get_by_role_and_label(Role::Link, "Guidance");
    let banner = harness.get_by_role_and_label(Role::Banner, "Library / Examples");
    banner.get_by_role_and_label(Role::Button, "Activate");
    let main = harness.get_by_role(Role::Main);
    let title = main.get_by_role_and_label(Role::Heading, "Overview");
    assert_eq!(title.accesskit_node().level(), Some(1));
    let names: Vec<_> = main.accesskit_node().labelled_by().map(|node| node.id()).collect();
    assert_eq!(names, [title.accesskit_node().id()]);
    main.get_by_role_and_label(Role::Button, "Add record");
    main.get_by_label("Activated 0 times.");
}

#[test]
fn the_skip_link_comes_first_and_moves_the_focus_to_the_page_heading() {
    let mut harness = shell(1024.0);
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::Link, "Skip to main content").is_focused());
    press(&mut harness, Key::Enter);
    assert!(harness.get_by_role(Role::Heading).is_focused(), "the heading takes the focus");
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Add record").is_focused(), "Tab moves on from the heading");
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(harness.get_by_label("Activate").is_focused(), "the heading is left behind");
}

#[test]
fn shift_tab_from_the_focused_heading_goes_back_to_the_top_bar() {
    let mut harness = shell(1024.0);
    press(&mut harness, Key::Tab);
    press(&mut harness, Key::Enter);
    keys::press_with(&mut harness, Modifiers::SHIFT, Key::Tab);
    assert!(harness.get_by_label("Activate").is_focused());
}

#[test]
fn the_page_heading_is_no_tab_stop_of_its_own() {
    let mut harness = shell(1024.0);
    harness.get_by_label("Activate").focus();
    harness.run();
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Add record").is_focused());
}

#[test]
fn the_focused_skip_link_has_a_square_ring_outside_a_gap() {
    let mut harness = shell(1024.0);
    press(&mut harness, Key::Tab);
    let p = Theme::default().palette(harness.ctx.theme());
    let link = harness.get_by_role_and_label(Role::Link, "Skip to main content").rect();
    let edge = link.expand(foundations::FOCUS_OFFSET);
    rings::assert_ring(&harness, p.focus, edge, 0.0, egui::StrokeKind::Outside);
}

#[test]
fn the_hidden_skip_link_takes_no_click() {
    let mut harness = shell(1024.0);
    harness.get_by_role_and_label(Role::Link, "Skip to main content").click();
    harness.run();
    assert!(!harness.get_by_role(Role::Heading).is_focused());
}

#[test]
fn the_skip_link_takes_its_own_words() {
    let harness = harness().build_ui(|ui| {
        let nav = SideNav::new("rail", &SECTIONS);
        let _ = AppShell::new("shell", nav, "Library", PageHeading::new("Overview"))
            .skip_label("Skip to the page")
            .show(ui, |_, _| ());
    });
    harness.get_by_role_and_label(Role::Link, "Skip to the page");
}

#[test]
fn the_shell_reports_the_rail_and_draws_the_application_parts() {
    let mut harness = shell(1024.0);
    harness
        .get_by_role_and_label(Role::Navigation, "Main")
        .get_by_role_and_label(Role::Link, "Guidance")
        .click();
    harness.run();
    harness.get_by_label("Activate").click();
    harness.run();
    harness.get_by_label("Add record").click();
    harness.run();
    let page = harness.state();
    assert_eq!((page.current, page.activated, page.added), (1, 1, 1));
    harness.get_by_role_and_label(Role::Heading, "Guidance");
}

#[test]
fn a_wide_shell_has_a_210_point_rail_with_the_footnote_at_its_foot() {
    let harness = shell(1024.0);
    let link = rail_link(&harness, "Overview");
    assert!((link.width() - (210.0 - 28.0)).abs() < 0.01);
    let footnote = harness.get_by_label("Synthetic content").rect();
    assert!(
        (footnote.bottom() - (700.0 - EDGE - 24.0)).abs() < 0.5,
        "24 points above the foot"
    );
    let title = heading(&harness);
    assert!(
        (title.left() - (EDGE + 210.0 + 28.0)).abs() < 0.5,
        "the page stands 28 points in"
    );
    let row = harness.get_by_role_and_label(Role::Label, "Library").rect();
    assert!((row.height() - 36.0).abs() < 0.5, "the brand title is 24 points");
}

#[test]
fn the_content_area_is_the_nav_layout_the_grouped_navigation_measures() {
    // 1024 less the rail and two shell gutters leaves 758 points, under the
    // 760 the links need; 1100 leaves room for them.
    let narrow = shell(1024.0 + 2.0 * EDGE);
    narrow.get_by_role_and_label(Role::ComboBox, "Example components");
    let wide = shell(1100.0);
    assert!(wide.query_by_role(Role::ComboBox).is_none());
    wide.get_by_role_and_label(Role::Navigation, "Example components");
}

#[test]
fn below_800_points_the_rail_narrows_and_the_brand_steps_down() {
    let harness = shell(799.0 + 2.0 * EDGE);
    let link = rail_link(&harness, "Overview");
    assert!((link.width() - (155.0 - 28.0)).abs() < 0.01);
    let row = harness.get_by_role_and_label(Role::Label, "Library").rect();
    assert!(row.height() < 36.0, "three quarters of 24 points at 1.5: {}", row.height());
    harness.get_by_role_and_label(Role::ComboBox, "Example components");
}

#[test]
fn below_520_points_the_rail_is_a_row_above_the_page() {
    let harness = shell(519.0 + 2.0 * EDGE);
    let overview = rail_link(&harness, "Overview");
    let guidance = rail_link(&harness, "Guidance");
    assert!((guidance.top() - overview.top()).abs() < 0.01, "the links share a row");
    assert!((guidance.left() - overview.right() - 5.0).abs() < 0.01, "5 points apart");
    for hidden in ["Example application", "SECTIONS", "Synthetic content"] {
        assert!(harness.query_by_label(hidden).is_none(), "{hidden} hides");
    }
    let title = heading(&harness);
    assert!(title.top() > overview.bottom(), "the page is under the rail");
    assert!((title.left() - (EDGE + 16.0)).abs() < 0.5, "the page stands 16 points in");
}

#[test]
fn at_520_points_the_rail_is_a_narrow_column_and_at_800_a_full_one() {
    let narrow = shell(520.0 + 2.0 * EDGE);
    let overview = rail_link(&narrow, "Overview");
    let guidance = rail_link(&narrow, "Guidance");
    assert!(guidance.top() > overview.bottom(), "the links stack");
    assert!((overview.width() - (155.0 - 28.0)).abs() < 0.01);
    let full = shell(800.0 + 2.0 * EDGE);
    assert!((rail_link(&full, "Overview").width() - (210.0 - 28.0)).abs() < 0.01);
}

#[test]
fn after_the_rail_changes_the_page_focus_heading_puts_the_focus_on_the_new_heading() {
    let mut harness = harness().with_size(egui::vec2(1024.0, 700.0)).build_ui_state(
        |ui, page: &mut (usize, bool)| {
            let nav = SideNav::new("rail", &SECTIONS).current(page.0);
            let mut shell =
                AppShell::new("shell", nav, "Library", PageHeading::new(SECTIONS[page.0]));
            if std::mem::take(&mut page.1) {
                shell = shell.focus_heading();
            }
            if let Some(chosen) = shell.show(ui, |_, _| ()).chosen {
                *page = (chosen, true);
            }
        },
        (0, false),
    );
    harness.get_by_role_and_label(Role::Link, "Guidance").click();
    harness.run();
    let heading = harness.get_by_role(Role::Heading);
    assert_eq!(heading.accesskit_node().label().as_deref(), Some("Guidance"));
    assert!(heading.is_focused(), "the new page's heading holds the focus");
}

#[test]
fn without_focus_heading_the_heading_is_left_alone() {
    let mut harness = shell(1024.0);
    harness.get_by_role_and_label(Role::Link, "Guidance").click();
    harness.run();
    assert!(!harness.get_by_role(Role::Heading).is_focused());
}

#[test]
fn every_node_of_the_shell_has_a_place_on_screen_wide_and_narrow() {
    for width in [1024.0, 600.0] {
        let mut harness = shell(width);
        harness.run();
        let found = placeless::placeless(&harness);
        assert!(found.is_empty(), "{width} wide: nodes without a place:\n{}", found.join("\n"));
    }
}
