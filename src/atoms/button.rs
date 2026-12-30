//! Armature's button atom.

use super::paint::{dashed_outline, focus_ring, full_opacity};
use super::spinner::paint_ring;
use super::status::Tone;
use crate::foundations::{self, Palette};
use crate::icons::{self, Glyph};
use egui::{Rect, Response, Role, Sense, Stroke, Ui, WidgetInfo, accesskit};

/// The emphasis of a [`button`], as Armature's `button` atom `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The main action of a region: an accent fill.
    #[default]
    Primary,
    /// A supporting action: a paper surface inside a control boundary.
    Secondary,
}

/// A named action: Armature's `button` atom. Its visible words are its
/// accessible name.
///
/// Add it with [`Ui::add`], or use [`button`] for words and a variant alone.
/// The button is at least one compact control tall and draws Armature's
/// focus ring while it has keyboard focus. Enter and Space activate it, as
/// the WAI-ARIA button pattern defines. Check [`Response::clicked`].
///
/// In a disabled [`Ui`] (see [`Ui::add_enabled_ui`]) it takes Armature's
/// disabled treatment for every variant and tone: the canvas surface, muted
/// words and a dashed boundary. It cannot be focused or clicked.
///
/// Set [`Button::busy`] while the action the button started runs: the button
/// keeps its size, colours and name, shows a spinner over its words and
/// reports no click, and it stays a Tab stop that keeps the focus.
///
/// In a layout that justifies across, such as [`Layout::top_down_justified`],
/// a button with words fills the width, as a vertical toolbar's buttons do.
/// An icon-only button keeps its size.
///
/// [`Layout::top_down_justified`]: egui::Layout::top_down_justified
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{Button, Tone};
/// use armature_egui::icons::Icon;
///
/// let add = ui.add(Button::new("Add example").icon(Icon::Plus));
/// let remove = ui.add(Button::new("Remove").tone(Tone::Error));
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the button with `ui.add(button)`"]
pub struct Button<'a> {
    label: &'a str,
    variant: ButtonVariant,
    tone: Tone,
    icon: Option<Glyph<'a>>,
    trailing_icon: Option<Glyph<'a>>,
    held: bool,
    icon_only: bool,
    pressed: Option<bool>,
    id: Option<egui::Id>,
    busy: bool,
    /// [`Sense::click`], [`Sense::CLICK`] for a button that is not a Tab
    /// stop, or [`Sense::click_and_drag`] for one that drags.
    sense: Sense,
}

