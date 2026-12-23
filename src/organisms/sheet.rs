//! A modal sheet at the edge of the window.

use super::dialog_parts::{
    DialogParts, DialogResponse, contents_only, contents_then_actions, dialog_scope, title_bar,
    with_actions,
};
use crate::foundations::{self, Palette};
use crate::keys;
use crate::modal::{self, DialogFocus, Initial};
use egui::{AsIdSalt, Id, Key, Stroke, Ui, Vec2};

/// A dialog anchored to the trailing edge, the full height of the window,
/// for the details of one thing: Armature's `sheet` organism.
///
/// It has a [`Dialog`](super::Dialog)'s title bar, contents and actions. The title bar
/// stays at the top while the contents scroll. The application owns whether
/// the sheet is open and closes it when [`DialogResponse::close`] is set.
///
/// A sheet is modal unless [`Sheet::modal`] says otherwise, and a modal
/// sheet behaves as a [`Dialog`](super::Dialog): it dims the page, takes the focus, keeps
/// Tab inside and gives the focus back.
///
/// A non-modal sheet leaves the page usable beside it, for a sheet that
/// follows a selection in the page. Opening it does not move the focus. Tab
/// and Shift+Tab move through it in the page's order, without wrapping.
/// Escape asks to close it while the focus is in it. When it closes with the
/// focus in it, the focus returns to the widget that had it when the sheet
/// opened, or, if that widget is gone, to [`Sheet::return_focus`]; when the
/// focus is elsewhere, it stays there.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::Paragraph;
/// use armature_egui::organisms::Sheet;
///
/// let mut selected = Some("Alder");
/// let shown = Sheet::new("tree", selected.unwrap_or("Tree"))
///     .modal(false)
///     .show(ui, selected.is_some(), |ui| ui.add(Paragraph::new("One of three trees.")));
/// if shown.close {
///     selected = None;
/// }
/// # });
/// ```
#[must_use = "show the sheet with `Sheet::show`"]
pub struct Sheet<'a> {
    parts: DialogParts<'a>,
    modal: bool,
}

impl<'a> Sheet<'a> {
    /// A modal sheet titled `title`, whose Close button is named "Close".
    pub fn new(id_salt: impl AsIdSalt, title: &'a str) -> Self {
        Self {
            parts: DialogParts::new(id_salt, title),
            modal: true,
        }
    }

    /// Whether the sheet is modal. A non-modal sheet leaves the page usable.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// The Close button's name, in place of "Close".
    pub fn close_label(mut self, words: &'a str) -> Self {
        self.parts.close_label = words;
        self
    }

    /// The widget that takes the focus when a modal sheet opens.
    pub fn initial_focus(mut self, id: Id) -> Self {
        self.parts.initial_focus = Some(id);
        self
    }

    /// The widget that takes the focus when the sheet closes with the focus
    /// in it and the widget that had the focus when it opened is gone.
    pub fn return_focus(mut self, id: Id) -> Self {
        self.parts.return_focus = Some(id);
        self
    }

    /// Show the sheet while `open`, with `contents` beneath its title bar.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        open: bool,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> DialogResponse<R> {
        contents_only(self.show_inner(ui, open, |ui| (contents(ui), None::<()>)))
    }

    /// Show the sheet while `open`, with `contents`, then `actions` at its
    /// trailing edge. `inner` holds what both returned.
    pub fn show_with_actions<R, A>(
        self,
        ui: &mut Ui,
        open: bool,
        contents: impl FnOnce(&mut Ui) -> R,
        actions: impl FnOnce(&mut Ui) -> A,
    ) -> DialogResponse<(R, A)> {
        with_actions(self.show_inner(ui, open, |ui| contents_then_actions(ui, contents, actions)))
    }

    fn show_inner<R>(
        self,
        ui: &mut Ui,
        open: bool,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> DialogResponse<R> {
        let Self { parts, modal } = self;
        let ids = parts.ids(ui);
        let initial = if modal {
            parts.initial(ids.close)
        } else {
            Initial::Stay
        };
        let focus = DialogFocus::begin(ui, ids.focus, open, initial, parts.return_focus);
        if !open {
            focus.end(ui, ids.focus, false, None);
            return DialogResponse {
                inner: None,
                close: false,
            };
        }
        let p = foundations::palette(ui);
        let window = ui.ctx().content_rect();
        let size =
            egui::vec2((foundations::SEARCH_WIDTH * 2.0).min(window.width()), window.height());
        let draw = |ui: &mut Ui| {
            ui.set_min_size(size);
            ui.set_max_size(size);
            dialog_scope(ui, parts.title, modal, |ui| sheet_contents(ui, p, parts, ids.close, body))
        };
        let area = egui::Modal::default_area(ids.area).anchor(egui::Align2::RIGHT_TOP, Vec2::ZERO);
        let frame = egui::Frame::new().fill(p.paper).shadow(modal::shadow(p));
        let (layer, (closed, inner)) = if modal {
            let shown = egui::Modal::new(ids.area)
                .area(area)
                .backdrop_color(p.shadow)
                .frame(frame)
                .show(ui.ctx(), draw);
            (shown.response.layer_id, shown.inner)
        } else {
            let shown = area.show(ui.ctx(), |ui| frame.show(ui, draw).inner);
            (shown.response.layer_id, shown.inner)
        };
        // Read after the contents, as a dialog does.
        let escaped =
            keys::pressed_alone(ui).contains(&Key::Escape) && (modal || focus.was_inside());
        focus.end(ui, ids.focus, true, Some(layer));
        DialogResponse {
            inner: Some(inner),
            close: closed || escaped,
        }
    }
}

/// A sheet's insides: the title bar with a line under it, then the contents
/// scrolling beneath, and a line along the leading edge. Returns whether
/// Close was activated and what the contents returned.
fn sheet_contents<R>(
    ui: &mut Ui,
    p: Palette,
    parts: DialogParts<'_>,
    close_id: Id,
    body: impl FnOnce(&mut Ui) -> R,
) -> (bool, R) {
    let edge = ui.max_rect();
    ui.spacing_mut().item_spacing.y = 0.0;
    let bar = egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(
            foundations::margin(foundations::SPACE_PANEL),
            foundations::margin(foundations::SPACE_3),
        ))
        .show(ui, |ui| title_bar(ui, parts.title, parts.close_label, close_id));
    let line = Stroke::new(foundations::BORDER_WIDTH, p.line);
    ui.painter().hline(edge.x_range(), bar.response.rect.bottom(), line);
    let inner = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(foundations::margin(foundations::SPACE_PANEL))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = foundations::SPACE_3;
                    body(ui)
                })
                .inner
        })
        .inner;
    ui.painter().vline(edge.left(), edge.y_range(), line);
    (bar.inner, inner)
}
