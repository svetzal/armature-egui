//! Armature's step list: the stages of a piece of work, or of a flow a
//! person moves through, each with its state in words. Its step row is the
//! one [`crate::molecules::Trace`] draws too.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use crate::molecules::StepState;
use egui::{AsIdSalt, FontId, Id, IdSalt, Rect, Response, Role, Sense, Ui, UiBuilder, accesskit};

/// Where a step of a [`StepList`] is. The words say it, never the icon,
/// colour, weight or motion alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepListState {
    /// Not started: no icon, "Not started".
    Waiting,
    /// The step the reader is on, in a flow they move through: no icon, its
    /// title emphasised, "Current" in ink.
    Current,
    /// Under way: a turning ring and "Running", a polite status.
    Running,
    /// Finished: the check icon and "Done".
    Done,
    /// Failed: the circle-alert icon and "Failed", in the error emphasis
    /// colour.
    Error,
}

impl From<StepState> for StepListState {
    fn from(state: StepState) -> Self {
        match state {
            StepState::Running => Self::Running,
            StepState::Done => Self::Done,
            StepState::Error => Self::Error,
        }
    }
}

/// A step's state, said in the list's word for it or in the step's own
/// words. A [`StepListState`] converts into one; [`StepListState::in_words`]
/// gives the step its own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepListStatus<'w> {
    state: StepListState,
    words: Option<&'w str>,
}

impl StepListState {
    /// This state said in the step's own `words`, such as "Waiting for
    /// attention", in place of the list's word for it. The state still sets
    /// the icon, the emphasis, the colour, the current step and the polite
    /// status; only the words change.
    pub const fn in_words(self, words: &str) -> StepListStatus<'_> {
        StepListStatus {
            state: self,
            words: Some(words),
        }
    }
}

impl From<StepListState> for StepListStatus<'_> {
    fn from(state: StepListState) -> Self {
        Self { state, words: None }
    }
}

impl From<StepListState> for Option<StepListStatus<'_>> {
    fn from(state: StepListState) -> Self {
        Some(state.into())
    }
}

/// The words of each step state. [`StepListWords::ENGLISH`] is the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepListWords<'a> {
    /// Not started. Default "Not started".
    pub waiting: &'a str,
    /// The step the reader is on. Default "Current".
    pub current: &'a str,
    /// Under way. Default "Running".
    pub running: &'a str,
    /// Finished. Default "Done".
    pub done: &'a str,
    /// Failed. Default "Failed".
    pub failed: &'a str,
}

impl StepListWords<'static> {
    /// Armature's default words, in English.
    pub const ENGLISH: Self = Self {
        waiting: "Not started",
        current: "Current",
        running: "Running",
        done: "Done",
        failed: "Failed",
    };
}

impl Default for StepListWords<'static> {
    fn default() -> Self {
        Self::ENGLISH
    }
}

impl<'a> StepListWords<'a> {
    /// The words of `state`.
    pub(crate) const fn of(&self, state: StepListState) -> &'a str {
        match state {
            StepListState::Waiting => self.waiting,
            StepListState::Current => self.current,
            StepListState::Running => self.running,
            StepListState::Done => self.done,
            StepListState::Error => self.failed,
        }
    }
}

/// The stages of a piece of work, or of a flow a person moves through:
/// Armature's `step_list` molecule.
///
/// An ordered list named by its label, with no surface of its own. Each
/// step is a row at least one target tall: its number when
/// [`StepList::numbered`], its title, then its state at the inline end, an
/// icon and words, with an optional detail below, indented to the title.
/// The steps stay in the order [`StepListSteps::step`] and
/// [`StepListSteps::step_with_detail`] add them. The step whose state is
/// [`StepListState::Current`], or else the first running step, is marked as
/// the current step. A running step's words are a polite status, so a step
/// that starts is announced; nothing else is a live region. A step list is
/// not interactive and has no keys.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::{StepList, StepListState};
///
/// StepList::new("launch", "Launch stages").numbered(true).show(ui, |steps| {
///     steps.step("Copy the system", StepListState::Done);
///     steps.step_with_detail("Start the agent", StepListState::Running, |ui| {
///         ui.label("Waiting for its first report.");
///     });
///     steps.step("Open to visitors", StepListState::Waiting);
/// });
/// # });
/// ```
#[must_use = "show the step list with `StepList::show`"]
pub struct StepList<'a> {
    id_salt: IdSalt,
    label: &'a str,
    numbered: bool,
    words: StepListWords<'a>,
}

