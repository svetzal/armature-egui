//! Messages that appear over the page and leave by themselves.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::icons::Icon;
use egui::{AsIdSalt, Id, IdSalt, Response, Role, Stroke, Ui, accesskit};

/// The kind of a toast in a [`ToastGroup`], which sets its tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToastKind {
    /// Something failed. It stays until a person dismisses it.
    Error,
    /// Something needs attention.
    Warning,
    /// Something finished as intended.
    Success,
    /// Information, in the neutral tone.
    Info,
}

impl ToastKind {
    /// Every kind, in the order the stack shows them from the top.
    const ALL: [Self; 4] = [Self::Error, Self::Warning, Self::Success, Self::Info];

    fn tone(self) -> atoms::Tone {
        match self {
            Self::Error => atoms::Tone::Error,
            Self::Warning => atoms::Tone::Warning,
            Self::Success => atoms::Tone::Success,
            Self::Info => atoms::Tone::Neutral,
        }
    }

    /// Whether the toast dismisses itself when its time runs out.
    fn times_out(self) -> bool {
        self != Self::Error
    }
}

/// A stack of toasts at the top trailing corner of the window: Armature's
/// `toast_group` organism.
///
/// The application owns the messages: at most one of each kind, set with
/// [`ToastGroup::message`], and whether it is disconnected from its server,
/// with [`ToastGroup::disconnected`]. [`ToastGroup::show`] returns the kind
/// to clear when a person dismisses a toast or its time runs out. A new
/// message of a kind replaces the one showing and restarts its time.
///
/// A toast never takes the focus. Each has a "Dismiss" icon button, a Tab
/// stop where the application draws the group; when a person dismisses a
/// toast from that button, the focus returns to where it was before it
/// entered the stack. An error toast stays until dismissed. Any other toast
/// dismisses itself after 8 seconds of egui's input time, pausing while the
/// pointer is over it or the focus is in it. The connection toast, "Connection
/// lost" and "Reconnecting…", shows while disconnected and has no button.
///
/// Errors and the connection toast are in an assertive alert region, the
/// others in a polite status region. Both regions are always present, so a
/// new toast is announced. Draw one group, once per frame.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{ToastGroup, ToastKind};
///
/// let mut saved = Some("Saved.");
/// if let Some(kind) = ToastGroup::new("toasts").message(ToastKind::Success, saved).show(ui) {
///     assert_eq!(kind, ToastKind::Success);
///     saved = None;
/// }
/// # });
/// ```
#[must_use = "show the toasts with `ToastGroup::show`"]
pub struct ToastGroup<'a> {
    id_salt: IdSalt,
    messages: [Option<&'a str>; 4],
    disconnected: bool,
    dismiss_label: &'a str,
    connection_title: &'a str,
    connection_label: &'a str,
    tone_words: crate::molecules::NoticeWords<'a>,
}

/// How long a toast other than an error shows, in seconds.
const TOAST_SECONDS: f64 = 8.0;

/// The time left on one toast, and the message it was started for.
#[derive(Clone, Debug)]
struct ToastTimer {
    message: String,
    left: f64,
    /// egui's input time when the time left was last counted.
    counted: f64,
}

