//! Armature's attachments: a named group of files with their upload state.

use crate::a11y::BoundedScope as _;
use crate::atoms::{self, Progress};
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use crate::layouts;
use crate::molecules::IconButton;
use egui::{
    AsIdSalt, Color32, FontId, Id, IdSalt, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder,
};
use std::fmt::Debug;
use std::hash::Hash;

/// Where an [`AttachedFile`] is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FileState<'a> {
    /// The file is there.
    Ready,
    /// The file is on its way: the percentage done, from 0 to 100, or `None`
    /// while the application does not know how much is done.
    Uploading(Option<f32>),
    /// The file did not arrive or cannot be used, and these words say what
    /// went wrong, such as "Not uploaded. A file can be up to 10 MB."
    Error(&'a str),
}

/// One file of [`Attachments`]: its key, its words and its state.
#[derive(Clone, Copy, Debug)]
pub struct AttachedFile<'a, K> {
    /// What tells the file apart from the others for as long as it is in
    /// the list, as files arrive and leave.
    pub key: K,
    /// The file's name, such as "report.pdf".
    pub name: &'a str,
    /// The kind of file in the application's words, such as "PDF".
    pub kind: Option<&'a str>,
    /// The file's size in the application's words, such as "2.4 MB".
    pub size: Option<&'a str>,
    /// Whether the file is ready, uploading or failed.
    pub state: FileState<'a>,
    /// Whether the name of a ready file is a link that opens it, reported
    /// through [`AttachmentsOutput::opened`].
    pub opens: bool,
}

impl<'a, K> AttachedFile<'a, K> {
    /// A ready file named `name`, with no kind or size, that does not open.
    pub const fn new(key: K, name: &'a str) -> Self {
        Self {
            key,
            name,
            kind: None,
            size: None,
            state: FileState::Ready,
            opens: false,
        }
    }

    /// Whether the name is a link: a ready file that opens.
    fn is_link(&self) -> bool {
        self.opens && self.state == FileState::Ready
    }
}

/// What the person asked of [`Attachments`] this frame.
#[derive(Debug)]
#[must_use = "open or remove the file the person asked for"]
pub struct AttachmentsOutput<K> {
    /// The group's response.
    pub response: Response,
    /// The file whose name link the person followed: open it.
    pub opened: Option<K>,
    /// The file whose remove button the person activated: remove it, and
    /// leave it out of the files from the next frame on.
    pub removed: Option<K>,
}

/// Files that go with a message, in its note, or with a form that sends
/// them: Armature's `attachments` organism, a named group that holds a list
/// of files.
///
/// The application owns the files and their states. Each file shows its
/// name, then its kind and size on a line below. A ready file that opens has
/// its name as a link; [`AttachmentsOutput::opened`] says which was
/// followed. An uploading file shows progress named "Uploading" and its
/// name, with the percentage, or a moving segment while how much is done is
/// unknown. A failed file has the circle-alert icon and its error words.
/// With [`Attachments::removable`], every file has a remove button named
/// "Remove" and the file's name, and [`AttachmentsOutput::removed`] says
/// which was activated; removing it is the application's.
///
/// Each link and remove button is a Tab stop, in order; the group and its
/// files are not. When a file leaves while the focus is on one of its
/// controls, the focus moves to the same control on the file that takes its
/// place, or on the file before it when it was the last, and to that file's
/// first control when it has no such control. With no file left, the focus
/// moves to the group, which says "No files attached." Nothing here is a
/// live region: report the outcome of an upload yourself, such as with a
/// toast.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{AttachedFile, Attachments, FileState};
///
/// let files = [
///     AttachedFile { kind: Some("PDF"), size: Some("2.4 MB"), opens: true, ..AttachedFile::new(1, "march-invoice.pdf") },
///     AttachedFile { state: FileState::Uploading(Some(40.0)), ..AttachedFile::new(2, "site-photos.jpg") },
/// ];
/// let output = Attachments::new("files", "Files to send").removable(true).show(ui, &files);
/// if let Some(key) = output.removed {
///     // Remove the file with this key.
/// }
/// # });
/// ```
#[must_use = "show the files with `Attachments::show`"]
pub struct Attachments<'a> {
    id_salt: IdSalt,
    label: &'a str,
    removable: bool,
    empty_label: &'a str,
    uploading_label: Box<dyn Fn(&str) -> String + 'a>,
    remove_label: Box<dyn Fn(&str) -> String + 'a>,
}

