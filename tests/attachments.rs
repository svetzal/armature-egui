//! Armature's attachments, as its contract section "Attachments" sets it.

#[path = "support/placeless.rs"]
mod placeless;
mod support;

use armature_egui::atoms::{self, ButtonVariant};
use armature_egui::foundations::{self, Palette};
use armature_egui::molecules::Message;
use armature_egui::organisms::{AttachedFile, Attachments, FileState};
use egui::accesskit::Role;
use egui::epaint::Shape;
use egui::{Color32, Key, Modifiers, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use support::harness;

/// One file the application holds.
#[derive(Clone)]
struct File {
    key: u32,
    name: String,
    state: State,
    opens: bool,
}

#[derive(Clone, Copy)]
enum State {
    Ready,
    Uploading(Option<f32>),
    Failed,
}

/// The application: its files, whether they can be removed, and what the
/// person asked for.
struct Bench {
    files: Vec<File>,
    removable: bool,
    opened: Vec<u32>,
    removed: Vec<u32>,
    palette: Option<Palette>,
}

fn file(key: u32, name: &str, state: State, opens: bool) -> File {
    File {
        key,
        name: name.to_owned(),
        state,
        opens,
    }
}

/// Three ready files that open, a.pdf, b.pdf and c.pdf.
fn three() -> Vec<File> {
    ["a.pdf", "b.pdf", "c.pdf"]
        .iter()
        .zip(1..)
        .map(|(name, key)| file(key, name, State::Ready, true))
        .collect()
}

/// "Before", the group "Files to send" in a panel 600 wide, then "After".
fn bench(files: Vec<File>, removable: bool) -> Harness<'static, Bench> {
    let mut harness = harness().with_size(egui::vec2(616.0, 600.0)).build_ui_state(
        |ui, bench: &mut Bench| {
            bench.palette = Some(foundations::palette(ui));
            atoms::button(ui, "Before", ButtonVariant::Secondary);
            let shown: Vec<AttachedFile<'_, u32>> = bench
                .files
                .iter()
                .map(|file| AttachedFile {
                    kind: Some("PDF"),
                    size: Some("2.4 MB"),
                    state: match file.state {
                        State::Ready => FileState::Ready,
                        State::Uploading(done) => FileState::Uploading(done),
                        State::Failed => {
                            FileState::Error("Not uploaded. A file can be up to 10 MB.")
                        }
                    },
                    opens: file.opens,
                    ..AttachedFile::new(file.key, &file.name)
                })
                .collect();
            let output = Attachments::new("files", "Files to send")
                .removable(bench.removable)
                .show(ui, &shown);
            bench.opened.extend(output.opened);
            if let Some(key) = output.removed {
                bench.removed.push(key);
            }
            atoms::button(ui, "After", ButtonVariant::Secondary);
        },
        Bench {
            files,
            removable,
            opened: Vec::new(),
            removed: Vec::new(),
            palette: None,
        },
    );
    harness.run();
    harness
}

/// The application removes the files the person asked it to.
fn remove_asked(harness: &mut Harness<'_, Bench>) {
    let removed = std::mem::take(&mut harness.state_mut().removed);
    harness.state_mut().files.retain(|file| !removed.contains(&file.key));
    harness.run();
}

fn focused(harness: &Harness<'_, Bench>) -> Option<String> {
    harness
        .query_all(egui_kittest::kittest::by())
        .find(egui_kittest::Node::is_focused)
        .map(|node| {
            let node = node.accesskit_node();
            format!("{:?} {}", node.role(), node.label().or(node.value()).unwrap_or_default())
        })
}

fn tab_order(harness: &mut Harness<'_, Bench>, stops: usize) -> Vec<String> {
    harness.get_by_label("Before").focus();
    harness.run();
    (0..stops)
        .map(|_| {
            harness.key_press(Key::Tab);
            harness.run();
            focused(harness).unwrap_or_default()
        })
        .collect()
}

fn group(harness: &Harness<'_, Bench>) -> Rect {
    harness.get_by_role_and_label(Role::Group, "Files to send").rect()
}

