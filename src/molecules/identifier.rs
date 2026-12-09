//! Armature's identifier: a technical value shown exactly, with an optional
//! copy button.

use crate::a11y;
use crate::foundations;
use crate::icons::Icon;
use crate::molecules::{IconButton, announce};
use egui::text::{LayoutJob, TextFormat};
use egui::{FontFamily, FontId, Rect, Response, Role, Sense, Ui, UiBuilder};
use std::time::Duration;

/// The words of an [`Identifier`]'s copy button and its outcome.
/// [`IdentifierWords::ENGLISH`] is the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdentifierWords<'a> {
    /// The copy button's name, with `{label}` where what it copies goes.
    /// Default "Copy {label}".
    pub copy: &'a str,
    /// After a copy. Default "Copied".
    pub copied: &'a str,
    /// After a copy the clipboard refused. Default "Could not copy. Select
    /// the text to copy it."
    pub failed: &'a str,
}

impl IdentifierWords<'static> {
    /// Armature's default words, in English.
    pub const ENGLISH: Self = Self {
        copy: "Copy {label}",
        copied: "Copied",
        failed: "Could not copy. Select the text to copy it.",
    };
}

impl Default for IdentifierWords<'static> {
    fn default() -> Self {
        Self::ENGLISH
    }
}

/// A technical value shown exactly, such as a record ID, a commit SHA, a
/// digest or an address: Armature's `identifier` molecule.
///
/// The value is code, in the monospace face at the size and colour of the
/// words around it (egui's body size and text colour). It wraps anywhere,
/// so it never makes its container wider, and a person can select its
/// text. Without copy it takes no focus and has no keys.
///
/// [`Identifier::copy`] adds a copy button after it, the icon button with
/// the copy icon, named "Copy" and what it copies, such as "Copy commit
/// SHA". Enter, Space or a click write the value to the clipboard, and the
/// focus stays on the button. "Copied" then shows after the button in a
/// polite status, and clears 4 seconds later, by egui's input time, or when
/// the next copy replaces it. egui's clipboard reports no outcome, so a
/// copy through [`egui::Context::copy_text`] always says "Copied"; an
/// application with a clipboard that can refuse writes through
/// [`Identifier::show_with_clipboard`], and a refusal says the failure
/// words in the error emphasis colour.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::molecules::Identifier;
///
/// ui.add(Identifier::new("R-2026-00412"));
/// ui.add(Identifier::new("4864f0e3b1c2a9d7").copy("commit SHA"));
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the identifier with `ui.add(identifier)`"]
pub struct Identifier<'a> {
    value: &'a str,
    copy: Option<&'a str>,
    words: IdentifierWords<'a>,
}

/// What became of the last copy, and when, in egui's input time.
#[derive(Clone, Copy, Debug)]
struct Outcome {
    copied: bool,
    at: f64,
}

/// Seconds the outcome words show.
const CLEAR_AFTER: f64 = 4.0;

impl<'a> Identifier<'a> {
    /// The identifier `value`, without copy.
    pub const fn new(value: &'a str) -> Self {
        Self {
            value,
            copy: None,
            words: IdentifierWords::ENGLISH,
        }
    }

    /// Add a copy button, named with `label`, what the identifier is, such
    /// as "commit SHA".
    pub const fn copy(mut self, label: &'a str) -> Self {
        self.copy = Some(label);
        self
    }

    /// The words to show in place of the English defaults.
    pub const fn words(mut self, words: IdentifierWords<'a>) -> Self {
        self.words = words;
        self
    }