impl<'a> Attachments<'a> {
    /// A group of files named `label`. `id_salt` tells groups apart.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            removable: false,
            empty_label: "No files attached.",
            uploading_label: Box::new(|name| format!("Uploading {name}")),
            remove_label: Box::new(|name| format!("Remove {name}")),
        }
    }

    /// When `removable`, every file has a remove button.
    pub const fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// The words of the group with no files. Default "No files attached."
    pub const fn empty_label(mut self, words: &'a str) -> Self {
        self.empty_label = words;
        self
    }

    /// The name of an upload's progress, from the file's name. Default
    /// "Uploading {name}".
    pub fn uploading_label(mut self, words: impl Fn(&str) -> String + 'a) -> Self {
        self.uploading_label = Box::new(words);
        self
    }

    /// The name of a remove button, from the file's name. Default "Remove
    /// {name}".
    pub fn remove_label(mut self, words: impl Fn(&str) -> String + 'a) -> Self {
        self.remove_label = Box::new(words);
        self
    }

    /// Draw the group of `files`, in order.
    pub fn show<K: Hash + Debug + Clone>(
        self,
        ui: &mut Ui,
        files: &[AttachedFile<'_, K>],
    ) -> AttachmentsOutput<K> {
        let id = ui.make_persistent_id(self.id_salt);
        let ids: Vec<Id> = files.iter().map(|file| id.with(&file.key)).collect();
        let held: Option<Held> = ui.data(|data| data.get_temp(id)).flatten();
        let mut to_group = false;
        if let Some(held) = held.filter(|held| !ids.contains(&held.file)) {
            match self.replacement(files, &ids, held) {
                Some(control) => ui.memory_mut(|memory| memory.request_focus(control)),
                None => to_group = true,
            }
        }
        if to_group {
            ui.memory_mut(|memory| memory.request_focus(id));
        }
        // The group takes the focus from the application, never from Tab.
        let focusable = to_group || ui.memory(|memory| memory.has_focus(id));
        let sense = if focusable {
            Sense::focusable_noninteractive()
        } else {
            Sense::hover()
        };
        // The files fill the width, or inside a box that fits its contents,
        // such as a message's note, take the width they need.
        let width = layouts::fits_content(ui).map_or(ui.available_width(), |wide| {
            ui.available_width().min(self.natural_width(ui, files).max(wide))
        });
        let group = UiBuilder::new()
            .layout(egui::Layout::top_down(egui::Align::Min))
            .scope_id(id)
            .sense(sense)
            .accessibility_role(Role::Group);
        let mut opened = None;
        let mut removed = None;
        let shown = ui.scope_with_bounds(group, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
            if files.is_empty() {
                let muted = foundations::palette(ui).muted;
                ui.add(words(self.empty_label, base(), muted));
                return;
            }
            let list = UiBuilder::new().accessibility_role(Role::List);
            ui.scope_with_bounds(list, |ui| {
                for (file, file_id) in files.iter().zip(&ids) {
                    let asked = self.file(ui, file, *file_id);
                    if asked.opened {
                        opened = Some(file.key.clone());
                    }
                    if asked.removed {
                        removed = Some(file.key.clone());
                    }
                }
            });
        });
        let response = shown.response;
        ui.ctx().accesskit_node_builder(id, |node| node.set_label(self.label));
        if response.has_focus() {
            let p = foundations::palette(ui);
            ui.painter().rect_stroke(
                response.rect,
                foundations::RADIUS_BASE,
                Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                egui::StrokeKind::Outside,
            );
        }
        let held = ui.memory(|memory| {
            files.iter().zip(&ids).enumerate().find_map(|(at, (_, file))| {
                [Control::Name, Control::Remove]
                    .into_iter()
                    .find(|control| memory.has_focus(control.id(*file)))
                    .map(|control| Held {
                        file: *file,
                        at,
                        control,
                    })
            })
        });
        ui.data_mut(|data| data.insert_temp(id, held));
        AttachmentsOutput {
            response,
            opened,
            removed,
        }
    }

    /// The width the files take with nothing wrapping: the widest row's.
    fn natural_width<K>(&self, ui: &Ui, files: &[AttachedFile<'_, K>]) -> f32 {
        let width = |text: &str, font: FontId| {
            ui.painter()
                .layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER)
                .size()
                .x
        };
        let control = if self.removable {
            let label = (self.remove_label)("");
            foundations::SPACE_2 + IconButton::new(&label, Icon::X).size(ui).x
        } else {
            0.0
        };
        let around = 2.0 * (foundations::BORDER_WIDTH + foundations::SPACE_3)
            + foundations::TEXT_LARGE
            + foundations::SPACE_2
            + control;
        let words = files.iter().map(|file| {
            let name = match file.state {
                FileState::Uploading(done) => {
                    let label = (self.uploading_label)(file.name);
                    progress(&label, done).natural_width(ui)
                }
                _ => width(file.name, base()),
            };
            let details: Vec<f32> = [file.kind, file.size]
                .into_iter()
                .flatten()
                .map(|detail| width(detail, small()))
                .collect();
            // At most two details: the count is exact as a float.
            #[allow(clippy::cast_precision_loss)]
            let gaps = details.len().saturating_sub(1) as f32 * foundations::SPACE_2;
            let error = match file.state {
                FileState::Error(error) => width(error, small()),
                _ => 0.0,
            };
            name.max(details.iter().sum::<f32>() + gaps).max(error)
        });
        around + words.fold(0.0, f32::max)
    }

    /// The control to focus when the file `held` had the focus on has left:
    /// the same control on the file in its place, or on the file before it
    /// when it was the last, else that file's first control. `None` when no
    /// file, or no control, is left.
    fn replacement<K>(&self, files: &[AttachedFile<'_, K>], ids: &[Id], held: Held) -> Option<Id> {
        let at = held.at.min(files.len().checked_sub(1)?);
        let file = &files[at];
        let has = |control: Control| match control {
            Control::Name => file.is_link(),
            Control::Remove => self.removable,
        };
        let control = [held.control, Control::Name, Control::Remove]
            .into_iter()
            .find(|control| has(*control))?;
        Some(control.id(ids[at]))
    }

    /// One file's row. Returns what the person asked of it.
    fn file<K>(&self, ui: &mut Ui, file: &AttachedFile<'_, K>, id: Id) -> Asked {
        let p = foundations::palette(ui);
        let mut asked = Asked::default();
        let item = UiBuilder::new().accessibility_role(Role::ListItem);
        let frame = egui::Frame::new()
            .fill(p.paper)
            .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
            .corner_radius(foundations::RADIUS_PANEL)
            .inner_margin(egui::Margin::symmetric(
                foundations::margin(foundations::SPACE_3),
                foundations::margin(foundations::SPACE_2),
            ));
        let remove_label = (self.remove_label)(file.name);
        let remove = IconButton::new(&remove_label, Icon::X).id(Control::Remove.id(id));
        let button = if self.removable {
            remove.size(ui).x + foundations::SPACE_2
        } else {
            0.0
        };
        let edges = 2.0 * (foundations::BORDER_WIDTH + foundations::SPACE_2);
        // The words are centred in the row, as the icon and the button
        // are. egui places them from the top, so they are placed by the
        // height they took the pass before, and a change of height draws
        // the pass again.
        let fitted = id.with("words height");
        let remembered: f32 = ui.data(|data| data.get_temp(fitted)).unwrap_or(0.0);
        let control = if self.removable {
            remove.size(ui).y
        } else {
            0.0
        };
        ui.scope_with_bounds(item, |ui| {
            frame.show(ui, |ui| {
                let row = Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(
                        ui.available_width(),
                        (foundations::target_size(ui) - edges).max(remembered).max(control),
                    ),
                );
                let (glyph, colour) = match file.state {
                    FileState::Error(_) => (Icon::CircleAlert, p.error_emphasis),
                    _ => (Icon::File, p.ink),
                };
                let square = egui::Vec2::splat(foundations::TEXT_LARGE);
                let icon = Rect::from_min_size(
                    egui::pos2(row.left(), row.center().y - square.y / 2.0),
                    square,
                );
                icons::paint(ui.painter(), icon, glyph, colour);
                let left = icon.right() + foundations::SPACE_2;
                let column = Rect::from_min_max(
                    egui::pos2(left, row.center().y - remembered / 2.0),
                    egui::pos2(
                        row.right() - button,
                        row.bottom().max(row.center().y + remembered / 2.0),
                    ),
                );
                let layout = egui::Layout::top_down(egui::Align::Min);
                let mut words = ui.new_child(UiBuilder::new().max_rect(column).layout(layout));
                words.spacing_mut().item_spacing = egui::Vec2::ZERO;
                // Rows as tall as their words, not as a control.
                words.spacing_mut().interact_size.y = 0.0;
                asked.opened = self.words(&mut words, file, id, p);
                let took = words.min_rect().height();
                if (took - remembered).abs() > 0.5 {
                    ui.data_mut(|data| data.insert_temp(fitted, took));
                    ui.ctx().request_discard("an attachment's words changed height");
                }
                if self.removable {
                    let size = remove.size(ui);
                    let place = Rect::from_min_size(
                        egui::pos2(row.right() - size.x, row.center().y - size.y / 2.0),
                        size,
                    );
                    let mut end = ui.new_child(UiBuilder::new().max_rect(place));
                    asked.removed = end.add(remove).clicked();
                }
                ui.allocate_rect(row, Sense::hover());
            });
        });
        asked
    }

    /// A file's name or progress, kind and size, and error words. Returns
    /// whether the name link was followed.
    fn words<K>(&self, ui: &mut Ui, file: &AttachedFile<'_, K>, id: Id, p: Palette) -> bool {
        let mut opened = false;
        match file.state {
            FileState::Uploading(done) => {
                let label = (self.uploading_label)(file.name);
                ui.add(progress(&label, done));
            }
            _ if file.is_link() => {
                let width = ui.available_width();
                let galley = atoms::link_galley(ui, file.name, width);
                let height = galley.size().y.max(foundations::target_size(ui));
                let size = egui::vec2(width, height);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let response = ui.interact(rect, Control::Name.id(id), Sense::click());
                opened = atoms::finish_link(ui, rect, response, galley, file.name).clicked();
            }
            _ => {
                ui.add(words(file.name, base(), p.ink));
            }
        }
        if file.kind.is_some() || file.size.is_some() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = foundations::SPACE_2;
                for detail in [file.kind, file.size].into_iter().flatten() {
                    ui.add(words(detail, small(), p.muted));
                }
            });
        }
        if let FileState::Error(error) = file.state {
            ui.add(words(error, small(), p.error_emphasis));
        }
        opened
    }
}