impl<'a> StepList<'a> {
    /// A step list named `label`. `id_salt` tells step lists apart.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            numbered: false,
            words: StepListWords::ENGLISH,
        }
    }

    /// Show each step's number, counting from 1 in order. Default off.
    pub const fn numbered(mut self, numbered: bool) -> Self {
        self.numbered = numbered;
        self
    }

    /// The state words to show in place of the English defaults.
    pub const fn words(mut self, words: StepListWords<'a>) -> Self {
        self.words = words;
        self
    }

    /// Draw the list with the steps `add` adds. Returns the list's
    /// response.
    pub fn show(self, ui: &mut Ui, add: impl FnOnce(&mut StepListSteps<'_, '_>)) -> Response {
        let id = ui.make_persistent_id(self.id_salt);
        let list = UiBuilder::new()
            .scope_id(id)
            .layout(egui::Layout::top_down(egui::Align::Min))
            .accessibility_role(Role::List);
        let shown = ui.scope_with_bounds(list, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_width(ui.available_width());
            let mut steps = StepListSteps {
                ui,
                id,
                numbered: self.numbered,
                words: self.words,
                drawn: Vec::new(),
            };
            add(&mut steps);
            steps.drawn
        });
        let drawn = shown.inner;
        // The current step is known only once every step is drawn.
        let current = drawn
            .iter()
            .find(|(_, state)| *state == Some(StepListState::Current))
            .or_else(|| drawn.iter().find(|(_, state)| *state == Some(StepListState::Running)));
        if let Some((item, _)) = current {
            ui.ctx().accesskit_node_builder(*item, |node| {
                node.set_aria_current(accesskit::AriaCurrent::Step);
            });
        }
        let response = shown.response;
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_label(self.label));
        response
    }
}

/// The steps of a [`StepList`], added in order.
pub struct StepListSteps<'u, 'a> {
    ui: &'u mut Ui,
    id: Id,
    numbered: bool,
    words: StepListWords<'a>,
    /// Each step's list item and state, in order.
    drawn: Vec<(Id, Option<StepListState>)>,
}

impl StepListSteps<'_, '_> {
    /// A step with its `title` and `state`: a [`StepListState`], a state in
    /// the step's own words ([`StepListState::in_words`]), or `None` for an
    /// ordered stage with no state, which shows no state words or icon,
    /// keeps no space for them, and is never the current step.
    pub fn step<'w>(&mut self, title: &str, state: impl Into<Option<StepListStatus<'w>>>) {
        self.add(title, state.into(), None::<fn(&mut Ui)>);
    }

    /// A step with its `title`, `state`, as [`StepListSteps::step`] takes
    /// it, and a detail below it that `detail` draws, such as what it waits
    /// for or why it failed. Words in it are small and muted unless the
    /// closure says otherwise.
    pub fn step_with_detail<'w>(
        &mut self,
        title: &str,
        state: impl Into<Option<StepListStatus<'w>>>,
        detail: impl FnOnce(&mut Ui),
    ) {
        self.add(title, state.into(), Some(detail));
    }

    fn add(
        &mut self,
        title: &str,
        status: Option<StepListStatus<'_>>,
        detail: Option<impl FnOnce(&mut Ui)>,
    ) {
        let state = status.map(|status| status.state);
        let at = self.drawn.len();
        let id = self.id.with(("step", at));
        let number = self.numbered.then_some(at + 1);
        let words = self.words;
        let item = UiBuilder::new()
            .scope_id(id)
            .layout(egui::Layout::top_down(egui::Align::Min))
            .accessibility_role(Role::ListItem);
        let shown = self.ui.scope_with_bounds(item, |ui| {
            let p = foundations::palette(ui);
            let said = status.map(|status| {
                let said = status.words.unwrap_or_else(|| words.of(status.state));
                (status.state, said)
            });
            let row = StepRow {
                id,
                number,
                state: said,
            };
            let current = state == Some(StepListState::Current);
            draw_row(ui, &row, |ui| plain_title(ui, title, current, 0.0, p));
            if let Some(detail) = detail {
                let indent = if number.is_some() {
                    foundations::TEXT_LARGE + foundations::SPACE_2
                } else {
                    0.0
                };
                let margin = egui::Margin {
                    left: foundations::margin(indent),
                    ..egui::Margin::ZERO
                };
                egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let small = FontId::proportional(foundations::TEXT_SMALL);
                    ui.style_mut().override_font_id = Some(small);
                    ui.visuals_mut().override_text_color = Some(p.muted);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                    // Lines as tall as their words, not as a control.
                    ui.spacing_mut().interact_size.y = 0.0;
                    detail(ui);
                });
            }
        });
        self.drawn.push((shown.response.id, state));
    }
}

/// What a step row shows besides its title.
pub(crate) struct StepRow<'w> {
    /// The step's id, from which the row's own ids are made.
    pub(crate) id: Id,
    /// The step's number, if numbered.
    pub(crate) number: Option<usize>,
    /// The step's state and the words that say it, or `None` for a step
    /// with no state.
    pub(crate) state: Option<(StepListState, &'w str)>,
}