impl<'a> ToastGroup<'a> {
    /// An empty group.
    pub fn new(id_salt: impl AsIdSalt) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            messages: [None; 4],
            disconnected: false,
            dismiss_label: "Dismiss",
            connection_title: "Connection lost",
            connection_label: "Reconnecting…",
            tone_words: crate::molecules::NoticeWords::ENGLISH,
        }
    }

    /// The message of `kind` to show, or `None` for no toast of that kind.
    pub fn message(mut self, kind: ToastKind, message: Option<&'a str>) -> Self {
        self.messages[kind as usize] = message;
        self
    }

    /// Show the connection toast while the application is disconnected.
    pub fn disconnected(mut self, disconnected: bool) -> Self {
        self.disconnected = disconnected;
        self
    }

    /// The dismiss buttons' name, in place of "Dismiss".
    pub fn dismiss_label(mut self, words: &'a str) -> Self {
        self.dismiss_label = words;
        self
    }

    /// The connection toast's title and words, in place of "Connection lost"
    /// and "Reconnecting…".
    pub fn connection_words(mut self, title: &'a str, label: &'a str) -> Self {
        self.connection_title = title;
        self.connection_label = label;
        self
    }

    /// The tone words each toast but an information one starts with, for
    /// assistive technology, in place of "Success", "Warning" and "Error".
    pub fn tone_words(mut self, words: crate::molecules::NoticeWords<'a>) -> Self {
        self.tone_words = words;
        self
    }

    /// Draw the stack. Returns the kind to clear, if a toast was dismissed or
    /// ran out of time this frame.
    pub fn show(self, ui: &mut Ui) -> Option<ToastKind> {
        let id = ui.make_persistent_id(self.id_salt);
        let before_id = id.with("before");
        let p = foundations::palette(ui);
        let room = ui.ctx().content_rect();
        let narrow = room.width() < NARROW_WIDTH;
        let width = if narrow {
            room.width() - foundations::SPACE_4 * 2.0
        } else {
            (foundations::SEARCH_WIDTH * 1.5).min(room.width() - foundations::SPACE_SHELL * 2.0)
        };
        let corner = if narrow {
            foundations::SPACE_4
        } else {
            foundations::SPACE_SHELL
        };
        let focused = ui.memory(egui::Memory::focused);
        let button_id = |kind: ToastKind| id.with(("dismiss", kind));
        let in_stack = ToastKind::ALL.into_iter().any(|kind| focused == Some(button_id(kind)));
        if !in_stack && let Some(outside) = focused {
            ui.data_mut(|data| data.insert_temp(before_id, outside));
        }
        let mut dismissed = None;
        egui::Area::new(id.with("stack"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-corner, corner))
            .show(ui.ctx(), |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                let alerts = egui::UiBuilder::new().accessibility_role(Role::Alert);
                let connection =
                    self.disconnected.then_some([self.connection_title, self.connection_label]);
                let warning = self.disconnected.then_some(self.tone_words.warning);
                let alert_words = warning
                    .into_iter()
                    .chain(connection.into_iter().flatten())
                    .chain(self.said(ToastKind::Error));
                ui.scope_with_bounds(alerts, |ui| {
                    live(ui, accesskit::Live::Assertive, alert_words);
                    if self.disconnected {
                        toast_frame(ui, p, |ui| {
                            crate::molecules::notice_with_words(
                                ui,
                                atoms::Tone::Warning,
                                Some(self.connection_title),
                                &self.tone_words,
                                |ui| ui.add(atoms::Paragraph::new(self.connection_label)),
                            );
                        });
                    }
                    dismissed = dismissed.or(self.toast(ui, id, ToastKind::Error, &button_id));
                });
                let statuses = egui::UiBuilder::new().accessibility_role(Role::Status);
                let status_words = [ToastKind::Warning, ToastKind::Success, ToastKind::Info]
                    .into_iter()
                    .flat_map(|kind| self.said(kind));
                ui.scope_with_bounds(statuses, |ui| {
                    live(ui, accesskit::Live::Polite, status_words);
                    for kind in [ToastKind::Warning, ToastKind::Success, ToastKind::Info] {
                        dismissed = dismissed.or(self.toast(ui, id, kind, &button_id));
                    }
                });
            });
        if let Some(kind) = dismissed
            && focused == Some(button_id(kind))
            && let Some(before) = ui.data(|data| data.get_temp::<Id>(before_id))
        {
            ui.memory_mut(|memory| memory.request_focus(before));
        }
        dismissed
    }

    /// What the toast of `kind` says, if it has a message: its tone words,
    /// if any, then the message.
    fn said(&self, kind: ToastKind) -> Vec<&'a str> {
        let Some(message) = self.messages[kind as usize] else {
            return Vec::new();
        };
        self.tone_words.of(kind.tone()).into_iter().chain([message]).collect()
    }

    /// One toast of `kind`, if it has a message. Returns `kind` when the
    /// person dismisses it or its time runs out.
    fn toast(
        &self,
        ui: &mut Ui,
        id: Id,
        kind: ToastKind,
        button_id: &dyn Fn(ToastKind) -> Id,
    ) -> Option<ToastKind> {
        let timer_id = id.with(("timer", kind));
        let Some(message) = self.messages[kind as usize] else {
            ui.data_mut(|data| data.remove::<ToastTimer>(timer_id));
            return None;
        };
        let p = foundations::palette(ui);
        let button = button_id(kind);
        let (response, clicked) = toast_frame(ui, p, |ui| {
            ui.horizontal_top(|ui| {
                let words = ui.available_width()
                    - foundations::compact_control(ui)
                    - ui.spacing().item_spacing.x;
                ui.allocate_ui(egui::vec2(words, 0.0), |ui| {
                    let words = &self.tone_words;
                    crate::molecules::notice_with_words(ui, kind.tone(), None, words, |ui| {
                        ui.add(atoms::Paragraph::new(message))
                    });
                });
                let dismiss = atoms::Button::new(self.dismiss_label)
                    .variant(atoms::ButtonVariant::Secondary)
                    .icon(Icon::X)
                    .icon_only()
                    .id(button);
                ui.add(dismiss).clicked()
            })
            .inner
        });
        if clicked {
            return Some(kind);
        }
        if !kind.times_out() {
            return None;
        }
        let now = ui.input(|input| input.time);
        let paused = response.contains_pointer() || ui.memory(|memory| memory.has_focus(button));
        let mut timer = ui
            .data(|data| data.get_temp::<ToastTimer>(timer_id))
            .filter(|timer| timer.message == message)
            .unwrap_or(ToastTimer {
                message: message.to_owned(),
                left: TOAST_SECONDS,
                counted: now,
            });
        if !paused {
            timer.left -= now - timer.counted;
        }
        timer.counted = now;
        if timer.left <= 0.0 {
            ui.data_mut(|data| data.remove::<ToastTimer>(timer_id));
            return Some(kind);
        }
        let wait = std::time::Duration::from_secs_f64(timer.left);
        ui.ctx().request_repaint_after(wait);
        ui.data_mut(|data| data.insert_temp(timer_id, timer));
        None
    }
}

/// Below this window width the toast stack spans the width.
const NARROW_WIDTH: f32 = 640.0;

/// Mark the region `ui` builds as a live region of `politeness`, named by
/// the `words` it shows, because AccessKit's platform adapters announce a
/// live region's name rather than the text inside it.
fn live<'w>(ui: &Ui, politeness: accesskit::Live, words: impl Iterator<Item = &'w str>) {
    let words = words.collect::<Vec<_>>().join(" ");
    ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
        node.set_live(politeness);
        if !words.is_empty() {
            node.set_label(words);
        }
    });
}

/// A toast's surface: paper, a line border and a shadow.
fn toast_frame<R>(ui: &mut Ui, p: Palette, contents: impl FnOnce(&mut Ui) -> R) -> (Response, R) {
    let shown = egui::Frame::new()
        .fill(p.paper)
        .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
        .corner_radius(foundations::RADIUS_PANEL)
        .inner_margin(foundations::margin(foundations::SPACE_2))
        .shadow(egui::Shadow {
            offset: [0, foundations::margin(foundations::SPACE_1)],
            blur: 12,
            spread: 0,
            color: p.shadow,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            contents(ui)
        });
    (shown.response, shown.inner)
}