    /// Draw the identifier; its copy button, if any, writes through
    /// `write`, which returns whether the clipboard took the text.
    pub fn show_with_clipboard(self, ui: &mut Ui, write: impl FnOnce(&str) -> bool) -> Response {
        let Some(label) = self.copy else {
            return code(ui, self.value);
        };
        let id = ui.next_auto_id().with("armature identifier");
        let name = self.words.copy.replace("{label}", label);
        let button = IconButton::new(&name, Icon::Copy);
        let button_size = button.size(ui);
        let now = ui.input(|input| input.time);
        let outcome = ui
            .data(|data| data.get_temp::<Outcome>(id))
            .filter(|outcome| now - outcome.at < CLEAR_AFTER);
        let said = outcome.map_or("", |outcome| {
            if outcome.copied {
                self.words.copied
            } else {
                self.words.failed
            }
        });
        let p = foundations::palette(ui);
        let small = FontId::proportional(foundations::TEXT_SMALL);
        let colour = match outcome {
            Some(Outcome { copied: false, .. }) => p.error_emphasis,
            _ => p.muted,
        };
        let width = ui.available_width();
        let gap = foundations::SPACE_1;
        let status = (!said.is_empty()).then(|| {
            let wrap = (width / 2.0).max(0.0);
            foundations::text_block(ui, said, small, colour, wrap)
        });
        let status_width = status.as_ref().map_or(0.0, |block| block.galley.size().x + gap);
        let code_width = (width - gap - button_size.x - status_width).max(0.0);
        // The value, the button and the words are centred on one another
        // in a row as tall as the tallest, as an inline flex row is.
        let mut job = code_job(ui, self.value);
        job.wrap.max_width = code_width;
        let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
        let code_size = galley.size();
        let status_height = status.as_ref().map_or(0.0, |block| block.height);
        let height = code_size.y.max(button_size.y).max(status_height);
        let top = ui.cursor().min;
        let centred = |left: f32, size: egui::Vec2| {
            Rect::from_min_size(egui::pos2(left, top.y + (height - size.y) / 2.0), size)
        };
        let code_rect = centred(top.x, egui::vec2(code_width, code_size.y));
        let placed = UiBuilder::new()
            .max_rect(code_rect)
            .layout(egui::Layout::top_down(egui::Align::Min));
        let shown = ui.scope_builder(placed, |ui| code(ui, self.value)).inner;
        let button_rect = centred(top.x + code_size.x + gap, button_size);
        let pressed = ui.put(button_rect, button);
        if pressed.clicked() {
            let copied = write(self.value);
            let outcome = Outcome { copied, at: now };
            ui.data_mut(|data| data.insert_temp(id, outcome));
            ui.ctx().request_repaint();
        }
        let after = button_rect.right() + gap;
        let area = if let Some(block) = status {
            let rect = centred(after, egui::vec2(block.galley.size().x, block.height));
            ui.painter().galley(rect.min, block.galley, colour);
            rect
        } else {
            // The empty status takes no room, but keeps a place, so the
            // live region is there before the first copy.
            centred(button_rect.right(), egui::vec2(1.0, button_size.y))
        };
        let said_here = ui.interact(area, id.with("status"), Sense::hover());
        ui.ctx().accesskit_node_builder(said_here.id, |node| {
            announce(node, said);
            node.set_bounds(a11y::bounds(area));
        });
        let taken = code_rect.union(button_rect).union(area);
        ui.advance_cursor_after_rect(taken);
        let response = shown.union(pressed);
        if let Some(outcome) = outcome {
            let left = CLEAR_AFTER - (now - outcome.at);
            ui.ctx().request_repaint_after(Duration::from_secs_f64(left.max(0.0)));
        }
        response
    }
}

impl egui::Widget for Identifier<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let ctx = ui.ctx().clone();
        self.show_with_clipboard(ui, |text| {
            ctx.copy_text(text.to_owned());
            true
        })
    }
}

/// `value` as code in the monospace face, at the size and colour around
/// it, wrapping anywhere as words in `ui`'s layout.
fn code(ui: &mut Ui, value: &str) -> Response {
    let label = egui::Label::new(code_job(ui, value))
        .selectable(true)
        .wrap_mode(egui::TextWrapMode::Wrap);
    let response = ui.add(label);
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::Code);
        node.set_label(value);
    });
    response
}

/// The words of `value` in the monospace face at the size and colour
/// around them, breaking anywhere.
fn code_job(ui: &Ui, value: &str) -> LayoutJob {
    let size = ui
        .style()
        .override_font_id
        .as_ref()
        .map_or_else(|| egui::TextStyle::Body.resolve(ui.style()).size, |font| font.size);
    let mut job = LayoutJob::single_section(
        value.to_owned(),
        TextFormat {
            font_id: FontId::new(size, FontFamily::Monospace),
            line_height: Some(size * foundations::LINE_HEIGHT),
            color: ui.visuals().text_color(),
            ..Default::default()
        },
    );
    job.wrap.break_anywhere = true;
    job
}