/// A file's control that can hold the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    /// The name, as a link.
    Name,
    /// The remove button.
    Remove,
}

impl Control {
    /// The control's id on the file with the id `file`.
    fn id(self, file: Id) -> Id {
        match self {
            Self::Name => file.with("name"),
            Self::Remove => file.with("remove"),
        }
    }
}

/// Which control of which file had the focus, and where that file was.
#[derive(Clone, Copy, Debug)]
struct Held {
    file: Id,
    at: usize,
    control: Control,
}

/// What the person asked of one file.
#[derive(Clone, Copy, Debug, Default)]
struct Asked {
    opened: bool,
    removed: bool,
}

/// An upload's progress named `label`: `done` percent, or unknown.
fn progress(label: &str, done: Option<f32>) -> Progress<'_> {
    let progress = Progress::new(label);
    match done {
        Some(percent) => progress.value(percent, 100.0),
        None => progress,
    }
}

/// `--armature-text-base`.
fn base() -> FontId {
    FontId::proportional(foundations::TEXT_BASE)
}

/// `--armature-text-small`.
fn small() -> FontId {
    FontId::proportional(foundations::TEXT_SMALL)
}

/// The line height of `font`.
fn line(font: &FontId) -> f32 {
    font.size * foundations::LINE_HEIGHT
}

/// `text` in `font` and `colour` at Armature's line height, wrapping
/// anywhere when a word is too long for the line.
fn words(text: &str, font: FontId, colour: Color32) -> egui::Label {
    let height = line(&font);
    egui::Label::new(egui::RichText::new(text).font(font).line_height(Some(height)).color(colour))
        .wrap_mode(egui::TextWrapMode::Wrap)
}
