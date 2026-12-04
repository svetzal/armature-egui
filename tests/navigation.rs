//! The side navigation and the top bar, observed through the accessibility
//! tree.

mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::organisms::{SideNav, top_bar};
use egui::accesskit::AriaCurrent;
use egui::{Key, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

const SECTIONS: [&str; 2] = ["Overview", "Guidance"];

/// The mark's texture: 10 by 25, so it stands 28 high and 11.2 wide.
fn mark(ctx: &egui::Context) -> egui::TextureHandle {
    let image = egui::ColorImage::filled([10, 25], egui::Color32::WHITE);
    ctx.load_texture("mark", image, egui::TextureOptions::LINEAR)
}

#[derive(Default)]
struct Rail {
    current: usize,
    home: usize,
    mark: Option<egui::TextureHandle>,
}

/// The catalogue's `side_nav` example, with a home link and a mark.
fn rail() -> Harness<'static, Rail> {
    harness().build_ui_state(
        |ui, state: &mut Rail| {
            let mark = state.mark.get_or_insert_with(|| mark(ui.ctx())).clone();
            let shown = SideNav::new("rail", &SECTIONS)
                .title("Library")
                .subtitle("Example application")
                .label("Example sections")
                .section_label("Sections")
                .home_link()
                .mark(egui::Image::from_texture(&mark))
                .footnote("Synthetic content")
                .current(state.current)
                .show(ui);
            if let Some(chosen) = shown.chosen {
                state.current = chosen;
            }
            if shown.home {
                state.home += 1;
            }
        },
        Rail::default(),
    )
}

fn press(harness: &mut Harness<'_, Rail>, key: Key) {
    harness.key_press(key);
    harness.run();
}

#[test]
fn side_nav_is_a_named_navigation_of_links_that_marks_the_current_page() {
    let harness = rail();
    let nav = harness.get_by_role_and_label(Role::Navigation, "Example sections");
    let links: Vec<_> = nav.query_all_by_role(Role::Link).collect();
    let names: Vec<_> = links.iter().map(|link| link.accesskit_node().label()).collect();
    assert_eq!(names, [Some("Overview".to_owned()), Some("Guidance".to_owned())]);
    assert_eq!(links[0].accesskit_node().aria_current(), Some(AriaCurrent::Page));
    assert_eq!(links[1].accesskit_node().aria_current(), None);
}

#[test]
fn side_nav_is_named_main_unless_labelled() {
    let harness = harness().build_ui(|ui| {
        let _ = SideNav::new("rail", &SECTIONS).show(ui);
    });
    let nav = harness.get_by_role_and_label(Role::Navigation, "Main");
    assert_eq!(nav.query_all_by_role(Role::Link).count(), 2);
}

#[test]
fn each_link_is_a_tab_stop_that_enter_or_a_click_chooses_and_space_does_not() {
    let mut harness = rail();
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_role_and_label(Role::Link, "Library home").is_focused());
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Overview").is_focused());
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Guidance").is_focused());
    press(&mut harness, Key::Space);
    assert_eq!(harness.state().current, 0, "Space does not follow a link");
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().current, 1, "Enter follows a link");
    let guidance = harness.get_by_label("Guidance");
    assert_eq!(guidance.accesskit_node().aria_current(), Some(AriaCurrent::Page));
    harness.get_by_label("Overview").click();
    harness.run();
    assert_eq!(harness.state().current, 0, "a click follows a link");
}

#[test]
fn links_span_the_rail_and_are_at_least_the_enhanced_target_tall() {
    let harness = rail();
    let home = harness.get_by_role_and_label(Role::Link, "Library home").rect();
    let links: Vec<_> =
        harness.query_all_by_role(Role::Link).skip(1).map(|link| link.rect()).collect();
    for link in &links {
        // The brand stands in 12 points from each side of the rail.
        assert!((link.width() - (home.width() + 24.0)).abs() < 0.01, "a link spans the rail");
        assert!(link.height() >= 44.0, "height {}", link.height());
    }
    assert!(
        (links[1].top() - links[0].bottom() - 5.0).abs() < 0.01,
        "links are 5 points apart"
    );
}

#[test]
fn the_title_is_a_home_link_named_for_it_that_enter_or_a_click_follows() {
    let mut harness = rail();
    let home = harness.get_by_role_and_label(Role::Link, "Library home");
    assert!(home.rect().height() >= 36.0, "one line of the 24 point title");
    home.focus();
    harness.run();
    press(&mut harness, Key::Space);
    assert_eq!(harness.state().home, 0, "Space does not follow a link");
    press(&mut harness, Key::Enter);
    harness.get_by_role_and_label(Role::Link, "Library home").click();
    harness.run();
    assert_eq!(harness.state().home, 2);
}

#[test]
fn the_home_link_takes_its_own_name_when_given_one() {
    let harness = harness().build_ui(|ui| {
        let _ = SideNav::new("rail", &SECTIONS)
            .title("Library")
            .home_link()
            .home_label("Library index")
            .show(ui);
    });
    harness.get_by_role_and_label(Role::Link, "Library index");
    assert!(harness.query_by_label("Library home").is_none());
}

#[test]
fn without_a_home_link_the_title_is_text_and_no_tab_stop() {
    let mut harness = harness().build_ui(|ui| {
        let _ = SideNav::new("rail", &SECTIONS).title("Library").show(ui);
    });
    let title = harness.get_by_label("Library");
    assert_eq!(title.accesskit_node().role(), Role::Label);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Overview").is_focused(), "the first Tab stop is a link");
}

