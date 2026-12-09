//! Armature's trace: the steps behind a reply, as a disclosure over an
//! ordered list of steps that can each show their details.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::molecules::step_list::{self, StepListState, StepListWords, StepRow};
use egui::{AsIdSalt, FontId, Id, IdSalt, Response, Role, Ui, UiBuilder};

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
    words: StepListWords<'a>,
}

impl<'a> Trace<'a> {
    /// A trace whose button says `label`. `id_salt` tells traces apart.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            words: StepListWords::ENGLISH,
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
    words: StepListWords<'a>,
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
        let state = StepListState::from(state);
        let words = self.words.of(state);
        let (open, draw) = details.map_or((None, None), |(open, words)| (Some(open), Some(words)));
        let item = UiBuilder::new()
            .layout(egui::Layout::top_down(egui::Align::Min))
            .accessibility_role(Role::ListItem);
        self.ui.scope_with_bounds(item, |ui| {
            let p = foundations::palette(ui);
            let content = id.with("details");
            let mut opened = false;
            let row = StepRow {
                id,
                number: None,
                state,
                words,
            };
            step_list::draw_row(ui, &row, |title_ui| {
                if let Some(open) = open {
                    let font = FontId::proportional(foundations::TEXT_CONTROL);
                    let button = atoms::disclosure_in(title_ui, title, *open, content, font);
                    if button.clicked() {
                        *open = !*open;
                    }
                    opened = *open;
                } else {
                    // A plain title lines up with the words of a step's
                    // button.
                    step_list::plain_title(title_ui, title, state, atoms::DISCLOSURE_INDENT, p);
                }
            });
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
