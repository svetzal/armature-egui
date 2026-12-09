//! Armature's message: one turn in a conversation, or a marker between
//! turns.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::layouts;
use egui::{Align, Color32, FontId, Layout, Response, RichText, Role, Stroke, Ui, UiBuilder};

/// Whose a [`Message`] is, which sets its side and surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// Someone other than the reader: paper, at the inline start.
    Start,
    /// The reader: recessed, at the inline end.
    End,
}

/// One turn in a conversation: Armature's `message` with the side `start`
/// or `end`.
///
/// A message is a surface with a line border, panel corners and `space-3`
/// padding, at most 85% of the width it is drawn in and no wider than its
/// words. [`Message::start`] is a message from someone other than the
/// reader, on paper at the inline start; [`Message::end`] is the reader's,
/// recessed at the inline end. It reads in this order: the speaker, the
/// time, the words, the status and the note. The speaker is always given,
/// because the side never says who spoke on its own. The words keep their
/// own line breaks, and a word too long for the line wraps anywhere. An
/// error status is in the error emphasis colour; its words say what went
/// wrong, so colour is never the only cue.
///
/// A message is an article and is not interactive. A control in its note,
/// such as "Retry", is an ordinary button or link: draw it with
/// [`Message::show_with_note`]. A message is never a live region of its
/// own; the log of a [`crate::organisms::Conversation`] announces it. For a
/// quiet line between turns, such as a day, use [`message_marker`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::Message;
///
/// ui.add(Message::start("Ada Lovelace", "Is the March invoice ready?").time("9:41 AM"));
/// ui.add(
///     Message::end("You", "Sending it now.")
///         .time("9:42 AM")
///         .error_status("Not sent. Check your connection."),
/// );
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the message with `ui.add(message)`"]
pub struct Message<'a> {
    side: Side,
    speaker: &'a str,
    words: &'a str,
    time: Option<&'a str>,
    status: Option<(&'a str, bool)>,
    note: Option<&'a str>,
}

impl<'a> Message<'a> {
    const fn new(side: Side, speaker: &'a str, words: &'a str) -> Self {
        Self {
            side,
            speaker,
            words,
            time: None,
            status: None,
            note: None,
        }
    }

    /// A message from `speaker`, someone other than the reader, saying
    /// `words`.
    pub const fn start(speaker: &'a str, words: &'a str) -> Self {
        Self::new(Side::Start, speaker, words)
    }

    /// A message from the reader, named `speaker` (such as "You"), saying
    /// `words`.
    pub const fn end(speaker: &'a str, words: &'a str) -> Self {
        Self::new(Side::End, speaker, words)
    }

    /// When it was said, in the application's words, after the speaker:
    /// a timestamp ([`crate::atoms::Timestamp`]) with its own words, in
    /// tabular figures.
    pub const fn time(mut self, words: &'a str) -> Self {
        self.time = Some(words);
        self
    }

    /// What became of it, such as "Read", below the words.
    pub const fn status(mut self, words: &'a str) -> Self {
        self.status = Some((words, false));
        self
    }

    /// What went wrong with it, such as "Not sent. Check your
    /// connection.", below the words in the error emphasis colour.
    pub const fn error_status(mut self, words: &'a str) -> Self {
        self.status = Some((words, true));
        self
    }

    /// A last line in small muted words, such as "Edited".
    pub const fn note(mut self, words: &'a str) -> Self {
        self.note = Some(words);
        self
    }

    /// Draw the message, with `add` drawing controls at the end of its
    /// note, such as a "Retry" button.
    pub fn show_with_note(self, ui: &mut Ui, add: impl FnOnce(&mut Ui)) -> Response {
        self.draw(ui, Some(add))
    }

    /// Draw the message, with `add`, if any, drawing controls in its note.
    fn draw(self, ui: &mut Ui, add: Option<impl FnOnce(&mut Ui)>) -> Response {
        let p = foundations::palette(ui);
        let width = ui.available_width() * MAX_SHARE;
        let align = match self.side {
            Side::Start => Align::Min,
            Side::End => Align::Max,
        };
        let fill = match self.side {
            Side::Start => p.paper,
            Side::End => p.recessed,
        };
        let frame = egui::Frame::new()
            .fill(fill)
            .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
            .corner_radius(foundations::RADIUS_PANEL)
            .inner_margin(foundations::margin(foundations::SPACE_3));
        let inside = width - 2.0 * (foundations::SPACE_3 + foundations::BORDER_WIDTH);
        // An end message's surface is as wide as its contents and ends at
        // the inline end. egui places a surface from its start, so it is
        // placed by the width it took the pass before, and a change of
        // width draws the pass again.
        let fitted = ui.next_auto_id().with("message width");
        let surface = match self.side {
            Side::Start => width,
            Side::End => ui.data(|data| data.get_temp(fitted)).unwrap_or(width),
        };
        let side = self.side;
        ui.with_layout(Layout::top_down(align), |ui| {
            let placed = Layout::top_down(Align::Min);
            ui.allocate_ui_with_layout(egui::vec2(surface, 0.0), placed, |ui| {
                let article = UiBuilder::new().accessibility_role(Role::Article);
                let response = ui
                    .scope_with_bounds(article, |ui| {
                        frame.show(ui, |ui| {
                            ui.set_max_width(inside);
                            // As in a browser, a surface whose contents
                            // wrap is as wide as it may be.
                            let natural = self.natural_width(ui);
                            if natural > inside {
                                ui.set_min_width(inside);
                            }
                            // Rows as tall as their words, not as a control.
                            ui.spacing_mut().interact_size.y = 0.0;
                            ui.spacing_mut().item_spacing = egui::vec2(foundations::SPACE_2, 0.0);
                            self.contents(ui, p, natural.min(inside), add);
                        });
                    })
                    .response;
                let took = response.rect.width();
                if side == Side::End && (took - surface).abs() > 0.5 {
                    ui.data_mut(|data| data.insert_temp(fitted, took));
                    ui.ctx().request_discard("an end message's width changed");
                }
                response
            })
            .inner
        })
        .inner
    }

