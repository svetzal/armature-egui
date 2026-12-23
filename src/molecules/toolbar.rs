//! A toolbar: one Tab stop for a row of controls.

use crate::a11y::BoundedScope as _;
use crate::foundations;
use crate::keys;
use egui::{AsIdSalt, IdSalt, Key, Rect, Response, Role, Sense, Stroke, Ui, Widget, accesskit};

/// A set of controls that is one Tab stop: Armature's `toolbar` molecule,
/// the WAI-ARIA Toolbar pattern.
///
/// Controls go in groups, a separator divides one group from the next, and
/// a group can have a name. Add each control with [`ToolbarGroup::add`] so
/// the toolbar knows it. The toolbar holds no state of the application's:
/// the caller owns what each control does and whether it is pressed or
/// disabled.
///
/// Tab reaches one control: the one last focused, at first the first. Left
/// and Right (Up and Down in a vertical toolbar) move between the enabled
/// controls and wrap; Home and End go to the first and last. Tab and
/// Shift+Tab leave the toolbar. A control added with
/// [`ToolbarGroup::add_field`], such as a text field, keeps its own keys.
///
/// A toolbar is a wrapping row. [`Toolbar::vertical`] stacks it, with the
/// buttons that have words as wide as the widest control.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::icons::Icon;
/// use armature_egui::molecules::{IconButton, Toolbar};
///
/// let mut items = 2;
/// Toolbar::new("actions", "Item actions").show(ui, |bar| {
///     bar.group(|group| {
///         if group.add(IconButton::new("Add", Icon::Plus)).clicked() {
///             items += 1;
///         }
///     });
///     bar.named_group("View", |group| {
///         group.add(IconButton::new("Show hidden items", Icon::Eye).pressed(false));
///     });
/// });
/// # });
/// ```
#[must_use = "show the toolbar with `Toolbar::show`"]
pub struct Toolbar<'a> {
    id_salt: IdSalt,
    label: &'a str,
    vertical: bool,
}

impl<'a> Toolbar<'a> {
    /// A horizontal toolbar named `label`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            vertical: false,
        }
    }

    /// Stack the toolbar's controls vertically.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Draw the toolbar, with `add` adding its groups.
    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut ToolbarUi<'_>) -> R) -> R {
        let id = ui.make_persistent_id(self.id_salt);
        let mut state: ToolbarState = ui.data(|data| data.get_temp(id)).unwrap_or_default();
        let leaving = toolbar_keys(ui, &state.controls, self.vertical);
        let sizing = self.vertical && state.width.is_none();
        let layout = if self.vertical {
            egui::Layout::top_down_justified(egui::Align::Min)
        } else {
            egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)
        };
        let mut toolbar = egui::UiBuilder::new()
            .accessibility_role(Role::Toolbar)
            .accessibility_label(self.label)
            .layout(layout);
        if sizing {
            toolbar = toolbar.sizing_pass().invisible();
        }
        if !self.vertical {
            // As egui's own wrapping row: one control tall to start, so the
            // row is not centred in all the height left.
            let row = egui::vec2(ui.available_size_before_wrap().x, ui.spacing().interact_size.y);
            toolbar = toolbar.max_rect(Rect::from_min_size(ui.cursor().min, row));
        }
        let shown = ui.scope_with_bounds(toolbar, |ui| {
            let orientation = if self.vertical {
                accesskit::Orientation::Vertical
            } else {
                accesskit::Orientation::Horizontal
            };
            ui.ctx()
                .accesskit_node_builder(ui.unique_id(), |node| node.set_orientation(orientation));
            if let Some(width) = state.width.filter(|_| self.vertical) {
                ui.set_max_width(width);
            }
            ui.spacing_mut().item_spacing = egui::Vec2::splat(foundations::SPACE_2);
            let mut bar = ToolbarUi {
                ui,
                controls: Vec::new(),
                groups: 0,
                vertical: self.vertical,
                last_height: 0.0,
            };
            let inner = add(&mut bar);
            (inner, bar.controls)
        });
        let (inner, controls) = shown.inner;
        if sizing {
            // Measured with every control disabled; only the count is kept.
            state.width = Some(shown.response.rect.width());
            state.controls = controls;
            ui.ctx().request_discard("toolbar sized its column");
        } else {
            if self.vertical && controls.len() != state.controls.len() {
                state.width = None;
                ui.ctx().request_repaint();
            }
            state.follow_focus(ui, controls, leaving);
        }
        ui.data_mut(|data| data.insert_temp(id, state));
        inner
    }
}