/// Draw one step's row: the number, the title `title` draws in the width
/// left for it, then the state at the inline end, all centred on a row at
/// least one target tall. A step with no state gives its title the room.
pub(crate) fn draw_row(ui: &mut Ui, row: &StepRow<'_>, title: impl FnOnce(&mut Ui)) {
    let p = foundations::palette(ui);
    let glyph = foundations::TEXT_LARGE;
    let said = row.state.map(|(state, words)| {
        let colour = match state {
            StepListState::Error => p.error_emphasis,
            StepListState::Current => p.ink,
            _ => p.muted,
        };
        let small = FontId::proportional(foundations::TEXT_SMALL);
        let galley = ui.painter().layout_no_wrap(words.to_owned(), small, colour);
        (state, words, colour, galley)
    });
    let state_width = said.as_ref().map_or(0.0, |(_, _, _, galley)| {
        glyph + foundations::SPACE_CONTROL + galley.size().x + foundations::SPACE_2
    });
    let width = ui.available_width();
    let top = ui.cursor().min;
    let number_width = if row.number.is_some() {
        foundations::TEXT_LARGE + foundations::SPACE_2
    } else {
        0.0
    };
    let title_left = top.x + number_width;
    let title_width = (width - number_width - state_width).max(0.0);
    let title_rect =
        Rect::from_min_size(egui::pos2(title_left, top.y), egui::vec2(title_width, 0.0));
    if let Some(number) = row.number {
        // The number reads first, so its node is made before the title's.
        let number_rect = Rect::from_min_size(top, egui::vec2(foundations::TEXT_LARGE, 0.0));
        let said = ui.interact(number_rect, row.id.with("number"), Sense::hover());
        let words = number.to_string();
        said.widget_info(|| egui::WidgetInfo::labeled(Role::Label, true, &words));
    }
    let mut title_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(title_rect.with_max_y(f32::INFINITY))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    title(&mut title_ui);
    let height = title_ui.min_rect().height().max(foundations::target_size(ui));
    let full = Rect::from_min_size(top, egui::vec2(width, height));
    let painter = ui.painter();
    if let Some(number) = row.number {
        let font = foundations::tabular(ui, FontId::proportional(foundations::TEXT_CONTROL));
        let digits = painter.layout_no_wrap(number.to_string(), font, p.muted);
        let at = egui::pos2(
            top.x + foundations::TEXT_LARGE - digits.size().x,
            full.center().y - digits.size().y / 2.0,
        );
        let rect = Rect::from_min_size(at, digits.size());
        painter.galley(at, digits, p.muted);
        let id = row.id.with("number");
        ui.ctx()
            .accesskit_node_builder(id, |node| node.set_bounds(crate::a11y::bounds(rect)));
    }
    if let Some((state, words, colour, galley)) = said {
        let state_width = state_width - foundations::SPACE_2;
        let state_rect = Rect::from_min_size(
            egui::pos2(full.right() - state_width, full.center().y - glyph / 2.0),
            egui::vec2(state_width, glyph),
        );
        draw_state(ui, row.id, state_rect, state, words, colour, galley);
    }
    ui.allocate_rect(full, Sense::hover());
}

/// Draw a step's state in `state_rect`: its icon, or the icon's space, then
/// its `words` in `colour`, laid out as `galley`.
fn draw_state(
    ui: &Ui,
    id: Id,
    state_rect: Rect,
    state: StepListState,
    words: &str,
    colour: egui::Color32,
    galley: std::sync::Arc<egui::Galley>,
) {
    let glyph = foundations::TEXT_LARGE;
    let painter = ui.painter();
    let mark = Rect::from_min_size(state_rect.min, egui::Vec2::splat(glyph));
    match state {
        StepListState::Running => atoms::paint_ring(ui, painter, mark.center(), glyph, colour),
        StepListState::Done => icons::paint(painter, mark, Icon::Check, colour),
        StepListState::Error => icons::paint(painter, mark, Icon::CircleAlert, colour),
        // A waiting or current step keeps the icon's space, so the words
        // line up.
        StepListState::Waiting | StepListState::Current => {}
    }
    let at = egui::pos2(
        mark.right() + foundations::SPACE_CONTROL,
        state_rect.center().y - galley.size().y / 2.0,
    );
    painter.galley(at, galley, colour);
    let said = ui.interact(state_rect, id.with("state"), Sense::hover());
    let running = state == StepListState::Running;
    let role = if running { Role::Status } else { Role::Label };
    said.widget_info(|| egui::WidgetInfo::labeled(role, true, words));
    if running {
        ui.ctx().accesskit_node_builder(said.id, |node| {
            node.set_live(accesskit::Live::Polite);
        });
    }
}

/// A step's title as words: control-size ink, emphasised while current,
/// `indent` from the start of the title's space, wrapping where it must.
pub(crate) fn plain_title(ui: &mut Ui, title: &str, current: bool, indent: f32, p: Palette) {
    let font = if current {
        foundations::emphasis(ui, foundations::TEXT_CONTROL)
    } else {
        FontId::proportional(foundations::TEXT_CONTROL)
    };
    let foundations::TextBlock {
        galley,
        height: lines,
    } = foundations::text_block(ui, title, font, p.ink, (ui.available_width() - indent).max(0.0));
    let height = lines.max(foundations::target_size(ui));
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(Role::Label, true, title));
    let at = egui::pos2(rect.left() + indent, rect.center().y - lines / 2.0);
    ui.painter().galley(at, galley, p.ink);
}
