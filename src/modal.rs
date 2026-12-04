//! The focus a dialog takes and gives back, shared by
//! [`crate::molecules::ConfirmDialog`] and the organisms' dialog and sheet.

use crate::foundations::{self, Palette};
use egui::{Id, LayerId, Stroke, Ui};

/// Where the focus goes when a dialog opens.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Initial {
    /// To this widget.
    Widget(Id),
    /// To the first widget after this one (a title bar's Close button), or
    /// back to it when nothing follows.
    After(Id),
    /// Nowhere: the focus stays where it is, as a non-modal sheet opens.
    Stay,
}

/// Where a dialog stands between frames.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    /// Closed, with nothing to give back.
    #[default]
    Closed,
    /// Open. `focusing` while it has yet to take the focus: a dialog's first
    /// frame only sizes it, and a widget in that frame cannot hold the
    /// focus. `inside` while the focus is in it.
    Open { focusing: bool, inside: bool },
    /// Closed last frame with the focus inside, so the focus goes back now.
    Returning,
}

/// What a dialog remembers about the focus between frames.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DialogFocus {
    phase: Phase,
    /// The widget focused when the dialog opened.
    opener: Option<Id>,
}

impl DialogFocus {
    /// Load the dialog's focus state, give the focus back if it closed last
    /// frame, and move the focus in while it is opening. Call before drawing.
    pub(crate) fn begin(
        ui: &Ui,
        id: Id,
        open: bool,
        initial: Initial,
        return_focus: Option<Id>,
    ) -> Self {
        let mut state: Self = ui.data(|data| data.get_temp(id)).unwrap_or_default();
        if state.phase == Phase::Returning {
            let opener = state.opener.filter(|opener| ui.ctx().read_response(*opener).is_some());
            if let Some(target) = opener.or(return_focus) {
                ui.memory_mut(|memory| memory.request_focus(target));
            }
            state = Self::default();
        }
        if open && state.phase == Phase::Closed {
            state.opener = ui.memory(egui::Memory::focused);
            state.phase = Phase::Open {
                focusing: !matches!(initial, Initial::Stay),
                inside: false,
            };
        }
        if let Phase::Open { focusing: true, .. } = state.phase {
            match initial {
                Initial::Widget(target) => ui.memory_mut(|memory| memory.request_focus(target)),
                Initial::After(close) => ui.memory_mut(|memory| {
                    memory.request_focus(close);
                    memory.move_focus(egui::FocusDirection::Next);
                }),
                Initial::Stay => {}
            }
        }
        state
    }

    /// Whether the focus was in the dialog at the end of last frame.
    pub(crate) fn was_inside(&self) -> bool {
        matches!(self.phase, Phase::Open { inside: true, .. })
    }

    /// Record where the focus is after drawing the dialog on `layer`, and
    /// mark it for giving the focus back once it closes. A dialog the focus
    /// never entered (a non-modal sheet) leaves the focus where it is.
    pub(crate) fn end(mut self, ui: &Ui, id: Id, open: bool, layer: Option<LayerId>) {
        let focused = ui.memory(egui::Memory::focused);
        let focused_layer = focused
            .and_then(|focused| ui.ctx().read_response(focused))
            .map(|response| response.layer_id);
        self.phase = match (self.phase, open) {
            (Phase::Open { focusing, inside }, true) => {
                let now_inside = layer.is_some() && focused_layer == layer;
                Phase::Open {
                    focusing: focusing && !now_inside,
                    // Escape takes egui's focus away before the dialog
                    // closes; the focus was still inside.
                    inside: now_inside || (focused.is_none() && inside),
                }
            }
            (Phase::Open { inside: true, .. }, false) => {
                ui.ctx().request_repaint();
                Phase::Returning
            }
            (phase, true) => phase,
            (_, false) => Phase::Closed,
        };
        ui.data_mut(|data| data.insert_temp(id, self));
    }
}

/// `--armature-space-shell`: the gutter a dialog keeps from the window's
/// edges.
pub(crate) const SPACE_SHELL: f32 = 28.0;

/// A dialog's surface: paper, a line border, the panel radius and padding,
/// and a shadow.
pub(crate) fn surface(p: Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.paper)
        .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
        .corner_radius(foundations::RADIUS_PANEL)
        .inner_margin(foundations::margin(foundations::SPACE_PANEL))
        .shadow(shadow(p))
}

/// The shadow under a raised surface: a menu, a toast or a dialog.
pub(crate) fn shadow(p: Palette) -> egui::Shadow {
    egui::Shadow {
        offset: [0, foundations::margin(foundations::SPACE_1)],
        blur: 12,
        spread: 0,
        color: p.shadow,
    }
}

/// The width inside a dialog's padding: twice the search width, never
/// wider than the window less its gutter.
pub(crate) fn width(ui: &Ui) -> f32 {
    let room = ui.ctx().content_rect().width() - SPACE_SHELL;
    (foundations::SEARCH_WIDTH * 2.0).min(room) - foundations::SPACE_PANEL * 2.0
}
