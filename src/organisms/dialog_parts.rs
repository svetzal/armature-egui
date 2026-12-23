//! The title bar, contents and actions a dialog and a sheet share.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations;
use crate::icons::Icon;
use crate::modal::Initial;
use egui::{Align, AsIdSalt, Id, IdSalt, Layout, RichText, Role, Ui, accesskit};

/// What a [`Dialog`](super::Dialog) or [`Sheet`](super::Sheet) reports in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogResponse<R> {
    /// What the contents returned, while it is open.
    pub inner: Option<R>,
    /// The person asked to close it, with Close or Escape.
    pub close: bool,
}

/// What a [`Dialog`](super::Dialog) and a [`Sheet`](super::Sheet) are made of.
#[derive(Clone, Copy)]
pub(super) struct DialogParts<'a> {
    id_salt: IdSalt,
    pub(super) title: &'a str,
    pub(super) close_label: &'a str,
    pub(super) initial_focus: Option<Id>,
    pub(super) return_focus: Option<Id>,
}

/// The ids a dialog keeps: its area, its focus state and its Close button.
pub(super) struct DialogIds {
    pub(super) area: Id,
    pub(super) focus: Id,
    pub(super) close: Id,
}

impl<'a> DialogParts<'a> {
    pub(super) fn new(id_salt: impl AsIdSalt, title: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            title,
            close_label: "Close",
            initial_focus: None,
            return_focus: None,
        }
    }

    pub(super) fn ids(&self, ui: &Ui) -> DialogIds {
        let id = ui.make_persistent_id(self.id_salt);
        DialogIds {
            area: id.with("area"),
            focus: id.with("focus"),
            close: id.with("close"),
        }
    }

    /// The named widget, else the first one after the title bar's Close.
    pub(super) fn initial(&self, close: Id) -> Initial {
        self.initial_focus.map_or(Initial::After(close), Initial::Widget)
    }
}

/// A dialog's contents with nothing after them.
pub(super) fn contents_only<R>(shown: DialogResponse<(R, Option<()>)>) -> DialogResponse<R> {
    DialogResponse {
        inner: shown.inner.map(|(inner, _)| inner),
        close: shown.close,
    }
}

/// A dialog's contents with its actions after them.
pub(super) fn with_actions<R, A>(shown: DialogResponse<(R, Option<A>)>) -> DialogResponse<(R, A)> {
    DialogResponse {
        inner: shown.inner.and_then(|(inner, acted)| acted.map(|acted| (inner, acted))),
        close: shown.close,
    }
}

/// The contents, then a panel space, then the actions at the trailing edge.
pub(super) fn contents_then_actions<R, A>(
    ui: &mut Ui,
    contents: impl FnOnce(&mut Ui) -> R,
    actions: impl FnOnce(&mut Ui) -> A,
) -> (R, Option<A>) {
    let inner = contents(ui);
    foundations::gap(ui, foundations::SPACE_PANEL);
    (inner, Some(trailing_row(ui, actions)))
}

/// A scope exposed as a dialog named by `title`, modal or not.
pub(super) fn dialog_scope<R>(
    ui: &mut Ui,
    title: &str,
    modal: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    crate::a11y::plain_layer(ui);
    let dialog = egui::UiBuilder::new()
        .accessibility_role(Role::Dialog)
        .accessibility_label(title);
    ui.scope_with_bounds(dialog, |ui| {
        if modal {
            ui.ctx().accesskit_node_builder(ui.unique_id(), accesskit::Node::set_modal);
        }
        add(ui)
    })
    .inner
}

/// A dialog's title bar: the level 2 title and a Close icon button at the
/// trailing end. Returns whether Close was activated.
pub(super) fn title_bar(ui: &mut Ui, title: &str, close_label: &str, close_id: Id) -> bool {
    let p = foundations::palette(ui);
    ui.horizontal(|ui| {
        let close = atoms::Button::new(close_label)
            .variant(atoms::ButtonVariant::Secondary)
            .icon(Icon::X)
            .icon_only()
            .id(close_id);
        let words = ui.available_width() - close.size(ui).x - ui.spacing().item_spacing.x;
        let heading = ui
            .allocate_ui_with_layout(
                egui::vec2(words, foundations::CONTROL_HEIGHT_COMPACT),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_width(words);
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .font(foundations::emphasis(ui, foundations::TEXT_HEADING))
                                .line_height(Some(
                                    foundations::TEXT_HEADING * foundations::LINE_HEIGHT,
                                ))
                                .color(p.ink),
                        )
                        .wrap(),
                    )
                },
            )
            .inner;
        crate::molecules::expose_heading(ui, &heading, title, 2);
        ui.add(close).clicked()
    })
    .inner
}

/// A row of controls at the trailing edge, in reading order: the row is as
/// wide as last frame's, after a space that fills the rest.
fn trailing_row<A>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> A) -> A {
    let width_id = ui.unique_id().with("trailing-row");
    let last = ui.data(|data| data.get_temp::<f32>(width_id)).unwrap_or_default();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = foundations::SPACE_CONTROL;
        ui.add_space((ui.available_width() - last).max(0.0));
        let start = ui.cursor().left();
        let added = add(ui);
        let width = ui.min_rect().right() - start;
        if (width - last).abs() > 0.5 {
            ui.data_mut(|data| data.insert_temp(width_id, width));
            ui.ctx().request_discard("trailing row width changed");
        }
        added
    })
    .inner
}
