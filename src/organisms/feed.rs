//! Armature's feed: a scrolling list of articles that loads more at either
//! end as a person reads, as the APG Feed.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::keys;
use egui::{AsIdSalt, Id, IdSalt, Key, Rect, Role, Sense, Stroke, Ui, UiBuilder};

/// An end of a [`Feed`], where it can load more articles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeedEnd {
    /// Before the first article: older entries in an activity stream.
    Before,
    /// After the last article: newer entries.
    After,
}

/// One article of a [`Feed`]: its key and the words assistive technology
/// meets it by.
#[derive(Clone, Copy, Debug)]
pub struct FeedArticle<'a, K> {
    /// What tells the article apart from the others for as long as it is in
    /// the feed, as the article moves.
    pub key: K,
    /// The words that tell the article apart, such as its author and time:
    /// its accessible name.
    pub label: &'a str,
    /// Its main content in words: its accessible description.
    pub description: &'a str,
}

/// What the person asked of a [`Feed`] this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[must_use = "load more articles when the feed asks"]
pub struct FeedOutput {
    /// The end to load more articles at. Set [`Feed::loading`] to it until
    /// they arrive.
    pub load: Option<FeedEnd>,
}

/// A scrolling list of articles that loads more at either end as a person
/// reads, such as an activity stream or a conversation: Armature's `feed`
/// organism, the WAI-ARIA Feed pattern.
///
/// The application owns the articles, in order, and says with
/// [`Feed::more`] whether it has more before the first and after the last.
/// Each article is a Tab stop, followed by the controls in it. With the
/// focus on an article or in one, Page Down and Page Up move it to the next
/// or previous article; past the last or the first, when there is more,
/// they ask for more and move the focus on when it arrives. Ctrl+End and
/// Ctrl+Home move the focus to the first control after the feed and the
/// last one before it. A text input, an [`atoms::Select`] or an
/// [`atoms::MultiSelect`] in an article keeps these keys.
///
/// The focus reaching the first or last article asks for more at that end,
/// and so does a scroll that brings it into view; a scroll while it is
/// already in view does not, and nothing loads on a timer. The feed asks
/// once, through [`FeedOutput::load`]; set [`Feed::loading`] to that end
/// until the articles arrive, and the feed is busy and shows a spinner
/// there. The articles in view keep their place in the enclosing
/// [`egui::ScrollArea`] as articles arrive before them, and a feed scrolled
/// to its end stays there as articles arrive after the last. When the
/// focused article leaves, the focus moves to the next article, or the
/// previous one when it was the last. A feed with no articles and no more
/// says "No items".
///
/// Each article is named by its label and described by its description,
/// with its position, and the feed's size while there is no more to load.
/// `draw` draws the article at an index; the feed puts `space-3` around it
/// and a line between articles.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Paragraph;
/// use armature_egui::organisms::{Feed, FeedArticle};
///
/// let entries = [("Ada Lovelace", "Ada updated the March invoice.")];
/// let articles: Vec<_> = entries
///     .iter()
///     .enumerate()
///     .map(|(key, (who, what))| FeedArticle { key, label: who, description: what })
///     .collect();
/// let shown = Feed::new("activity", "Activity").more(true, false).show(ui, &articles, |ui, at| {
///     ui.add(Paragraph::new(entries[at].1));
/// });
/// if let Some(end) = shown.load {
///     // Fetch more at `end`, and pass `.loading(Some(end))` until they arrive.
/// }
/// # });
/// ```
#[must_use = "show the feed with `Feed::show`"]
pub struct Feed<'a> {
    id_salt: IdSalt,
    label: &'a str,
    more_before: bool,
    more_after: bool,
    loading: Option<FeedEnd>,
    loading_label: &'a str,
    empty_label: &'a str,
}

