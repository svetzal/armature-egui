//! Armature's conversation: a log of messages that follows the newest.

use crate::a11y::BoundedScope as _;
use crate::atoms::{self, ButtonVariant};
use crate::foundations::{self, Palette};
use crate::icons::Icon;
use crate::keys;
use crate::modal;
use crate::molecules::group_digits;
use egui::style::ScrollAnimation;
use egui::{
    Align, AsIdSalt, Id, IdSalt, Key, Layout, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder,
    accesskit,
};

/// A scrolling log of messages, oldest first and newest last, that keeps
/// the newest in view while the reader is there: Armature's
/// `conversation` organism, a message scroller with the ARIA log role.
///
/// The log is one Tab stop, named by its label, and a polite live region,
/// so a message that arrives is announced. With the focus on it, Up and
/// Down scroll by a line, Page Up, Page Down, Space and Shift+Space by a
/// page, and Home and End to the oldest and the newest message. After it
/// come the controls inside the messages, in order. It is not a feed:
/// messages are not Tab stops, and it does not load earlier messages.
///
/// It opens at the newest message. The reader is at the newest while the
/// end of the log is within the target size of the bottom of the view.
/// While they are, a new message, a message that grows or a change of size
/// keeps the newest in view; when they have scrolled back, the view stays
/// where it is. [`Conversation::to_newest`] sends the log to the newest,
/// such as after the reader sends a message, and it follows again.
///
/// While the reader is away from the newest, a jump control shows at the
/// bottom of the log, outside it: "Jump to newest", or the count of
/// messages that arrived since they left, such as "3 new messages".
/// Activating it goes to the newest, hides it and moves the focus to the
/// log. Every move is instant. Until the first message, the log says
/// "Nothing has been said yet."
///
/// `draw` draws the message at an index, usually with
/// [`crate::molecules::Message`]; the log puts `space-3` between and around
/// them. It is as tall as its messages, and no taller than the height its
/// container gives it or 60% of the window.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::Message;
/// use armature_egui::organisms::Conversation;
///
/// let said = [("Ada Lovelace", "Is the March invoice ready?"), ("You", "Sending it now.")];
/// Conversation::new("support", "Support chat").show(ui, &[0, 1], |ui, at| {
///     let (who, words) = said[at];
///     if at == 1 {
///         ui.add(Message::end(who, words));
///     } else {
///         ui.add(Message::start(who, words));
///     }
/// });
/// # });
/// ```
#[must_use = "show the conversation with `Conversation::show`"]
pub struct Conversation<'a> {
    id_salt: IdSalt,
    label: &'a str,
    to_newest: bool,
    empty_label: &'a str,
    jump_label: &'a str,
    one_new_label: &'a str,
    new_label: Box<dyn Fn(&str) -> String + 'a>,
}

impl<'a> Conversation<'a> {
    /// A conversation named `label`. `id_salt` tells conversations apart.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            to_newest: false,
            empty_label: "Nothing has been said yet.",
            jump_label: "Jump to newest",
            one_new_label: "1 new message",
            new_label: Box::new(|count| format!("{count} new messages")),
        }
    }

    /// When `go` is true, send the log to the newest message this frame,
    /// wherever the reader was, so that it follows again.
    pub const fn to_newest(mut self, go: bool) -> Self {
        self.to_newest = go;
        self
    }

    /// The words of the log before its first message. Default "Nothing
    /// has been said yet."
    pub const fn empty_label(mut self, words: &'a str) -> Self {
        self.empty_label = words;
        self
    }

    /// The jump control's words when no message has arrived since the
    /// reader left the newest. Default "Jump to newest".
    pub const fn jump_label(mut self, words: &'a str) -> Self {
        self.jump_label = words;
        self
    }

    /// The jump control's words for one new message. Default "1 new
    /// message".
    pub const fn one_new_label(mut self, words: &'a str) -> Self {
        self.one_new_label = words;
        self
    }

    /// The jump control's words for more than one new message, from the
    /// count with its digits grouped, such as "1,204". Default "{count} new
    /// messages".
    pub fn new_label(mut self, words: impl Fn(&str) -> String + 'a) -> Self {
        self.new_label = Box::new(words);
        self
    }

    /// The jump control's words for `count` new messages.
    fn jump_words(&self, count: usize) -> String {
        match count {
            0 => self.jump_label.to_owned(),
            1 => self.one_new_label.to_owned(),
            _ => (self.new_label)(&group_digits(count)),
        }
    }

    /// Draw the log of the messages with `keys`, oldest first, with `draw`
    /// drawing the message at each index. Returns the log's response.
    pub fn show<K: AsIdSalt>(
        self,
        ui: &mut Ui,
        keys: &[K],
        mut draw: impl FnMut(&mut Ui, usize),
    ) -> Response {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        let ids: Vec<Id> = keys.iter().map(|key| id.with(key)).collect();
        let remembered: Option<Memory> = ui.data(|data| data.get_temp(id));
        let opening = remembered.is_none();
        let mut memory = remembered.unwrap_or_default();
        let focused = ui.memory(|m| m.has_focus(id));
        let moves = if focused { scroll_keys(ui) } else { Vec::new() };
        let tallest = ui.ctx().content_rect().height() * MAX_SHARE;
        let height = ui.available_height().min(tallest);
        let log = UiBuilder::new()
            .scope_id(id)
            .sense(Sense::focusable_noninteractive())
            .accessibility_role(Role::Log);
        let shown = ui.scope_with_bounds(log, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("scroll")
                .max_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = foundations::SPACE_3;
                    let space = foundations::margin(foundations::SPACE_3);
                    egui::Frame::new().inner_margin(space).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if ids.is_empty() {
                            ui.add(atoms::Paragraph::new(self.empty_label).muted());
                        }
                        for at in 0..ids.len() {
                            draw(ui, at);
                        }
                    });
                    let content = ui.min_rect();
                    let view = ui.clip_rect();
                    let changed = (content.height() - memory.content).abs() > 0.5
                        || (view.height() - memory.view).abs() > 0.5;
                    let follow =
                        opening || self.to_newest || memory.jumped || (memory.at_newest && changed);
                    apply(ui, &moves, content, view, follow);
                    memory.content = content.height();
                    memory.view = view.height();
                })
        });
        let scroll = shown.inner;
        let response = shown.response;
        let rect = response.rect;
        let end = scroll.content_size.y - scroll.state.clamped_offset().y;
        let at_newest = end - scroll.inner_rect.height() <= foundations::target_size(ui)
            || memory.jumped
            || self.to_newest;
        memory.jumped = false;
        if at_newest {
            memory.away = Away::No;
        } else if matches!(memory.away, Away::No) {
            memory.away = Away::Since(ids.last().copied());
        }
        memory.at_newest = at_newest;
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_label(self.label);
            node.set_live(accesskit::Live::Polite);
        });
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                0.0,
                Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                egui::StrokeKind::Inside,
            );
        }
        if !at_newest {
            let count = match memory.away {
                Away::Since(left) => arrived(&ids, left),
                Away::No => 0,
            };
            if jump(ui, rect, &self.jump_words(count), p) {
                memory.jumped = true;
                ui.memory_mut(|m| m.request_focus(id));
                ui.ctx().request_repaint();
            }
        }
        ui.data_mut(|data| data.insert_temp(id, memory));
        response
    }
}