fn text_colour(harness: &Harness<'_, Bench>, words: &str) -> Option<Color32> {
    harness.output().shapes.iter().find_map(|clipped| match &clipped.shape {
        Shape::Text(text) if text.galley.text() == words => {
            Some(text.galley.job.sections[0].format.color)
        }
        _ => None,
    })
}

#[test]
fn a_named_group_holds_a_list_of_files_and_is_not_a_tab_stop() {
    let mut harness = bench(three(), true);
    let group = harness.get_by_role_and_label(Role::Group, "Files to send");
    let list = group.get_by_role(Role::List);
    assert_eq!(list.get_all_by_role(Role::ListItem).count(), 3);
    assert!(!group.accesskit_node().is_focused());
    assert_eq!(
        tab_order(&mut harness, 7),
        [
            "Link a.pdf",
            "Button Remove a.pdf",
            "Link b.pdf",
            "Button Remove b.pdf",
            "Link c.pdf",
            "Button Remove c.pdf",
            "Button After",
        ],
        "each link and remove button, in order; the group and files are not"
    );
}

#[test]
fn a_file_reads_its_name_kind_size_error_and_remove_button_in_order() {
    let harness = bench(vec![file(1, "a.pdf", State::Failed, false)], true);
    let item = harness.get_by_role(Role::ListItem);
    let read: Vec<String> = item
        .query_all(egui_kittest::kittest::by())
        .filter(|node| matches!(node.accesskit_node().role(), Role::Label | Role::Button))
        .map(|node| {
            let node = node.accesskit_node();
            node.label().or(node.value()).unwrap_or_default()
        })
        .collect();
    assert_eq!(
        read,
        [
            "a.pdf",
            "PDF",
            "2.4 MB",
            "Not uploaded. A file can be up to 10 MB.",
            "Remove a.pdf"
        ]
    );
}

#[test]
fn a_ready_file_that_opens_names_a_link_and_one_that_does_not_plain_words() {
    let mut harness = bench(
        vec![
            file(1, "a.pdf", State::Ready, true),
            file(2, "b.pdf", State::Ready, false),
        ],
        false,
    );
    assert!(harness.query_by_role_and_label(Role::Link, "a.pdf").is_some());
    assert!(harness.query_by_role_and_label(Role::Link, "b.pdf").is_none());
    harness.get_by_role_and_label(Role::Link, "a.pdf").focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert!(harness.state().opened.is_empty(), "Space does not follow a link");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().opened, [1], "Enter opens the file");
}

#[test]
fn an_upload_shows_progress_named_uploading_and_the_name_in_place_of_the_name() {
    let harness = bench(
        vec![
            file(1, "a.pdf", State::Uploading(Some(40.0)), true),
            file(2, "b.pdf", State::Uploading(None), true),
        ],
        false,
    );
    let known = harness.get_by_role_and_label(Role::ProgressIndicator, "Uploading a.pdf");
    assert_eq!(known.accesskit_node().value().as_deref(), Some("40%"));
    let unknown = harness.get_by_role_and_label(Role::ProgressIndicator, "Uploading b.pdf");
    assert_eq!(unknown.accesskit_node().value(), None, "a moving segment, no amount");
    assert!(harness.query_by_role(Role::Link).is_none(), "an upload does not open");
    assert!(
        harness.query_all_by_value("a.pdf").next().is_none(),
        "the progress takes the name's place"
    );
}

#[test]
fn a_failed_file_says_why_in_error_emphasis_and_its_name_is_plain() {
    let harness = bench(vec![file(1, "a.pdf", State::Failed, true)], false);
    let p = harness.state().palette.expect("drawn");
    assert!(harness.query_by_role(Role::Link).is_none());
    assert_eq!(
        text_colour(&harness, "Not uploaded. A file can be up to 10 MB."),
        Some(p.error_emphasis)
    );
    assert_eq!(text_colour(&harness, "a.pdf"), Some(p.ink));
    assert_eq!(text_colour(&harness, "PDF"), Some(p.muted));
}