impl<'a> Feed<'a> {
    /// A feed named `label`, with no more to load. `id_salt` tells feeds
    /// apart.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            more_before: false,
            more_after: false,
            loading: None,
            loading_label: "Loading",
            empty_label: "No items",
        }
    }

    /// Whether the application has more articles before the first and
    /// after the last.
    pub const fn more(mut self, before: bool, after: bool) -> Self {
        self.more_before = before;
        self.more_after = after;
        self
    }

    /// The end the application is loading articles at, `None` when it is
    /// not loading. The feed is busy and shows a spinner at that end.
    pub const fn loading(mut self, end: Option<FeedEnd>) -> Self {
        self.loading = end;
        self
    }

    /// The words beside the spinner while loading. Default "Loading".
    pub const fn loading_label(mut self, words: &'a str) -> Self {
        self.loading_label = words;
        self
    }

    /// The words of a feed with no articles and no more. Default "No
    /// items".
    pub const fn empty_label(mut self, words: &'a str) -> Self {
        self.empty_label = words;
        self
    }

    const fn has_more(&self, end: FeedEnd) -> bool {
        match end {
            FeedEnd::Before => self.more_before,
            FeedEnd::After => self.more_after,
        }
    }

    /// Draw the feed of `articles`, with `draw` drawing the article at each
    /// index, and return what the person asked for.
    pub fn show<K: AsIdSalt>(
        self,
        ui: &mut Ui,
        articles: &[FeedArticle<'_, K>],
        mut draw: impl FnMut(&mut Ui, usize),
    ) -> FeedOutput {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        let ids: Vec<Id> = articles.iter().map(|article| id.with(&article.key)).collect();
        let remembered: Option<Memory> = ui.data(|data| data.get_temp(id));
        // Only a scroll brings an end into view: not opening the feed, and
        // not articles arriving or leaving.
        let scrolled = remembered.as_ref().is_some_and(|memory| memory.keys == ids);
        let mut memory = remembered.unwrap_or_default();
        let mut asking = Asking {
            feed: &self,
            // The feed asks once, until it has been busy and is no longer.
            asked: memory.asked.filter(|_| self.loading.is_some()),
            load: None,
        };
        let markers = (id.with("start"), id.with("end"));
        let focus = focused_article(ui, &ids, &memory.keys, markers);
        arrive(ui, &ids, &mut memory.pending, self.loading.is_some());
        restore_focus(ui, &ids, &memory, focus);
        if let Some(at) = focus
            && let Some(end) = keyed(ui, &ids, at, markers)
        {
            asking.ask(end);
            memory.pending = Some((end, ids[at]));
        }
        // The rows stack flush, as Armature's block layout stacks them.
        let (rects, top, bottom) = ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.interact(Rect::NOTHING, markers.0, Sense::hover());
                let top = ui.cursor().top();
                if self.loading == Some(FeedEnd::Before) {
                    loading_row(ui, self.loading_label, p);
                }
                let rects = self.articles(ui, articles, &ids, &mut draw, p);
                if self.loading == Some(FeedEnd::After) {
                    loading_row(ui, self.loading_label, p);
                }
                if articles.is_empty() && !self.more_before && !self.more_after {
                    egui::Frame::new()
                        .inner_margin(foundations::margin(foundations::SPACE_3))
                        .show(ui, |ui| ui.add(atoms::Paragraph::new(self.empty_label).muted()));
                }
                let bottom = ui.min_rect().bottom();
                ui.interact(Rect::NOTHING, markers.1, Sense::hover());
                (rects, top, bottom)
            })
            .inner;
        let view = ui.clip_rect();
        let ends = ends_in_view(&rects, view);
        if scrolled && ends.0 && !memory.ends.0 {
            asking.ask(FeedEnd::Before);
        }
        if scrolled && ends.1 && !memory.ends.1 {
            asking.ask(FeedEnd::After);
        }
        let focus = focused_article(ui, &ids, &memory.keys, markers);
        if let Some(at) = focus
            && memory.focused != Some(ids[at])
        {
            reach(at, ids.len(), &mut asking);
        }
        let load = asking.load;
        memory.asked = asking.asked;
        memory.ends = ends;
        keep_place(ui, &mut memory, &ids, &rects, (top, bottom), view);
        memory.focused = focus.map(|at| ids[at]);
        memory.keys = ids;
        ui.data_mut(|data| data.insert_temp(id, memory));
        FeedOutput { load }
    }

    /// The feed region and its articles. Returns each article's rect.
    fn articles<K>(
        &self,
        ui: &mut Ui,
        articles: &[FeedArticle<'_, K>],
        ids: &[Id],
        draw: &mut impl FnMut(&mut Ui, usize),
        p: Palette,
    ) -> Vec<Rect> {
        let known = !self.more_before && !self.more_after;
        let busy = self.loading.is_some();
        let region = UiBuilder::new().id_salt("articles").accessibility_role(Role::Feed);
        let shown = ui.scope_with_bounds(region, |ui| {
            articles
                .iter()
                .enumerate()
                .map(|(at, article)| {
                    let size = known.then_some(articles.len());
                    article_box(ui, ids[at], article, (at, size), draw, p)
                })
                .collect()
        });
        ui.ctx().accesskit_node_builder(shown.response.id, |node| {
            node.set_label(self.label);
            if busy {
                node.set_busy();
            }
        });
        shown.inner
    }
}

/// Asks for more at an end, once until the feed is no longer busy.
struct Asking<'f, 'a> {
    feed: &'f Feed<'a>,
    asked: Option<FeedEnd>,
    load: Option<FeedEnd>,
}

impl Asking<'_, '_> {
    fn ask(&mut self, end: FeedEnd) {
        if self.feed.has_more(end) && self.asked.is_none() && self.feed.loading.is_none() {
            self.asked = Some(end);
            self.load = Some(end);
        }
    }
}