    /// The width of the byline, the words and the status, each unwrapped.
    fn natural_width(&self, ui: &Ui) -> f32 {
        let small = FontId::proportional(foundations::TEXT_SMALL);
        let width = |text: &str, font: FontId| {
            ui.ctx().fonts_mut(|fonts| {
                fonts.layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER).size().x
            })
        };
        let mut byline = width(self.speaker, foundations::emphasis(ui, foundations::TEXT_SMALL));
        if let Some(time) = self.time {
            let figures = foundations::tabular(ui, small.clone());
            byline += foundations::SPACE_2 + width(time, figures);
        }
        let words = width(self.words, FontId::proportional(foundations::TEXT_BASE));
        let status = self.status.map_or(0.0, |(status, _)| width(status, small));
        byline.max(words).max(status)
    }

    /// The speaker and time, the words, the status and the note.
    /// The note's box is at least `wide`, as wide as the rest.
    fn contents(self, ui: &mut Ui, p: Palette, wide: f32, add: Option<impl FnOnce(&mut Ui)>) {
        let small = FontId::proportional(foundations::TEXT_SMALL);
        ui.horizontal_wrapped(|ui| {
            let speaker = foundations::emphasis(ui, foundations::TEXT_SMALL);
            ui.add(words(self.speaker, speaker, p.ink));
            if let Some(time) = self.time {
                // A timestamp in the application's words.
                let parts = [(time, false)];
                atoms::show_words_in(ui, &parts, Role::Time, &small, p.muted, p.muted);
            }
        });
        ui.add_space(foundations::SPACE_1);
        let base = FontId::proportional(foundations::TEXT_BASE);
        ui.add(words(self.words, base, p.ink));
        if let Some((status, error)) = self.status {
            ui.add_space(foundations::SPACE_1);
            let colour = if error { p.error_emphasis } else { p.muted };
            ui.add(words(status, small.clone(), colour));
        }
        if self.note.is_none() && add.is_none() {
            return;
        }
        ui.add_space(foundations::SPACE_1);
        // The surface is as wide as its contents, the note's among them.
        let fits = egui::UiStackInfo::default().with_tag_value(layouts::FITS_CONTENT, wide);
        ui.scope_builder(UiBuilder::new().ui_stack_info(fits), |ui| {
            ui.horizontal_wrapped(|ui| {
                if let Some(note) = self.note {
                    ui.add(words(note, small, p.muted));
                }
                if let Some(add) = add {
                    add(ui);
                }
            });
        });
    }
}

impl egui::Widget for Message<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.draw(ui, None::<fn(&mut Ui)>)
    }
}

/// Give the label `id` the `role`, named by its `words`. A label's words are
/// its value, which assistive technology reads as a name only for a label.
fn named_as(ui: &Ui, id: egui::Id, role: Role, words: &str) {
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_role(role);
        node.set_label(words);
    });
}

/// The most of its conversation's width a message takes.
const MAX_SHARE: f32 = 0.85;

/// `text` in `font` and `colour` at Armature's line height, wrapping
/// anywhere when a word is too long for the line.
fn words(text: &str, font: FontId, colour: Color32) -> egui::Label {
    let line = font.size * foundations::LINE_HEIGHT;
    egui::Label::new(RichText::new(text).font(font).line_height(Some(line)).color(colour))
        .wrap_mode(egui::TextWrapMode::Wrap)
}

/// A quiet line about something that happened between turns, such as a
/// day ("Today") or "3 photos added": Armature's `message` with the side
/// `center`.
///
/// It has no surface and no speaker: centred small muted words. It is a
/// paragraph, not an article, and not interactive.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// armature_egui::molecules::message_marker(ui, "Today");
/// # });
/// ```
pub fn message_marker(ui: &mut Ui, text: &str) -> Response {
    let p = foundations::palette(ui);
    let font = FontId::proportional(foundations::TEXT_SMALL);
    ui.vertical_centered(|ui| {
        let response = ui.add(words(text, font, p.muted));
        named_as(ui, response.id, Role::Paragraph, text);
        response
    })
    .inner
}