#[test]
fn brand_caption_and_footnote_are_drawn_only_when_given() {
    let full = rail();
    full.get_by_label("Example application");
    full.get_by_label("SECTIONS");
    full.get_by_label("Synthetic content");
    let bare = harness().build_ui_state(
        |ui, top: &mut f32| {
            *top = ui.cursor().top();
            let _ = SideNav::new("rail", &SECTIONS).show(ui);
        },
        0.0,
    );
    for words in [
        "Library",
        "Example application",
        "SECTIONS",
        "Synthetic content",
    ] {
        assert!(bare.query_by_label(words).is_none(), "{words} is not drawn");
    }
    let first = bare.get_by_label("Overview").rect();
    let rail_top = *bare.state();
    assert!((first.top() - rail_top - 24.0).abs() < 0.01, "the links come first");
}

#[test]
fn the_mark_stands_before_the_title_and_the_subtitle_lines_up_with_the_title() {
    let harness = rail();
    let row = harness.get_by_role_and_label(Role::Link, "Library home").rect();
    let subtitle = harness.get_by_label("Example application").rect();
    // The mark is 28 high and 11.2 wide, with 8 points before the title.
    assert!((subtitle.left() - (row.left() + 11.2 + 8.0)).abs() < 0.1);
    let unmarked = harness_without_mark();
    let row = unmarked.get_by_label("Library").rect();
    let subtitle = unmarked.get_by_label("Example application").rect();
    assert!((subtitle.left() - row.left()).abs() < 0.01);
}

fn harness_without_mark() -> Harness<'static> {
    harness().build_ui(|ui| {
        let _ = SideNav::new("rail", &SECTIONS)
            .title("Library")
            .subtitle("Example application")
            .show(ui);
    })
}

#[test]
fn the_brand_is_divided_from_the_caption_and_links() {
    let harness = rail();
    let subtitle = harness.get_by_label("Example application").rect();
    let caption = harness.get_by_label("SECTIONS").rect();
    // 24 below the brand to its divider, 16 more, the 5 point gap, and the
    // caption's 10 point inset.
    assert!((caption.top() - subtitle.bottom() - (24.0 + 16.0 + 5.0 + 10.0)).abs() < 0.51);
}

#[test]
fn the_footnote_is_fine_print_below_the_links() {
    let harness = rail();
    let footnote = harness.get_by_label("Synthetic content").rect();
    let last = harness.get_by_label("Guidance").rect();
    assert!((footnote.top() - last.bottom() - (5.0 + 24.0)).abs() < 0.01);
    // egui rounds the row of 11 point text at 1.5 to whole points.
    assert!((footnote.height() - 16.5).abs() <= 0.5, "height {}", footnote.height());
}

#[test]
fn a_long_title_wraps_and_a_word_too_long_for_the_rail_breaks() {
    for title in ["Example Library Name", "Supercalifragilistic"] {
        let harness = harness().build_ui(|ui| {
            ui.allocate_ui(egui::vec2(155.0, 600.0), |ui| {
                let _ = SideNav::new("rail", &SECTIONS).title(title).show(ui);
            });
        });
        let row = harness.get_by_label(title).rect();
        assert!(row.height() >= 72.0, "{title} takes more than one line: {}", row.height());
    }
}

/// The catalogue's `top_bar` example in a window `width` wide, counting
/// activations.
fn top(width: f32) -> Harness<'static, usize> {
    harness().with_size(egui::vec2(width, 300.0)).build_ui_state(
        |ui, activated: &mut usize| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let clicked = top_bar(ui, "Library / Examples", |ui| {
                atoms::button(ui, "Activate", ButtonVariant::Secondary).clicked()
            });
            if clicked {
                *activated += 1;
            }
            ui.label("Below");
        },
        0,
    )
}

#[test]
fn top_bar_is_a_banner_named_by_its_context_holding_the_actions() {
    let mut harness = top(800.0);
    let banner = harness.get_by_role_and_label(Role::Banner, "Library / Examples");
    banner.get_by_role_and_label(Role::Label, "Library / Examples");
    banner.get_by_role_and_label(Role::Button, "Activate");
    harness.get_by_label("Activate").click();
    harness.run();
    assert_eq!(*harness.state(), 1, "the bar returns what its actions return");
}

#[test]
fn top_bar_spreads_the_context_and_actions_across_one_line() {
    let harness = top(800.0);
    let context = harness.get_by_role_and_label(Role::Label, "Library / Examples").rect();
    let action = harness.get_by_label("Activate").rect();
    let below = harness.get_by_label("Below").rect();
    let window = harness.ctx.content_rect();
    let panel_left = context.left() - 28.0;
    let panel_right = window.right() - (panel_left - window.left());
    assert!((action.right() - (panel_right - 28.0)).abs() < 0.5, "actions end 28 in");
    assert!((context.center().y - action.center().y).abs() < 1.0, "centred on one line");
    // 15 points of padding above and below, then the 1 point border.
    let top = action.top() - 15.0;
    assert!((below.top() - (top + 15.0 + action.height() + 15.0 + 1.0)).abs() < 0.5);
}

#[test]
fn top_bar_moves_the_actions_under_the_context_when_they_do_not_fit() {
    let harness = top(200.0);
    let context = harness.get_by_role_and_label(Role::Label, "Library / Examples").rect();
    let action = harness.get_by_label("Activate").rect();
    assert!((action.left() - context.left()).abs() < 0.5, "the actions start the line");
    assert!(
        (action.top() - context.bottom() - 16.0).abs() < 0.5,
        "16 points under the context"
    );
}