/// What a feed keeps between frames.
#[derive(Clone, Debug, Default)]
struct Memory {
    /// The articles' ids, in order.
    keys: Vec<Id>,
    /// The article that held the focus, or held a control that did.
    focused: Option<Id>,
    /// Whether the first and the last article were in view.
    ends: (bool, bool),
    /// The end the feed asked for, until it stops being busy.
    asked: Option<FeedEnd>,
    /// A Page Down or Page Up past an end, from an article, waiting for the
    /// article beyond it.
    pending: Option<(FeedEnd, Id)>,
    /// The first article in view and the distance of its bottom from the
    /// feed's top. Its bottom, because its top moves by the line above it
    /// when an article arrives before it.
    anchor: Option<(Id, f32)>,
    /// Whether the feed's end was in view.
    at_end: bool,
}

/// One article: its frame, focus ring, line and node. Returns its rect.
fn article_box<K>(
    ui: &mut Ui,
    id: Id,
    article: &FeedArticle<'_, K>,
    (at, size): (usize, Option<usize>),
    draw: &mut impl FnMut(&mut Ui, usize),
    p: Palette,
) -> Rect {
    let line = if at > 0 {
        foundations::BORDER_WIDTH
    } else {
        0.0
    };
    let builder = UiBuilder::new()
        .scope_id(id)
        .sense(Sense::click())
        .accessibility_role(Role::Article);
    let shown = ui.scope_with_bounds(builder, |ui| {
        let space = foundations::margin(foundations::SPACE_3);
        let margin = egui::Margin {
            top: space + foundations::margin(line),
            ..egui::Margin::same(space)
        };
        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.set_width(ui.available_width());
            draw(ui, at);
        });
    });
    let response = shown.response;
    let rect = response.rect;
    if response.clicked() {
        response.request_focus();
    }
    if at > 0 {
        let y = rect.top() + line / 2.0;
        ui.painter()
            .hline(rect.x_range(), y, Stroke::new(foundations::BORDER_WIDTH, p.line));
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(foundations::FOCUS_WIDTH, p.focus),
            egui::StrokeKind::Inside,
        );
    }
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_label(article.label);
        node.set_description(article.description);
        node.set_position_in_set(at);
        if let Some(size) = size {
            node.set_size_of_set(size);
        }
    });
    rect
}

/// The spinner and its words, centred on a line of Armature's line height,
/// with `space-3` around them.
fn loading_row(ui: &mut Ui, words: &str, p: Palette) {
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(p.muted);
        egui::Frame::new()
            .inner_margin(foundations::margin(foundations::SPACE_3))
            .show(ui, |ui| {
                let line = foundations::TEXT_BASE * foundations::LINE_HEIGHT;
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), line),
                    egui::Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| ui.add(atoms::Spinner::new().label(words).show_label()),
                );
            });
    });
}

/// The article of `ids` that holds the focus, or holds the focused control.
/// A control's article comes from the order the widgets took last frame,
/// when the feed's articles were `previous`: the last of them that starts
/// before the focused widget, when it is between the feed's markers. An
/// article that has left holds nothing.
fn focused_article(ui: &Ui, ids: &[Id], previous: &[Id], (start, end): (Id, Id)) -> Option<usize> {
    let focused = ui.memory(egui::Memory::focused)?;
    let now = |article: Id| ids.iter().position(|id| *id == article);
    if ids.contains(&focused) || previous.contains(&focused) {
        return now(focused);
    }
    let holder = ui.ctx().viewport(|viewport| {
        let widgets = &viewport.prev_pass.widgets;
        let (layer, order) = widgets.order(focused)?;
        let inside = |marker| widgets.order(marker).filter(|(at, _)| *at == layer);
        let (_, first) = inside(start)?;
        let (_, last) = inside(end)?;
        if order <= first || order >= last {
            return None;
        }
        previous
            .iter()
            .filter_map(|id| {
                widgets
                    .order(*id)
                    .filter(|(l, o)| *l == layer && *o < order)
                    .map(|(_, o)| (o, *id))
            })
            .max_by_key(|(order, _)| *order)
            .map(|(_, id)| id)
    })?;
    now(holder)
}

/// Page Down, Page Up, Ctrl+End and Ctrl+Home with the focus on article
/// `at` or in it. Returns the end to ask for more at, when a Page key goes
/// past the last or the first article.
fn keyed(ui: &Ui, ids: &[Id], at: usize, markers: (Id, Id)) -> Option<FeedEnd> {
    if keys::focus_keeps_page_keys(ui) {
        return None;
    }
    let mut past = None;
    for (key, modifiers) in keys::pressed(ui) {
        if modifiers.alt || modifiers.mac_cmd {
            continue;
        }
        match (key, modifiers.ctrl || modifiers.command) {
            (Key::PageDown, false) => match ids.get(at + 1) {
                Some(next) => focus(ui, *next),
                None => past = Some(FeedEnd::After),
            },
            (Key::PageUp, false) => match at.checked_sub(1) {
                Some(previous) => focus(ui, ids[previous]),
                None => past = Some(FeedEnd::Before),
            },
            (Key::End, true) => leave(ui, markers.1, true),
            (Key::Home, true) => leave(ui, markers.0, false),
            _ => {}
        }
    }
    past
}

