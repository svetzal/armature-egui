//! Armature's trace: the steps behind a reply, as a disclosure over an
//! ordered list of steps that can each show their details.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use egui::{AsIdSalt, FontId, Id, IdSalt, Rect, Response, Role, Sense, Ui, UiBuilder, accesskit};

/// Where a step of a [`Trace`] is. The words say it, never the icon,
/// colour or motion alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    /// The step is under way: a turning ring and "Running", a polite status.
    Running,
    /// The step finished: the check icon and "Done".
    Done,
    /// The step failed: the circle-alert icon and "Failed", in the error
    /// emphasis colour.
    Error,
}

/// The steps behind a reply, such as the tools an agent called and its
/// reasoning: Armature's `trace` molecule, the APG Disclosure over an
/// ordered list of steps.
///
/// The trace's button is the collapsible's, named by the trace's words,
/// which can say how far it has got, such as "Worked through 3 steps". The
/// application owns whether it is open; it is collapsed until the person
/// opens it. While it is open, the steps follow, in the order
/// [`TraceSteps::step`] and [`TraceSteps::step_with_details`] add them,
/// indented to the button's words. Each step reads its title, then its
/// state at the inline end: a turning ring and "Running", which is a polite
/// status so a step that starts is announced, the check and "Done", or the
/// circle-alert and "Failed". A step with details is a disclosure of its
/// own at the normal weight, also owned by the application; a step without
/// is plain words, lined up with the titles of the others.
///
/// It is a stack of disclosures: Tab moves through the buttons and into
/// open details, and Enter or Space shows or hides; there are no arrow
/// keys between steps.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::{StepState, Trace};
///
/// let mut open = true;
/// let mut details = false;
/// Trace::new("reply", "Worked through 2 steps").show(ui, &mut open, |steps| {
///     steps.step("Read the request", StepState::Done);
///     let why = "The bank feed did not answer within 30 seconds.";
///     steps.step_with_details("Checked the bank feed", StepState::Error, &mut details, why);
/// });
/// # });
/// ```
#[must_use = "show the trace with `Trace::show`"]
pub struct Trace<'a> {
    id_salt: IdSalt,
    label: &'a str,
    words: StateWords<'a>,
}

/// The words of each step state.
#[derive(Clone, Copy, Debug)]
struct StateWords<'a> {
    running: &'a str,
    done: &'a str,
    failed: &'a str,
}

impl<'a> Trace<'a> {
    /// A trace whose button says `label`. `id_salt` tells traces apart.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            words: StateWords {
                running: "Running",
                done: "Done",
                failed: "Failed",
            },
        }
    }

    /// The words of a running step. Default "Running".
    pub const fn running_label(mut self, words: &'a str) -> Self {
        self.words.running = words;
        self
    }

    /// The words of a finished step. Default "Done".
    pub const fn done_label(mut self, words: &'a str) -> Self {
        self.words.done = words;
        self
    }

    /// The words of a failed step. Default "Failed".
    pub const fn failed_label(mut self, words: &'a str) -> Self {
        self.words.failed = words;
        self
    }

    /// Draw the trace's button and, while `open`, the steps `add` adds.
    /// Activating the button shows or hides them. Returns the button's
    /// response.
    pub fn show(
        self,
        ui: &mut Ui,
        open: &mut bool,
        add: impl FnOnce(&mut TraceSteps<'_, '_>),
    ) -> Response {
        let id = ui.make_persistent_id(self.id_salt);
        let list = id.with("steps");
        let flush = UiBuilder::new().layout(egui::Layout::top_down(egui::Align::Min));
        ui.scope_with_bounds(flush, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let button = atoms::disclosure(ui, self.label, *open, list);
            if button.clicked() {
                *open = !*open;
            }
            if *open {
                let indent = egui::Margin {
                    left: foundations::margin(atoms::DISCLOSURE_INDENT),
                    ..egui::Margin::ZERO
                };
                egui::Frame::new().inner_margin(indent).show(ui, |ui| {
                    let steps = UiBuilder::new()
                        .scope_id(list)
                        .layout(egui::Layout::top_down(egui::Align::Min))
                        .accessibility_role(Role::List);
                    ui.scope_with_bounds(steps, |ui| {
                        ui.set_width(ui.available_width());
                        let mut steps = TraceSteps {
                            ui,
                            id,
                            words: self.words,
                            at: 0,
                        };
                        add(&mut steps);
                    });
                });
            }
            button
        })
        .inner
    }
}

/// The steps of an open [`Trace`], added oldest first.
pub struct TraceSteps<'u, 'a> {
    ui: &'u mut Ui,
    id: Id,
    words: StateWords<'a>,
    at: usize,
}

impl TraceSteps<'_, '_> {
    /// A step without details: its `title` in plain words, and its `state`.
    pub fn step(&mut self, title: &str, state: StepState) {
        self.add(title, state, None);
    }

    /// A step with details: its `title` is a disclosure that shows the
    /// `details` words while `open`.
    pub fn step_with_details(
        &mut self,
        title: &str,
        state: StepState,
        open: &mut bool,
        details: &str,
    ) {
        self.add(title, state, Some((open, details)));
    }