impl<'a> Button<'a> {
    /// A primary button named `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            variant: ButtonVariant::Primary,
            tone: Tone::Neutral,
            icon: None,
            trailing_icon: None,
            held: false,
            icon_only: false,
            pressed: None,
            id: None,
            busy: false,
            sense: Sense::click(),
        }
    }

    /// The button's emphasis. Default [`ButtonVariant::Primary`].
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// [`Tone::Error`] marks a destructive action: a primary button takes the
    /// error fill and a secondary one the error words. Its words still say
    /// what it does. Other tones look neutral.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// A decorative glyph before the words: an [`icons::Icon`] or a [`Glyph`].
    pub fn icon(mut self, icon: impl Into<Glyph<'a>>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// A decorative glyph after the words, such as a menu trigger's chevron.
    pub fn trailing_icon(mut self, icon: impl Into<Glyph<'a>>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    /// Mark the button busy while the action it started runs, and clear it
    /// when the action ends. A busy button keeps its size, its variant's
    /// colours and its name, and shows a spinner centred over its words,
    /// which keep their space unseen. It is reported busy and disabled, stays
    /// a Tab stop that keeps the focus, and reports no click for a pointer,
    /// Enter or Space. The busy state is not announced; report the outcome,
    /// such as with [`crate::molecules::result_notice`].
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Draw the disabled treatment, report the button disabled and never
    /// report a click, while it can still hold the focus: for a control the
    /// contract keeps focusable when it is disabled.
    pub(crate) fn held_disabled(mut self) -> Self {
        self.held = true;
        self
    }

    /// Show the icon alone in a square button, the label naming it only for
    /// assistive technology and as its hover text.
    pub(crate) fn icon_only(mut self) -> Self {
        self.icon_only = true;
        self
    }

    /// Give the button a known id, so its owner can move the focus to it.
    pub(crate) fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Whether Tab can reach the button. A helper inside another control,
    /// as a combobox's Clear button, takes clicks but not the focus.
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.sense = if tab_stop {
            Sense::click()
        } else {
            Sense::CLICK
        };
        self
    }

    /// Let the button be dragged as well as clicked, as a reorderable list's
    /// move button is. A click is still a press and release with no drag.
    pub(crate) fn draggable(mut self) -> Self {
        self.sense = Sense::click_and_drag();
        self
    }

    /// Make the button a toggle in this state: a pressed toggle shows the
    /// selected surface with a marker bar along its lower edge.
    pub(crate) fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// The words laid out, the room the glyphs take beside them, and the
    /// button's size.
    fn layout(&self, ui: &Ui) -> (std::sync::Arc<egui::Galley>, f32, egui::Vec2) {
        let font = foundations::emphasis(ui, foundations::TEXT_CONTROL);
        let words = if self.icon_only { "" } else { self.label };
        let galley =
            ui.painter().layout_no_wrap(words.to_owned(), font, egui::Color32::PLACEHOLDER);
        let glyph = foundations::TEXT_LARGE;
        let glyphs = [self.icon, self.trailing_icon].iter().flatten().count();
        #[allow(clippy::cast_precision_loss, reason = "there are at most two glyphs")]
        let glyph_room = glyphs as f32 * (glyph + foundations::SPACE_CONTROL);
        let line = foundations::TEXT_CONTROL * foundations::LINE_HEIGHT;
        let inset = egui::vec2(
            foundations::SPACE_3 + foundations::BORDER_WIDTH,
            foundations::SPACE_CONTROL + foundations::BORDER_WIDTH,
        );
        let size = if self.icon_only {
            egui::Vec2::splat(foundations::compact_control(ui))
        } else {
            (egui::vec2(galley.size().x + glyph_room, line) + inset * 2.0)
                .max(egui::vec2(foundations::target_size(ui), foundations::compact_control(ui)))
        };
        (galley, glyph_room, size)
    }

    /// The size the button takes, so a row can make room for it.
    pub(crate) fn size(&self, ui: &Ui) -> egui::Vec2 {
        self.layout(ui).2
    }

    /// Paint the button's surface for its state and return the colour of
    /// its words and glyphs.
    fn paint_surface(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        p: Palette,
        enabled: bool,
        hovered: bool,
    ) -> egui::Color32 {
        if enabled {
            let (fill, ink, border) = self.colours(p);
            let fill = if hovered {
                foundations::mix(fill, p.ink, HOVER_MIX)
            } else {
                fill
            };
            painter.rect(
                rect,
                foundations::RADIUS_BASE,
                fill,
                Stroke::new(foundations::BORDER_WIDTH, border),
                egui::StrokeKind::Inside,
            );
            if self.pressed == Some(true) {
                let bar = Rect::from_min_max(
                    egui::pos2(rect.left(), rect.bottom() - foundations::CUE_WIDTH),
                    rect.max,
                );
                painter.rect_filled(
                    bar,
                    egui::CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: RADIUS_BASE_U8,
                        se: RADIUS_BASE_U8,
                    },
                    border,
                );
            }
            if hovered && (self.variant == ButtonVariant::Secondary || self.pressed == Some(true)) {
                painter.rect_stroke(
                    rect.shrink(foundations::BORDER_WIDTH),
                    foundations::RADIUS_BASE - foundations::BORDER_WIDTH,
                    Stroke::new(foundations::BORDER_WIDTH, border),
                    egui::StrokeKind::Inside,
                );
            }
            ink
        } else {
            painter.rect_filled(rect, foundations::RADIUS_BASE, p.canvas);
            dashed_outline(painter, rect, p.control_border);
            p.muted
        }
    }

    /// The fill, words colour and boundary of an enabled button.
    fn colours(&self, p: Palette) -> (egui::Color32, egui::Color32, egui::Color32) {
        if self.pressed == Some(true) {
            return (p.selected, p.ink, p.selected_cue);
        }
        let error = self.tone == Tone::Error;
        match (self.variant, error) {
            (ButtonVariant::Primary, false) => (p.accent, p.on_accent, p.control_border),
            (ButtonVariant::Primary, true) => (p.error_emphasis, p.on_accent, p.control_border),
            (ButtonVariant::Secondary, false) => (p.paper, p.ink, p.control_border),
            (ButtonVariant::Secondary, true) => (p.paper, p.error_emphasis, p.control_border),
        }
    }
}