/// Give `id` the focus and bring it into view.
fn focus(ui: &Ui, id: Id) {
    ui.memory_mut(|memory| memory.request_focus(id));
    if let Some(rect) = ui.ctx().read_response(id).map(|response| response.rect) {
        ui.scroll_to_rect(rect, None);
    }
}

/// Move the focus to the first focusable widget after the `marker` that
/// ends the feed, or the last one before the `marker` that starts it.
fn leave(ui: &Ui, marker: Id, after: bool) {
    let target = ui.ctx().viewport(|viewport| {
        let widgets = &viewport.prev_pass.widgets;
        let (layer, at) = widgets.order(marker)?;
        let mut outside = widgets
            .get_layer(layer)
            .enumerate()
            .filter(|(order, widget)| {
                widget.enabled
                    && widget.sense.is_focusable()
                    && if after { *order > at } else { *order < at }
            })
            .map(|(_, widget)| widget.id);
        if after {
            outside.next()
        } else {
            outside.last()
        }
    });
    if let Some(target) = target {
        ui.memory_mut(|memory| memory.request_focus(target));
    }
}

/// Ask for more as the focus arrives at the first or last article.
fn reach(at: usize, count: usize, asking: &mut Asking<'_, '_>) {
    if at == 0 {
        asking.ask(FeedEnd::Before);
    }
    if at + 1 == count {
        asking.ask(FeedEnd::After);
    }
}

/// Move the focus to the article that arrived beyond the one a Page key
/// left, or give up waiting once the feed is no longer busy.
fn arrive(ui: &Ui, ids: &[Id], pending: &mut Option<(FeedEnd, Id)>, busy: bool) {
    let Some((end, from)) = *pending else { return };
    let beyond = ids.iter().position(|id| *id == from).and_then(|at| match end {
        FeedEnd::After => ids.get(at + 1),
        FeedEnd::Before => at.checked_sub(1).map(|before| &ids[before]),
    });
    if let Some(next) = beyond {
        *pending = None;
        focus(ui, *next);
    } else if !busy {
        *pending = None;
    }
}

/// When the article that held the focus has left, move the focus to the
/// next article that is still here, else the previous one.
fn restore_focus(ui: &Ui, ids: &[Id], memory: &Memory, focus_now: Option<usize>) {
    let Some(was) = memory.focused else { return };
    if focus_now.is_some() || ids.contains(&was) {
        return;
    }
    let Some(at) = memory.keys.iter().position(|id| *id == was) else {
        return;
    };
    let after = memory.keys[at + 1..].iter();
    let before = memory.keys[..at].iter().rev();
    if let Some(next) = after.chain(before).find(|id| ids.contains(id)) {
        ui.memory_mut(|memory| memory.request_focus(*next));
    }
}

/// Whether the first and last articles are in `view`.
fn ends_in_view(rects: &[Rect], view: Rect) -> (bool, bool) {
    let shows = |rect: &Rect| rect.bottom() > view.top() && rect.top() < view.bottom();
    match (rects.first(), rects.last()) {
        (Some(first), Some(last)) => (shows(first), shows(last)),
        _ => (false, false),
    }
}

/// Keep the reader's place as articles come and go: a feed that was
/// scrolled to its end stays there, and otherwise the first article in view
/// keeps its place. Then remember the place for the next frame.
fn keep_place(
    ui: &Ui,
    memory: &mut Memory,
    ids: &[Id],
    rects: &[Rect],
    (top, bottom): (f32, f32),
    view: Rect,
) {
    let mut moved = 0.0;
    if memory.at_end {
        moved = (bottom - view.bottom()).max(0.0);
    } else if let Some((anchor, offset)) = memory.anchor
        && let Some(at) = ids.iter().position(|id| *id == anchor)
    {
        moved = rects[at].bottom() - top - offset;
    }
    if moved.abs() > f32::EPSILON {
        ui.scroll_with_delta_animation(
            egui::vec2(0.0, -moved),
            egui::style::ScrollAnimation::none(),
        );
    }
    memory.at_end = bottom - moved <= view.bottom() + 1.0;
    memory.anchor = rects
        .iter()
        .position(|rect| rect.bottom() - moved > view.top())
        .map(|at| (ids[at], rects[at].bottom() - top));
}