#[test]
fn the_remove_button_reports_its_file_and_removing_is_the_applications() {
    let mut harness = bench(three(), true);
    harness.get_by_label("Remove b.pdf").click();
    harness.run();
    assert_eq!(harness.state().removed, [2]);
    assert_eq!(
        harness.get_all_by_role(Role::ListItem).count(),
        3,
        "until the application removes it"
    );
    remove_asked(&mut harness);
    assert_eq!(harness.get_all_by_role(Role::ListItem).count(), 2);
}

#[test]
fn removing_the_focused_file_moves_the_focus_to_the_same_control_in_its_place() {
    let mut harness = bench(three(), true);
    harness.get_by_label("Remove b.pdf").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    remove_asked(&mut harness);
    assert_eq!(
        focused(&harness).as_deref(),
        Some("Button Remove c.pdf"),
        "the file in its place"
    );
    harness.key_press(Key::Enter);
    harness.run();
    remove_asked(&mut harness);
    assert_eq!(
        focused(&harness).as_deref(),
        Some("Button Remove a.pdf"),
        "the file before the last"
    );
    harness.key_press(Key::Enter);
    harness.run();
    remove_asked(&mut harness);
    assert_eq!(focused(&harness).as_deref(), Some("Group Files to send"), "no file is left");
    assert!(harness.query_by_label("No files attached.").is_some());
}

#[test]
fn a_file_that_leaves_from_its_link_moves_the_focus_to_the_link_in_its_place() {
    let mut harness = bench(three(), true);
    harness.get_by_role_and_label(Role::Link, "a.pdf").focus();
    harness.run();
    harness.state_mut().files.remove(0);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Link b.pdf"));
}

#[test]
fn when_the_file_in_its_place_lacks_the_control_the_focus_goes_to_its_first_control() {
    let files = vec![
        file(1, "a.pdf", State::Ready, true),
        file(2, "b.pdf", State::Uploading(None), false),
    ];
    let mut harness = bench(files, true);
    harness.get_by_role_and_label(Role::Link, "a.pdf").focus();
    harness.run();
    harness.state_mut().files.remove(0);
    harness.run();
    assert_eq!(
        focused(&harness).as_deref(),
        Some("Button Remove b.pdf"),
        "an upload has no link"
    );
}

#[test]
fn with_no_control_in_its_place_the_focus_goes_to_the_group() {
    let files = vec![
        file(1, "a.pdf", State::Ready, true),
        file(2, "b.pdf", State::Ready, false),
    ];
    let mut harness = bench(files, false);
    harness.get_by_role_and_label(Role::Link, "a.pdf").focus();
    harness.run();
    harness.state_mut().files.remove(0);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Group Files to send"));
}

#[test]
fn the_focused_group_is_left_by_tab_and_not_reached_again() {
    let mut harness = bench(vec![file(1, "a.pdf", State::Ready, true)], true);
    harness.get_by_label("Remove a.pdf").focus();
    harness.run();
    harness.state_mut().files.clear();
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Group Files to send"));
    harness.key_press(Key::Tab);
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Button After"));
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run();
    assert_eq!(
        focused(&harness).as_deref(),
        Some("Button Before"),
        "the group is not a Tab stop"
    );
}

#[test]
fn an_empty_group_says_no_files_attached_in_muted_words_with_its_ring_around_them() {
    let mut harness = bench(vec![file(1, "a.pdf", State::Ready, false)], true);
    harness.get_by_label("Remove a.pdf").focus();
    harness.run();
    harness.state_mut().files.clear();
    harness.run();
    let p = harness.state().palette.expect("drawn");
    assert_eq!(text_colour(&harness, "No files attached."), Some(p.muted));
    let words = harness.get_by_label("No files attached.").rect();
    assert!(group(&harness).contains_rect(words));
    assert!(
        (group(&harness).height() - foundations::TEXT_BASE * foundations::LINE_HEIGHT).abs() < 1.0
    );
    let ring = harness.output().shapes.iter().any(|clipped| match &clipped.shape {
        Shape::Rect(rect) => {
            rect.stroke.color == p.focus && rect.rect.contains_rect(group(&harness))
        }
        _ => false,
    });
    assert!(ring, "the group's focus ring is drawn around the words");
}