impl egui::Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        if self.icon_only && ui.layout().horizontal_justify() {
            // An icon-only button keeps its size, hit area included.
            let natural = ui.layout().with_cross_justify(false);
            return ui.with_layout(natural, |ui| ui.add(self)).inner;
        }
        let p = foundations::palette(ui);
        let enabled = ui.is_enabled() && !self.held;
        let glyph = foundations::TEXT_LARGE;
        let (galley, glyph_room, mut size) = self.layout(ui);
        if !self.icon_only && ui.layout().horizontal_justify() {
            size.x = size.x.max(ui.available_width());
        }
        let (rect, mut response) = match self.id {
            Some(id) => {
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                (rect, ui.interact(rect, id, self.sense))
            }
            None => ui.allocate_exact_size(size, self.sense),
        };
        let acts = enabled && !self.busy;
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::Button, acts, self.label);
            info.selected = self.pressed;
            info
        });
        if self.busy {
            ui.ctx().accesskit_node_builder(response.id, accesskit::Node::set_busy);
        }
        if (self.busy || self.held) && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
        }
        if self.icon_only {
            response = response.on_hover_text(self.label);
        }
        if !acts {
            response.flags.remove(egui::response::Flags::CLICKED);
            response.flags.remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
        }
        let painter = full_opacity(ui);
        let pressed = acts && response.is_pointer_button_down_on();
        let rect = rect.translate(egui::vec2(
            0.0,
            if pressed {
                foundations::PRESS_OFFSET
            } else {
                0.0
            },
        ));
        let ink = self.paint_surface(&painter, rect, p, enabled, acts && response.hovered());
        if self.busy && enabled {
            paint_ring(ui, &painter, rect.center(), foundations::TEXT_LARGE, ink);
            focus_ring(ui, &response, p);
            return response;
        }
        let content = if self.icon_only {
            glyph
        } else {
            galley.size().x + glyph_room
        };
        let mut x = rect.center().x - content / 2.0;
        let glyph_at = |painter: &egui::Painter, icon: Glyph<'_>, x: &mut f32| {
            let square = Rect::from_min_size(
                egui::pos2(*x, rect.center().y - glyph / 2.0),
                egui::Vec2::splat(glyph),
            );
            icons::paint(painter, square, icon, ink);
            *x += glyph + foundations::SPACE_CONTROL;
        };
        if let Some(icon) = self.icon {
            glyph_at(&painter, icon, &mut x);
        }
        if !self.icon_only {
            let width = galley.size().x;
            painter.galley(egui::pos2(x, rect.center().y - galley.size().y / 2.0), galley, ink);
            x += width + foundations::SPACE_CONTROL;
        }
        if let Some(icon) = self.trailing_icon {
            glyph_at(&painter, icon, &mut x);
        }
        focus_ring(ui, &response, p);
        response
    }
}

/// `--armature-hover-mix`: how much ink a hovered button's fill takes.
const HOVER_MIX: f32 = 0.05;

/// [`foundations::RADIUS_BASE`] as a corner radius.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the radius is a small, positive whole number"
)]
const RADIUS_BASE_U8: u8 = foundations::RADIUS_BASE as u8;

/// A button named `label` with the emphasis `variant`. See [`Button`] for a
/// tone or icons.
pub fn button(ui: &mut Ui, label: &str, variant: ButtonVariant) -> Response {
    ui.add(Button::new(label).variant(variant))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_tone_fills_a_primary_button_and_colours_a_secondary_one() {
        let p = Palette::LIGHT;
        let error = Button::new("Remove").tone(Tone::Error);
        assert_eq!(error.colours(p), (p.error_emphasis, p.on_accent, p.control_border));
        let secondary = error.variant(ButtonVariant::Secondary);
        assert_eq!(secondary.colours(p), (p.paper, p.error_emphasis, p.control_border));
        let plain = Button::new("Save").tone(Tone::Warning);
        assert_eq!(
            plain.colours(p),
            (p.accent, p.on_accent, p.control_border),
            "other tones look neutral"
        );
    }
}