/// A [`Toolbar`] as its groups are added.
pub struct ToolbarUi<'u> {
    ui: &'u mut Ui,
    controls: Vec<ToolbarControl>,
    groups: usize,
    vertical: bool,
    last_height: f32,
}

impl ToolbarUi<'_> {
    /// Add a group of controls, after a separator unless it is the first.
    pub fn group<R>(&mut self, add: impl FnOnce(&mut ToolbarGroup<'_>) -> R) -> R {
        self.add_group(None, add)
    }

    /// Add a group of controls named `label`.
    pub fn named_group<R>(
        &mut self,
        label: &str,
        add: impl FnOnce(&mut ToolbarGroup<'_>) -> R,
    ) -> R {
        self.add_group(Some(label), add)
    }

    fn add_group<R>(
        &mut self,
        label: Option<&str>,
        add: impl FnOnce(&mut ToolbarGroup<'_>) -> R,
    ) -> R {
        if self.groups > 0 {
            self.separator();
        }
        self.groups += 1;
        let layout = if self.vertical {
            egui::Layout::top_down_justified(egui::Align::Min)
        } else {
            egui::Layout::left_to_right(egui::Align::Center)
        };
        let mut group = egui::UiBuilder::new().layout(layout);
        if let Some(label) = label {
            group = group.accessibility_role(Role::Group).accessibility_label(label);
        }
        let controls = &mut self.controls;
        let shown = self.ui.scope_with_bounds(group, |ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::splat(foundations::SPACE_1);
            add(&mut ToolbarGroup { ui, controls })
        });
        self.last_height = shown.response.rect.height();
        shown.inner
    }

    /// A decorative line between groups, across the toolbar's direction.
    /// It is painted only: the contract names the groups, not the lines.
    fn separator(&mut self) {
        let p = foundations::palette(self.ui);
        let line = Stroke::new(foundations::BORDER_WIDTH, p.line);
        let inset = foundations::SPACE_1;
        if self.vertical {
            // While the toolbar measures its controls, the line takes no width.
            let across = if self.ui.is_sizing_pass() {
                0.0
            } else {
                self.ui.available_width()
            };
            let size = egui::vec2(across, foundations::BORDER_WIDTH);
            let (rect, _) = self.ui.allocate_exact_size(size, Sense::hover());
            self.ui.painter().hline(
                rect.left() + inset..=rect.right() - inset,
                rect.center().y,
                line,
            );
        } else {
            let size = egui::vec2(foundations::BORDER_WIDTH, self.last_height);
            let (rect, _) = self.ui.allocate_exact_size(size, Sense::hover());
            self.ui.painter().vline(
                rect.center().x,
                rect.top() + inset..=rect.bottom() - inset,
                line,
            );
        }
    }
}

/// A group in a [`Toolbar`], to which its controls are added.
pub struct ToolbarGroup<'g> {
    ui: &'g mut Ui,
    controls: &'g mut Vec<ToolbarControl>,
}

impl ToolbarGroup<'_> {
    /// Add a control. The arrow keys, Home and End move away from it.
    pub fn add(&mut self, widget: impl Widget) -> Response {
        self.add_control(widget, false)
    }

    /// Add a control whose keys keep their own meaning, such as a text field
    /// or a select. Tab still leaves the toolbar from it.
    pub fn add_field(&mut self, widget: impl Widget) -> Response {
        self.add_control(widget, true)
    }

    fn add_control(&mut self, widget: impl Widget, field: bool) -> Response {
        let response = self.ui.add(widget);
        self.controls.push(ToolbarControl {
            id: response.id,
            enabled: response.enabled() && response.sense.is_focusable(),
            field,
        });
        response
    }
}

