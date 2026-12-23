//! A button that shows only an icon.

use crate::atoms;
use egui::{Response, Ui, Widget};

/// A square, icon-only action with a required name: Armature's
/// `icon_button` molecule.
///
/// `label` names the button for assistive technology and shows as its hover
/// text; the glyph is decorative. It is one compact control square, with the
/// same variants, keys and disabled treatment as [`atoms::Button`]. Set
/// [`IconButton::pressed`] to make it a toggle: a pressed button reports its
/// toggled state and shows the selected surface with a marker bar along its
/// lower edge, so the state does not rest on colour.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::icons::Icon;
/// use armature_egui::molecules::IconButton;
///
/// let mut shown = false;
/// if ui.add(IconButton::new("Add example", Icon::Plus)).clicked() {}
/// if ui.add(IconButton::new("Show hidden items", Icon::Eye).pressed(shown)).clicked() {
///     shown = !shown;
/// }
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use = "add the button with `ui.add(icon_button)`"]
pub struct IconButton<'a> {
    button: atoms::Button<'a>,
}

impl<'a> IconButton<'a> {
    /// A secondary icon button showing `icon`, an [`Icon`](crate::icons::Icon) or the
    /// application's own [`crate::icons::Glyph`], named `label`.
    pub fn new(label: &'a str, icon: impl Into<crate::icons::Glyph<'a>>) -> Self {
        Self {
            button: atoms::Button::new(label)
                .variant(atoms::ButtonVariant::Secondary)
                .icon(icon)
                .icon_only(),
        }
    }

    /// The button's emphasis. Default [`atoms::ButtonVariant::Secondary`].
    pub fn variant(mut self, variant: atoms::ButtonVariant) -> Self {
        self.button = self.button.variant(variant);
        self
    }

    /// Make the button a toggle, pressed or not. Leave it unset for an
    /// ordinary action.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.button = self.button.pressed(pressed);
        self
    }

    /// While `held`, draw the disabled treatment and report the button
    /// disabled, but keep it a Tab stop that does nothing: for a control the
    /// contract keeps focusable when it is disabled.
    pub(crate) fn held_disabled(mut self, held: bool) -> Self {
        if held {
            self.button = self.button.held_disabled();
        }
        self
    }

    /// Give the button a known id, so its owner can move the focus to it.
    pub(crate) fn id(mut self, id: egui::Id) -> Self {
        self.button = self.button.id(id);
        self
    }

    /// Let the button be dragged as well as clicked.
    pub(crate) fn draggable(mut self) -> Self {
        self.button = self.button.draggable();
        self
    }

    /// The size the button takes.
    pub(crate) fn size(&self, ui: &Ui) -> egui::Vec2 {
        self.button.size(ui)
    }

    /// Whether Tab can reach the button, as [`atoms::Button`]'s.
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.button = self.button.tab_stop(tab_stop);
        self
    }
}

impl Widget for IconButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.add(self.button)
    }
}