#[test]
fn files_are_rows_on_paper_at_least_the_target_size_tall_and_space_2_apart() {
    let harness = bench(
        vec![
            file(1, "a.pdf", State::Ready, false),
            file(2, "b.pdf", State::Ready, false),
        ],
        false,
    );
    let p = harness.state().palette.expect("drawn");
    let rows: Vec<Rect> = harness.get_all_by_role(Role::ListItem).map(|row| row.rect()).collect();
    assert_eq!(rows[0].width(), 600.0, "the full width");
    assert!(rows[0].height() >= foundations::TARGET_SIZE);
    assert_eq!(rows[1].top() - rows[0].bottom(), foundations::SPACE_2);
    let surfaces = harness
        .output()
        .shapes
        .iter()
        .filter(|clipped| match &clipped.shape {
            Shape::Rect(rect) => {
                rect.fill == p.paper && rect.stroke.color == p.line && rows.contains(&rect.rect)
            }
            _ => false,
        })
        .count();
    assert_eq!(surfaces, 2, "each row is paper with a line border");
}

#[test]
fn a_long_name_wraps_anywhere_and_never_makes_the_list_wider() {
    let long = "a".repeat(300) + ".pdf";
    let harness = bench(vec![file(1, &long, State::Ready, true)], true);
    let row = harness.get_by_role(Role::ListItem).rect();
    assert_eq!(row.width(), 600.0);
    let link = harness.get_by_role(Role::Link).rect();
    assert!(link.right() <= row.right() && link.height() > 2.0 * foundations::TEXT_BASE);
}

#[test]
fn in_a_messages_note_the_files_take_the_width_they_need() {
    let mut harness = harness().with_size(egui::vec2(816.0, 400.0)).build_ui(|ui| {
        let _ = Message::start("Ada Lovelace", "Here they are.").show_with_note(ui, |ui| {
            let files = [AttachedFile {
                opens: true,
                ..AttachedFile::new(1, "signed-agreement.pdf")
            }];
            let _ = Attachments::new("note", "Files from Ada Lovelace").show(ui, &files);
        });
    });
    harness.run();
    let message = harness.get_by_role(Role::Article).rect();
    let group = harness.get_by_role_and_label(Role::Group, "Files from Ada Lovelace").rect();
    assert!(message.width() < 400.0, "the message fits its files, at {}", message.width());
    assert!(group.width() > 150.0, "the files keep their name on one line");
}

#[test]
fn the_words_are_parameters() {
    let mut harness = harness().build_ui_state(
        |ui, files: &mut Vec<u32>| {
            let shown: Vec<AttachedFile<'_, u32>> = files
                .iter()
                .map(|key| AttachedFile {
                    state: FileState::Uploading(None),
                    ..AttachedFile::new(*key, "a.pdf")
                })
                .collect();
            let _ = Attachments::new("words", "Fichiers")
                .removable(true)
                .empty_label("Aucun fichier.")
                .uploading_label(|name| format!("Envoi de {name}"))
                .remove_label(|name| format!("Retirer {name}"))
                .show(ui, &shown);
        },
        vec![1],
    );
    harness.run();
    assert!(
        harness
            .query_by_role_and_label(Role::ProgressIndicator, "Envoi de a.pdf")
            .is_some()
    );
    assert!(harness.query_by_label("Retirer a.pdf").is_some());
    harness.state_mut().clear();
    harness.run();
    assert!(harness.query_by_label("Aucun fichier.").is_some());
}

#[test]
fn every_node_has_a_place_on_screen() {
    let harness = bench(
        vec![
            file(1, "a.pdf", State::Ready, true),
            file(2, "b.pdf", State::Uploading(Some(10.0)), false),
            file(3, "c.pdf", State::Failed, false),
        ],
        true,
    );
    let found = placeless::placeless(&harness);
    assert!(found.is_empty(), "nodes without a place on screen:\n{}", found.join("\n"));
}