/// The most of the window's height a log takes.
const MAX_SHARE: f32 = 0.6;

/// What a conversation keeps between frames.
#[derive(Clone, Copy, Debug, Default)]
struct Memory {
    /// Whether the reader was at the newest.
    at_newest: bool,
    /// Whether the reader is away from the newest, and since which message.
    away: Away,
    /// Whether the jump control was activated.
    jumped: bool,
    /// The height of the messages and of the view.
    content: f32,
    view: f32,
}

/// Whether the reader is away from the newest message.
#[derive(Clone, Copy, Debug, Default)]
enum Away {
    /// At the newest.
    #[default]
    No,
    /// Away since this was the newest message, or since there was none.
    Since(Option<Id>),
}

/// How many messages came after `left`, the newest when the reader left.
fn arrived(ids: &[Id], left: Option<Id>) -> usize {
    match left {
        None => ids.len(),
        Some(left) => ids.iter().position(|id| *id == left).map_or(0, |at| ids.len() - at - 1),
    }
}

/// A move a key asks of the log.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Move {
    /// By this many lines; negative is toward the oldest.
    Lines(f32),
    /// By this many pages; negative is toward the oldest.
    Pages(f32),
    /// To the oldest message.
    Oldest,
    /// To the newest message.
    Newest,
}

/// The scroll keys pressed with the focus on the log.
fn scroll_keys(ui: &Ui) -> Vec<Move> {
    let mut moves = Vec::new();
    for (key, modifiers) in keys::pressed(ui) {
        let shift = modifiers.shift_only();
        if !(modifiers.is_none() || shift && key == Key::Space) {
            continue;
        }
        moves.push(match key {
            Key::ArrowUp => Move::Lines(-1.0),
            Key::ArrowDown => Move::Lines(1.0),
            Key::PageUp => Move::Pages(-1.0),
            Key::Space if shift => Move::Pages(-1.0),
            Key::PageDown | Key::Space => Move::Pages(1.0),
            Key::Home => Move::Oldest,
            Key::End => Move::Newest,
            _ => continue,
        });
        if matches!(key, Key::ArrowUp | Key::ArrowDown) {
            keys::hold_focus(ui);
        }
    }
    moves
}

/// Scroll the log's content, drawn in `content` and seen through `view`:
/// by the keys' `moves`, then to the newest when it should `follow`.
fn apply(ui: &Ui, moves: &[Move], content: Rect, view: Rect, follow: bool) {
    let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
    let instant = ScrollAnimation::none();
    let to_newest = || {
        let end = Rect::from_min_max(content.left_bottom(), content.right_bottom());
        ui.scroll_to_rect_animation(end, Some(Align::BOTTOM), instant);
    };
    for step in moves {
        match step {
            Move::Lines(by) => ui.scroll_with_delta_animation(egui::vec2(0.0, -by * line), instant),
            Move::Pages(by) => {
                let page = (view.height() - line).max(line);
                ui.scroll_with_delta_animation(egui::vec2(0.0, -by * page), instant);
            }
            Move::Oldest => {
                let start = Rect::from_min_max(content.left_top(), content.right_top());
                ui.scroll_to_rect_animation(start, Some(Align::TOP), instant);
            }
            Move::Newest => to_newest(),
        }
    }
    if follow {
        to_newest();
    }
}

/// The jump control: a secondary button with the down arrow, centred
/// `space-3` above the bottom of the log in `log`, casting the overlay
/// shadow. Returns whether it was activated.
fn jump(ui: &mut Ui, log: Rect, words: &str, p: Palette) -> bool {
    let room = log.shrink2(egui::vec2(0.0, foundations::SPACE_3));
    let layout = Layout::bottom_up(Align::Center);
    let mut child = ui.new_child(UiBuilder::new().max_rect(room).layout(layout));
    let shadow = child.painter().add(egui::Shape::Noop);
    let button = atoms::Button::new(words)
        .variant(ButtonVariant::Secondary)
        .icon(Icon::ArrowDown);
    let response = child.add(button);
    let shape = modal::shadow(p).as_shape(response.rect, foundations::RADIUS_BASE);
    child.painter().set(shadow, shape);
    response.clicked()
}