/// One control a [`Toolbar`] knows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ToolbarControl {
    id: egui::Id,
    enabled: bool,
    /// Its keys keep their own meaning.
    field: bool,
}

/// What a [`Toolbar`] remembers between frames.
#[derive(Clone, Debug, Default)]
struct ToolbarState {
    /// The controls in the order they were added last frame.
    controls: Vec<ToolbarControl>,
    /// The control Tab reaches.
    stop: Option<egui::Id>,
    /// Whether the focus was on one of the controls.
    inside: bool,
    /// A vertical toolbar's width, measured once its controls are known.
    width: Option<f32>,
}

impl ToolbarState {
    /// After drawing: keep the stop on the focused control, and send focus
    /// that Tab or Shift+Tab brought in from outside to the stop.
    fn follow_focus(&mut self, ui: &Ui, controls: Vec<ToolbarControl>, leaving: bool) {
        let first = controls.iter().find(|control| control.enabled).map(|control| control.id);
        let stop = self
            .stop
            .filter(|stop| controls.iter().any(|control| control.id == *stop && control.enabled))
            .or(first);
        let focused = ui.memory(egui::Memory::focused);
        let on = focused.filter(|focused| controls.iter().any(|control| control.id == *focused));
        self.stop = match on {
            Some(_) if leaving => stop,
            Some(on) => {
                let tabbed = matches!(
                    ui.memory(egui::Memory::focused_via),
                    Some(egui::FocusDirection::Next | egui::FocusDirection::Previous)
                );
                match stop {
                    Some(stop) if tabbed && !self.inside && stop != on => {
                        ui.memory_mut(|memory| memory.request_focus(stop));
                        Some(stop)
                    }
                    _ => Some(on),
                }
            }
            None => stop,
        };
        self.inside = on.is_some() && !leaving;
        self.controls = controls;
    }
}

/// Before drawing: move the focus with the arrow keys, Home and End, and
/// send Tab and Shift+Tab past the toolbar's ends. Returns whether the focus
/// is leaving the toolbar.
fn toolbar_keys(ui: &Ui, controls: &[ToolbarControl], vertical: bool) -> bool {
    let Some(focused) = ui.memory(egui::Memory::focused) else {
        return false;
    };
    let Some(at) = controls.iter().position(|control| control.id == focused) else {
        return false;
    };
    let enabled: Vec<usize> =
        (0..controls.len()).filter(|index| controls[*index].enabled).collect();
    let (Some(&first), Some(&last)) = (enabled.first(), enabled.last()) else {
        return false;
    };
    let (previous, next) = if vertical {
        (Key::ArrowUp, Key::ArrowDown)
    } else {
        (Key::ArrowLeft, Key::ArrowRight)
    };
    let mut current = at;
    for (key, modifiers) in keys::pressed(ui) {
        if key == Key::Tab && (modifiers.is_none() || modifiers.shift_only()) {
            let (end, direction) = if modifiers.shift_only() {
                (first, egui::FocusDirection::Previous)
            } else {
                (last, egui::FocusDirection::Next)
            };
            ui.memory_mut(|memory| {
                memory.request_focus(controls[end].id);
                memory.move_focus(direction);
            });
            return true;
        }
        if controls[current].field || !modifiers.is_none() {
            continue;
        }
        let place = enabled.iter().position(|index| *index == current).unwrap_or_default();
        let target = match key {
            _ if key == next => Some(enabled[(place + 1) % enabled.len()]),
            _ if key == previous => Some(enabled[(place + enabled.len() - 1) % enabled.len()]),
            Key::Home => Some(first),
            Key::End => Some(last),
            _ => None,
        };
        if matches!(key, Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight) {
            keys::hold_focus(ui);
        }
        if let Some(target) = target {
            current = target;
            ui.memory_mut(|memory| memory.request_focus(controls[target].id));
        }
    }
    false
}