    /// The step `title` in `state`, with its details, if any.
    fn add(&mut self, title: &str, state: StepState, details: Option<(&mut bool, &str)>) {
        let id = self.id.with(("step", self.at));
        self.at += 1;
        let words = self.words;
        let (open, draw) = details.map_or((None, None), |(open, words)| (Some(open), Some(words)));
        let item = UiBuilder::new()
            .layout(egui::Layout::top_down(egui::Align::Min))
            .accessibility_role(Role::ListItem);
        self.ui.scope_with_bounds(item, |ui| {
            let p = foundations::palette(ui);
            let content = id.with("details");
            let state_words = match state {
                StepState::Running => words.running,
                StepState::Done => words.done,
                StepState::Error => words.failed,
            };
            let colour = match state {
                StepState::Error => p.error_emphasis,
                _ => p.muted,
            };
            let small = FontId::proportional(foundations::TEXT_SMALL);
            let galley = ui.painter().layout_no_wrap(state_words.to_owned(), small, colour);
            let glyph = foundations::TEXT_LARGE;
            let state_width = glyph + foundations::SPACE_CONTROL + galley.size().x;
            let width = ui.available_width();
            let title_width = (width - state_width - foundations::SPACE_2).max(0.0);
            let top = ui.cursor().min;
            let title_rect = Rect::from_min_size(top, egui::vec2(title_width, 0.0));
            let mut title_ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(title_rect.with_max_y(f32::INFINITY))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let opened = if let Some(open) = open {
                let font = FontId::proportional(foundations::TEXT_CONTROL);
                let button = atoms::disclosure_in(&mut title_ui, title, *open, content, font);
                if button.clicked() {
                    *open = !*open;
                }
                *open
            } else {
                plain_title(&mut title_ui, title, p);
                false
            };
            let height = title_ui.min_rect().height().max(foundations::target_size(ui));
            let row = Rect::from_min_size(top, egui::vec2(width, height));
            let state_rect = Rect::from_min_size(
                egui::pos2(row.right() - state_width, row.center().y - glyph / 2.0),
                egui::vec2(state_width, glyph),
            );
            let painter = ui.painter();
            let mark = Rect::from_min_size(state_rect.min, egui::Vec2::splat(glyph));
            match state {
                StepState::Running => atoms::paint_ring(ui, painter, mark.center(), glyph, colour),
                StepState::Done => icons::paint(painter, mark, Icon::Check, colour),
                StepState::Error => icons::paint(painter, mark, Icon::CircleAlert, colour),
            }
            let at = egui::pos2(
                mark.right() + foundations::SPACE_CONTROL,
                row.center().y - galley.size().y / 2.0,
            );
            painter.galley(at, galley, colour);
            let said = ui.interact(state_rect, id.with("state"), Sense::hover());
            let role = if state == StepState::Running {
                Role::Status
            } else {
                Role::Label
            };
            said.widget_info(|| egui::WidgetInfo::labeled(role, true, state_words));
            ui.ctx().accesskit_node_builder(said.id, |node| {
                if state == StepState::Running {
                    node.set_live(accesskit::Live::Polite);
                }
            });
            ui.allocate_rect(row, Sense::hover());
            if let (true, Some(draw)) = (opened, draw) {
                show_details(ui, content, p, draw);
            }
        });
    }
}

/// A step's `details` below its row in the region `content`, indented to
/// its words: small ink words that wrap anywhere.
fn show_details(ui: &mut Ui, content: Id, p: Palette, details: &str) {
    let margin = egui::Margin {
        left: foundations::margin(atoms::DISCLOSURE_INDENT),
        bottom: foundations::margin(foundations::SPACE_2),
        ..egui::Margin::ZERO
    };
    egui::Frame::new().inner_margin(margin).show(ui, |ui| {
        let region = UiBuilder::new()
            .scope_id(content)
            .layout(egui::Layout::top_down(egui::Align::Min));
        ui.scope_with_bounds(region, |ui| {
            ui.set_width(ui.available_width());
            let line = foundations::TEXT_SMALL * foundations::LINE_HEIGHT;
            let words = egui::RichText::new(details)
                .font(FontId::proportional(foundations::TEXT_SMALL))
                .line_height(Some(line))
                .color(p.ink);
            ui.add(egui::Label::new(words).wrap_mode(egui::TextWrapMode::Wrap));
        });
    });
}

/// A step's title without details: control-size words at the normal
/// weight, lined up with the words of a step's button.
fn plain_title(ui: &mut Ui, title: &str, p: Palette) {
    let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
    let format = egui::TextFormat {
        font_id: FontId::proportional(foundations::TEXT_CONTROL),
        color: p.ink,
        line_height: Some(line),
        ..Default::default()
    };
    let mut job = egui::text::LayoutJob::single_section(title.to_owned(), format);
    job.wrap.max_width = (ui.available_width() - atoms::DISCLOSURE_INDENT).max(0.0);
    let galley = ui.painter().layout_job(job);
    // A row count is small, so it is exact as a float.
    #[allow(clippy::cast_precision_loss)]
    let lines = galley.rows.len() as f32 * line;
    let height = lines.max(foundations::target_size(ui));
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(Role::Label, true, title));
    let at = egui::pos2(rect.left() + atoms::DISCLOSURE_INDENT, rect.center().y - lines / 2.0);
    ui.painter().galley(at, galley, p.ink);
}
