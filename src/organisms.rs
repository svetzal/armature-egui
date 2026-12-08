//! Organisms: regions of a page built from atoms and molecules.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use crate::keys;
use crate::modal::{self, DialogFocus, Initial};
use egui::{
    Align, AsIdSalt, Color32, FontId, Id, IdSalt, Key, Layout, Modifiers, Rect, Response, RichText,
    Role, Sense, Stroke, Ui, Vec2, accesskit,
};

mod calendar;
mod combobox;
mod date_picker;
mod navigation;
mod top_bar;
mod tree;

pub use calendar::{Calendar, CalendarWords};
pub use combobox::{ComboboxField, ComboboxOption, ComboboxOutput};
pub use date_picker::DatePicker;
pub(crate) use navigation::RailLayout;
pub use navigation::{Destination, GroupedNav, NavGroup, SideNav, SideNavResponse};
pub use top_bar::top_bar;
pub(crate) use top_bar::top_bar_inset;
pub use tree::{Children, TreeNode, TreeOutput, TreeState, TreeView};

/// An action menu: Armature's `action_menu` organism, the WAI-ARIA Menu
/// Button pattern.
///
/// The trigger opens a menu of [`atoms::MenuItem`]s beneath it, or above it
/// when there is no room below. [`ActionMenu::new`] makes the trigger an
/// icon button showing an ellipsis, named by its label, such as "Actions
/// for Example 001"; [`ActionMenu::with_text`] makes it a secondary button
/// with those words and a chevron. The trigger's name also names the menu.
///
/// Keyboard: Enter, Space or Down on the trigger opens the menu on the first
/// item, and Up on the last. Down and Up move and wrap; Home and End go to
/// the first and last item; a character moves to the next item whose words
/// start with it. Enter or Space activates the focused item. Escape closes
/// the menu and returns the focus to the trigger; Tab and Shift+Tab close it
/// and move on from the trigger. A click on the trigger opens the menu on
/// its first item, and a click outside closes it.
///
/// Activating an item closes the menu and returns the focus to the trigger;
/// [`ActionMenu::show`] then returns the item's index, so the application's
/// action runs after the focus is back. A disabled item does nothing and
/// leaves the menu open. [`ActionMenu::separator`] and [`ActionMenu::group`]
/// divide the items into groups. The menu holds no application state.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{MenuItem, Tone};
/// use armature_egui::organisms::ActionMenu;
///
/// let chosen = ActionMenu::new("row-1", "Actions for Example 001")
///     .item(MenuItem::new("Rename"))
///     .item(MenuItem::new("Archive").disabled(true))
///     .separator()
///     .item(MenuItem::new("Remove…").tone(Tone::Error))
///     .show(ui)
///     .inner;
/// if chosen == Some(2) {
///     // Ask before removing.
/// }
/// # });
/// ```
#[must_use = "show the menu with `ActionMenu::show`"]
pub struct ActionMenu<'a> {
    id_salt: IdSalt,
    name: &'a str,
    trigger: MenuTrigger,
    groups: Vec<MenuGroup<'a>>,
}

/// How an [`ActionMenu`]'s trigger looks.
#[derive(Clone, Copy, Debug)]
enum MenuTrigger {
    /// An icon button showing this glyph, named by the menu's label.
    Icon(Icon),
    /// A secondary button showing the menu's words and a chevron.
    Words,
}

/// Consecutive items of an [`ActionMenu`], named or not.
struct MenuGroup<'a> {
    name: Option<&'a str>,
    items: Vec<atoms::MenuItem<'a>>,
}

impl<'a> ActionMenu<'a> {
    /// A menu whose trigger is an ellipsis icon button named `label`.
    pub fn new(id_salt: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            name: label,
            trigger: MenuTrigger::Icon(Icon::Ellipsis),
            groups: vec![MenuGroup {
                name: None,
                items: Vec::new(),
            }],
        }
    }

    /// A menu whose trigger is a secondary button showing `words` and a
    /// chevron. The words name the trigger and the menu.
    pub fn with_text(id_salt: impl AsIdSalt, words: &'a str) -> Self {
        Self {
            trigger: MenuTrigger::Words,
            ..Self::new(id_salt, words)
        }
    }

    /// Show `icon` on an icon trigger instead of the ellipsis. A trigger with
    /// words keeps its chevron.
    pub fn icon(mut self, icon: Icon) -> Self {
        if let MenuTrigger::Icon(_) = self.trigger {
            self.trigger = MenuTrigger::Icon(icon);
        }
        self
    }

    /// Add an item to the current group.
    pub fn item(mut self, item: atoms::MenuItem<'a>) -> Self {
        if let Some(group) = self.groups.last_mut() {
            group.items.push(item);
        }
        self
    }

    /// Start a new, unnamed group, after a separator.
    pub fn separator(self) -> Self {
        self.start_group(None)
    }

    /// Start a new group named `name` for assistive technology, after a
    /// separator when items come before it.
    pub fn group(self, name: &'a str) -> Self {
        self.start_group(Some(name))
    }

    fn start_group(mut self, name: Option<&'a str>) -> Self {
        if self.groups.last().is_some_and(|group| group.items.is_empty()) {
            self.groups.pop();
        }
        self.groups.push(MenuGroup {
            name,
            items: Vec::new(),
        });
        self
    }

    /// Draw the trigger, and the menu while it is open. `inner` is the index
    /// of the item activated this frame, counting every item in order.
    pub fn show(self, ui: &mut Ui) -> egui::InnerResponse<Option<usize>> {
        let id = ui.make_persistent_id(self.id_salt);
        let trigger_id = id.with("trigger");
        let open_id = id.with("open");
        let item_id = |index: usize| id.with(("item", index));
        let labels: Vec<&str> = self
            .groups
            .iter()
            .flat_map(|group| &group.items)
            .map(atoms::MenuItem::label)
            .collect();
        let count = labels.len();
        let mut open = ui.data(|data| data.get_temp::<bool>(open_id)).unwrap_or(false);
        let focused = ui.memory(egui::Memory::focused);
        let focused_item = (0..count).find(|index| focused == Some(item_id(*index)));

        let mut focus = None;
        if open {
            match menu_keys(ui, focused_item, &labels) {
                Some(MenuKey::Move(index)) => focus = Some(item_id(index)),
                Some(MenuKey::Close) => {
                    open = false;
                    focus = Some(trigger_id);
                }
                Some(MenuKey::Leave(direction)) => {
                    open = false;
                    ui.memory_mut(|memory| {
                        memory.request_focus(trigger_id);
                        memory.move_focus(direction);
                    });
                }
                None => {}
            }
        } else if focused == Some(trigger_id)
            && let Some(first) = trigger_keys(ui)
        {
            open = count > 0;
            focus = (count > 0).then(|| item_id(if first { 0 } else { count - 1 }));
        }

        let response = ui.add(self.trigger_button(trigger_id));
        if response.clicked() {
            open = !open && count > 0;
            focus = Some(if open { item_id(0) } else { trigger_id });
        }
        if open
            && focus.is_none()
            && focused.is_some_and(|f| f != trigger_id && focused_item.is_none())
        {
            open = false;
        }

        let mut activated = None;
        if open {
            let (chosen, area) = self.menu(ui, id, response.rect, &item_id);
            if let Some(index) = chosen {
                activated = Some(index);
                open = false;
                focus = Some(trigger_id);
            } else if area.clicked_elsewhere() && !response.clicked() {
                open = false;
            }
        }
        if let Some(target) = focus {
            ui.memory_mut(|memory| memory.request_focus(target));
        }
        ui.ctx().accesskit_node_builder(trigger_id, |node| {
            node.set_has_popup(accesskit::HasPopup::Menu);
            node.set_expanded(open);
        });
        ui.data_mut(|data| data.insert_temp(open_id, open));
        egui::InnerResponse::new(activated, response)
    }

    /// The trigger, with a known id.
    fn trigger_button(&self, id: Id) -> atoms::Button<'a> {
        let button = atoms::Button::new(self.name).variant(atoms::ButtonVariant::Secondary).id(id);
        match self.trigger {
            MenuTrigger::Icon(icon) => button.icon(icon).icon_only(),
            MenuTrigger::Words => button.trailing_icon(Icon::ChevronDown),
        }
    }

    /// The open menu beneath (or above) `trigger`. Returns the item activated,
    /// if any, and the menu's response.
    fn menu(
        &self,
        ui: &Ui,
        id: Id,
        trigger: Rect,
        item_id: &dyn Fn(usize) -> Id,
    ) -> (Option<usize>, Response) {
        let p = foundations::palette(ui);
        let area_id = id.with("menu");
        let room = ui.ctx().content_rect();
        let size = egui::AreaState::load(ui.ctx(), area_id)
            .and_then(|state| state.size)
            .unwrap_or(Vec2::ZERO);
        let below = room.bottom() - trigger.bottom() >= size.y || trigger.top() < size.y;
        let start = room.right() - trigger.left() >= size.x || trigger.right() < size.x;
        let (pivot, at) = match (below, start) {
            (true, true) => (egui::Align2::LEFT_TOP, trigger.left_bottom()),
            (true, false) => (egui::Align2::RIGHT_TOP, trigger.right_bottom()),
            (false, true) => (egui::Align2::LEFT_BOTTOM, trigger.left_top()),
            (false, false) => (egui::Align2::RIGHT_BOTTOM, trigger.right_top()),
        };
        let gap = if below {
            foundations::SPACE_1
        } else {
            -foundations::SPACE_1
        };
        let mut activated = None;
        let area = egui::Area::new(area_id)
            .order(egui::Order::Foreground)
            .pivot(pivot)
            .fixed_pos(at + egui::vec2(0.0, gap))
            .show(ui.ctx(), |ui| {
                let menu = egui::UiBuilder::new()
                    .accessibility_role(Role::Menu)
                    .accessibility_label(self.name);
                ui.scope_with_bounds(menu, |ui| {
                    egui::Frame::new()
                        .fill(p.paper)
                        .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
                        .corner_radius(foundations::RADIUS_BASE)
                        .inner_margin(foundations::SPACE_1)
                        .shadow(egui::Shadow {
                            offset: [0, foundations::margin(foundations::SPACE_1)],
                            blur: 12,
                            spread: 0,
                            color: p.shadow,
                        })
                        .show(ui, |ui| activated = self.items(ui, item_id));
                });
            });
        (activated, area.response)
    }

    /// The groups of items, with separators between them.
    fn items(&self, ui: &mut Ui, item_id: &dyn Fn(usize) -> Id) -> Option<usize> {
        let p = foundations::palette(ui);
        ui.spacing_mut().item_spacing.y = 0.0;
        let widest = self
            .groups
            .iter()
            .flat_map(|group| &group.items)
            .map(|item| item.natural_width(ui))
            .fold(0.0, f32::max);
        let mut activated = None;
        let mut index = 0;
        for (number, group) in self.groups.iter().enumerate() {
            if number > 0 {
                let (rule, _) = ui.allocate_exact_size(
                    egui::vec2(widest, foundations::SPACE_1 * 2.0 + foundations::BORDER_WIDTH),
                    Sense::hover(),
                );
                ui.painter().hline(
                    rule.x_range(),
                    rule.center().y,
                    Stroke::new(foundations::BORDER_WIDTH, p.line),
                );
            }
            let mut builder = egui::UiBuilder::new();
            if let Some(name) = group.name {
                builder = builder.accessibility_role(Role::Group).accessibility_label(name);
            }
            ui.scope_with_bounds(builder, |ui| {
                for item in &group.items {
                    if ui.add(item.id(item_id(index)).width(widest)).clicked() {
                        activated = Some(index);
                    }
                    index += 1;
                }
            });
        }
        activated
    }
}

/// What a key does in an open [`ActionMenu`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuKey {
    /// Focus the item at this index.
    Move(usize),
    /// Close the menu and focus the trigger.
    Close,
    /// Close the menu and move on from the trigger in this direction.
    Leave(egui::FocusDirection),
}

/// The keys of an open menu this frame, applied in order. `focused` is the
/// index of the focused item, if any.
fn menu_keys(ui: &Ui, mut focused: Option<usize>, labels: &[&str]) -> Option<MenuKey> {
    let typed: Vec<char> = ui.input(|input| {
        input
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::Text(text) => text.chars().next(),
                _ => None,
            })
            .filter(|typed| !typed.is_whitespace())
            .collect()
    });
    let mut outcome = None;
    for (key, modifiers) in keys::pressed(ui) {
        let action = match key {
            Key::Escape if modifiers.is_none() => Some(MenuKey::Close),
            Key::Tab if modifiers.is_none() => Some(MenuKey::Leave(egui::FocusDirection::Next)),
            Key::Tab if modifiers.shift_only() => {
                Some(MenuKey::Leave(egui::FocusDirection::Previous))
            }
            _ if modifiers.is_none() => menu_move(key, focused, labels.len()).map(MenuKey::Move),
            _ => None,
        };
        if let Some(action) = action {
            if matches!(action, MenuKey::Move(_)) {
                keys::hold_focus(ui);
            }
            if let MenuKey::Move(index) = action {
                focused = Some(index);
            }
            outcome = Some(action);
        }
    }
    for character in typed {
        if let Some(index) = next_starting_with(labels, focused, character) {
            focused = Some(index);
            outcome = Some(MenuKey::Move(index));
        }
    }
    outcome
}

/// Where Down, Up, Home and End move the focus among `count` items. Down
/// and Up wrap; with no item focused, they start from the ends.
fn menu_move(key: Key, focused: Option<usize>, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match key {
        Key::ArrowDown => {
            Some(focused.map_or(0, |index| if index >= last { 0 } else { index + 1 }))
        }
        Key::ArrowUp => Some(focused.map_or(last, |index| index.checked_sub(1).unwrap_or(last))),
        Key::Home => Some(0),
        Key::End => Some(last),
        _ => None,
    }
}

/// The next item after `focused`, wrapping, whose words start with
/// `character`, ignoring case.
fn next_starting_with(labels: &[&str], focused: Option<usize>, character: char) -> Option<usize> {
    let count = labels.len();
    let start = focused.map_or(0, |index| index + 1);
    let wanted: String = character.to_lowercase().collect();
    (0..count)
        .map(|step| (start + step) % count)
        .find(|index| labels[*index].to_lowercase().starts_with(&wanted))
}

/// Whether a key on a closed trigger opens the menu: `Some(true)` on the
/// first item (Enter, Space, Down), `Some(false)` on the last (Up). The key
/// is consumed, so it does not also click the trigger.
fn trigger_keys(ui: &mut Ui) -> Option<bool> {
    let mut first = None;
    for key in keys::pressed_alone(ui) {
        let opens = match key {
            Key::Enter | Key::Space | Key::ArrowDown => Some(true),
            Key::ArrowUp => Some(false),
            _ => None,
        };
        if let Some(opens) = opens {
            ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
            keys::hold_focus(ui);
            first = Some(opens);
        }
    }
    first
}

/// A modal dialog for a short task, such as a small form: Armature's
/// `dialog` organism, the WAI-ARIA Dialog (Modal) pattern.
///
/// A title bar holds the title, which names the dialog, and a Close icon
/// button at its trailing end. The caller's contents follow, then, with
/// [`Dialog::show_with_actions`], the buttons that finish the task at the
/// trailing edge. The application owns whether the dialog is open and closes
/// it when [`DialogResponse::close`] is set.
///
/// When the dialog opens, the focus goes to [`Dialog::initial_focus`], else
/// to the first focusable widget after the title bar, else to Close. While
/// it is open the rest of the page takes no input or focus: Tab and
/// Shift+Tab wrap inside the dialog, and Escape closes it, as Close does.
/// When it closes, the focus returns to the widget that had it when the
/// dialog opened, or, if that widget is gone, to [`Dialog::return_focus`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant};
/// use armature_egui::organisms::Dialog;
///
/// let mut open = true;
/// let mut name = String::new();
/// let shown = Dialog::new("rename", "Rename the record").show_with_actions(
///     ui,
///     open,
///     |ui| ui.text_edit_singleline(&mut name),
///     |ui| atoms::button(ui, "Save", ButtonVariant::Primary).clicked(),
/// );
/// if shown.close || shown.inner.is_some_and(|(_, saved)| saved) {
///     open = false;
/// }
/// # });
/// ```
#[must_use = "show the dialog with `Dialog::show`"]
pub struct Dialog<'a> {
    parts: DialogParts<'a>,
}

/// What a [`Dialog`] or [`Sheet`] reports in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogResponse<R> {
    /// What the contents returned, while it is open.
    pub inner: Option<R>,
    /// The person asked to close it, with Close or Escape.
    pub close: bool,
}

impl<'a> Dialog<'a> {
    /// A dialog titled `title`, whose Close button is named "Close".
    pub fn new(id_salt: impl AsIdSalt, title: &'a str) -> Self {
        Self {
            parts: DialogParts::new(id_salt, title),
        }
    }

    /// The Close button's name, in place of "Close".
    pub fn close_label(mut self, words: &'a str) -> Self {
        self.parts.close_label = words;
        self
    }

    /// The widget that takes the focus when the dialog opens.
    pub fn initial_focus(mut self, id: Id) -> Self {
        self.parts.initial_focus = Some(id);
        self
    }

    /// The widget that takes the focus when the dialog closes and the widget
    /// that opened it is gone.
    pub fn return_focus(mut self, id: Id) -> Self {
        self.parts.return_focus = Some(id);
        self
    }

    /// Show the dialog while `open`, with `contents` beneath its title bar.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        open: bool,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> DialogResponse<R> {
        contents_only(self.show_inner(ui, open, |ui| (contents(ui), None::<()>)))
    }

    /// Show the dialog while `open`, with `contents`, then `actions` at its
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
        let parts = self.parts;
        let ids = parts.ids(ui);
        let focus =
            DialogFocus::begin(ui, ids.focus, open, parts.initial(ids.close), parts.return_focus);
        if !open {
            focus.end(ui, ids.focus, false, None);
            return DialogResponse {
                inner: None,
                close: false,
            };
        }
        let p = foundations::palette(ui);
        let modal = egui::Modal::new(ids.area)
            .backdrop_color(p.shadow)
            .frame(modal::surface(p))
            .show(ui.ctx(), |ui| {
                ui.set_width(modal::width(ui));
                dialog_scope(ui, parts.title, true, |ui| {
                    ui.spacing_mut().item_spacing.y = foundations::SPACE_3;
                    let closed = title_bar(ui, parts.title, parts.close_label, ids.close);
                    (closed, body(ui))
                })
            });
        // Read after the contents, so a control inside that takes Escape,
        // as an open popup does, keeps it from the dialog.
        let escaped = keys::pressed_alone(ui).contains(&Key::Escape);
        focus.end(ui, ids.focus, true, Some(modal.response.layer_id));
        let (closed, inner) = modal.inner;
        DialogResponse {
            inner: Some(inner),
            close: closed || escaped,
        }
    }
}

/// A dialog anchored to the trailing edge, the full height of the window,
/// for the details of one thing: Armature's `sheet` organism.
///
/// It has a [`Dialog`]'s title bar, contents and actions. The title bar
/// stays at the top while the contents scroll. The application owns whether
/// the sheet is open and closes it when [`DialogResponse::close`] is set.
///
/// A sheet is modal unless [`Sheet::modal`] says otherwise, and a modal
/// sheet behaves as a [`Dialog`]: it dims the page, takes the focus, keeps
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
/// use armature_egui::organisms::Sheet;
///
/// let mut selected = Some("Alder");
/// let shown = Sheet::new("tree", selected.unwrap_or("Tree"))
///     .modal(false)
///     .show(ui, selected.is_some(), |ui| ui.label("One of three trees."));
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

/// What a [`Dialog`] and a [`Sheet`] are made of.
#[derive(Clone, Copy)]
struct DialogParts<'a> {
    id_salt: IdSalt,
    title: &'a str,
    close_label: &'a str,
    initial_focus: Option<Id>,
    return_focus: Option<Id>,
}

/// The ids a dialog keeps: its area, its focus state and its Close button.
struct DialogIds {
    area: Id,
    focus: Id,
    close: Id,
}

impl<'a> DialogParts<'a> {
    fn new(id_salt: impl AsIdSalt, title: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            title,
            close_label: "Close",
            initial_focus: None,
            return_focus: None,
        }
    }

    fn ids(&self, ui: &Ui) -> DialogIds {
        let id = ui.make_persistent_id(self.id_salt);
        DialogIds {
            area: id.with("area"),
            focus: id.with("focus"),
            close: id.with("close"),
        }
    }

    /// The named widget, else the first one after the title bar's Close.
    fn initial(&self, close: Id) -> Initial {
        self.initial_focus.map_or(Initial::After(close), Initial::Widget)
    }
}

/// A dialog's contents with nothing after them.
fn contents_only<R>(shown: DialogResponse<(R, Option<()>)>) -> DialogResponse<R> {
    DialogResponse {
        inner: shown.inner.map(|(inner, _)| inner),
        close: shown.close,
    }
}

/// A dialog's contents with its actions after them.
fn with_actions<R, A>(shown: DialogResponse<(R, Option<A>)>) -> DialogResponse<(R, A)> {
    DialogResponse {
        inner: shown.inner.and_then(|(inner, acted)| acted.map(|acted| (inner, acted))),
        close: shown.close,
    }
}

/// The contents, then a panel space, then the actions at the trailing edge.
fn contents_then_actions<R, A>(
    ui: &mut Ui,
    contents: impl FnOnce(&mut Ui) -> R,
    actions: impl FnOnce(&mut Ui) -> A,
) -> (R, Option<A>) {
    let inner = contents(ui);
    foundations::gap(ui, foundations::SPACE_PANEL);
    (inner, Some(trailing_row(ui, actions)))
}

/// A scope exposed as a dialog named by `title`, modal or not.
fn dialog_scope<R>(ui: &mut Ui, title: &str, modal: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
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

/// A dialog's title bar: the level 2 title and a Close icon button at the
/// trailing end. Returns whether Close was activated.
fn title_bar(ui: &mut Ui, title: &str, close_label: &str, close_id: Id) -> bool {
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

/// A tab list with one panel: Armature's `tabs` organism, the WAI-ARIA
/// Tabs pattern with manual activation.
///
/// The application owns the selected tab: [`Tabs::show`] draws the tabs and
/// the selected tab's panel, and reports in [`TabsResponse::chosen`] a tab
/// the person selected with a click, Enter or Space. Only the selected tab's
/// panel is drawn, so a panel that costs work costs nothing until chosen.
///
/// The tab list is one Tab stop, on the selected tab. Left and Right (Up and
/// Down in a vertical list) move the focus to the previous or next tab and
/// wrap; Home and End go to the first and last. Moving the focus does not
/// select. Tab moves on into the panel, which takes the focus itself so the
/// keyboard reaches a panel without a control, and Shift+Tab from the panel
/// returns to the selected tab.
///
/// The tabs sit in a row above the panel on a line that spans the row;
/// [`Tabs::vertical`] stands them at the panel's leading edge instead.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::Tabs;
///
/// let mut selected = 0;
/// let shown = Tabs::new("record", "Example record", &["Overview", "Notes"], selected)
///     .show(ui, |ui, index| ui.label(["Refreshed 0 times.", "No notes yet."][index]));
/// if let Some(chosen) = shown.chosen {
///     selected = chosen;
/// }
/// # });
/// ```
#[must_use = "show the tabs with `Tabs::show`"]
pub struct Tabs<'a> {
    id_salt: IdSalt,
    label: &'a str,
    labels: &'a [&'a str],
    selected: usize,
    vertical: bool,
}

/// What [`Tabs`] reports in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabsResponse<R> {
    /// The tab the person selected this frame.
    pub chosen: Option<usize>,
    /// What the panel returned, unless there are no tabs.
    pub inner: Option<R>,
}

impl<'a> Tabs<'a> {
    /// A tab list named `label` with `tabs`, of which `selected` is the
    /// selected one. A `selected` past the end selects the last tab.
    pub fn new(
        id_salt: impl AsIdSalt,
        label: &'a str,
        tabs: &'a [&'a str],
        selected: usize,
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            labels: tabs,
            selected,
            vertical: false,
        }
    }

    /// Stand the tab list at the panel's leading edge.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Draw the tabs, then `panel` for the selected tab's index.
    pub fn show<R>(self, ui: &mut Ui, panel: impl FnOnce(&mut Ui, usize) -> R) -> TabsResponse<R> {
        let Some(last) = self.labels.len().checked_sub(1) else {
            return TabsResponse {
                chosen: None,
                inner: None,
            };
        };
        let id = ui.make_persistent_id(self.id_salt);
        let tab_id = |index: usize| id.with(("tab", index));
        let selected = self.selected.min(last);
        let focused = (0..=last).find(|index| ui.memory(|memory| memory.has_focus(tab_id(*index))));
        let stop = match focused.and_then(|index| tab_move(ui, index, last, self.vertical)) {
            Some(target) => {
                ui.memory_mut(|memory| memory.request_focus(tab_id(target)));
                target
            }
            None => focused.unwrap_or(selected),
        };
        let panel_scope = id.with(("panel", selected));
        let tab_list = TabList {
            label: self.label,
            panel: panel_scope,
            tabs: self.labels,
            selected,
            stop,
            vertical: self.vertical,
        };
        let p = foundations::palette(ui);
        let line = Stroke::new(foundations::BORDER_WIDTH, p.line);
        let shown = if self.vertical {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (chosen, rect) = tab_list.show(ui, tab_id);
                ui.painter().vline(rect.right(), rect.y_range(), line);
                ui.add_space(foundations::BORDER_WIDTH + foundations::SPACE_4);
                (
                    chosen,
                    tab_panel(ui, p, panel_scope, tab_id(selected), |ui| panel(ui, selected)),
                )
            })
        } else {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let width = ui.available_width();
                let (chosen, rect) = tab_list.show(ui, tab_id);
                let row = egui::Rangef::new(rect.left(), rect.left() + width);
                ui.painter().hline(row, rect.bottom(), line);
                ui.add_space(foundations::BORDER_WIDTH + foundations::SPACE_4);
                (
                    chosen,
                    tab_panel(ui, p, panel_scope, tab_id(selected), |ui| panel(ui, selected)),
                )
            })
        };
        let (chosen, inner) = shown.inner;
        TabsResponse {
            chosen,
            inner: Some(inner),
        }
    }
}

/// The tabs of a [`Tabs`] as it draws them in a frame.
struct TabList<'a> {
    label: &'a str,
    /// The selected tab's panel, which that tab controls.
    panel: Id,
    tabs: &'a [&'a str],
    selected: usize,
    /// The tab Tab reaches: the focused tab, else the selected one.
    stop: usize,
    vertical: bool,
}

impl TabList<'_> {
    /// Draw the tab list. Returns the tab chosen this frame and the list's
    /// rectangle.
    fn show(&self, ui: &mut Ui, tab_id: impl Fn(usize) -> Id) -> (Option<usize>, Rect) {
        let orientation = if self.vertical {
            accesskit::Orientation::Vertical
        } else {
            accesskit::Orientation::Horizontal
        };
        let width = self
            .tabs
            .iter()
            .map(|words| atoms::Tab::new(words).natural_width(ui))
            .fold(0.0, f32::max);
        let list = egui::UiBuilder::new()
            .accessibility_role(Role::TabList)
            .accessibility_label(self.label)
            .layout(if self.vertical {
                Layout::top_down(Align::Min)
            } else {
                Layout::left_to_right(Align::Min).with_main_wrap(true)
            });
        let shown = ui.scope_with_bounds(list, |ui| {
            ui.ctx()
                .accesskit_node_builder(ui.unique_id(), |node| node.set_orientation(orientation));
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let mut chosen = None;
            for (index, words) in self.tabs.iter().enumerate() {
                let mut tab = atoms::Tab::new(words)
                    .selected(index == self.selected)
                    .tab_stop(index == self.stop)
                    .id(tab_id(index));
                if self.vertical {
                    tab = tab.vertical().width(width);
                }
                if ui.add(tab).clicked() {
                    chosen = Some(index);
                }
                if index == self.selected {
                    let panel = self.panel.accesskit_id();
                    ui.ctx()
                        .accesskit_node_builder(tab_id(index), |node| node.push_controlled(panel));
                }
            }
            chosen
        });
        (shown.inner, shown.response.rect)
    }
}

/// The tab the arrow keys, Home or End move the focus to from the focused
/// tab `index`. Holds egui's own arrow movement while the focus is on a tab.
fn tab_move(ui: &Ui, index: usize, last: usize, vertical: bool) -> Option<usize> {
    let (previous, next) = if vertical {
        (Key::ArrowUp, Key::ArrowDown)
    } else {
        (Key::ArrowLeft, Key::ArrowRight)
    };
    let mut target = None;
    for key in keys::pressed_alone(ui) {
        let from = target.unwrap_or(index);
        let to = match key {
            _ if key == next => Some(if from == last { 0 } else { from + 1 }),
            _ if key == previous => Some(if from == 0 { last } else { from - 1 }),
            Key::Home => Some(0),
            Key::End => Some(last),
            _ => None,
        };
        if matches!(key, Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight) {
            keys::hold_focus(ui);
        }
        target = to.or(target);
    }
    target
}

/// The tab panel `id`, named by its tab `tab`, which takes the focus itself.
fn tab_panel<R>(ui: &mut Ui, p: Palette, id: Id, tab: Id, add: impl FnOnce(&mut Ui) -> R) -> R {
    let panel = egui::UiBuilder::new()
        .scope_id(id)
        .accessibility_role(Role::TabPanel)
        .sense(Sense::focusable_noninteractive())
        .layout(Layout::top_down(Align::Min));
    let shown = ui.scope_with_bounds(panel, |ui| {
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.push_labelled_by(tab.accesskit_id());
        });
        add(ui)
    });
    if shown.response.has_focus() {
        atoms::focus_outline(ui, shown.response.rect, 0.0, p.focus);
    }
    shown.inner
}

/// The kind of a toast in a [`ToastGroup`], which sets its tone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToastKind {
    /// Something failed. It stays until a person dismisses it.
    Error,
    /// Something needs attention.
    Warning,
    /// Something finished as intended.
    Success,
    /// Information, in the neutral tone.
    Info,
}

impl ToastKind {
    /// Every kind, in the order the stack shows them from the top.
    const ALL: [Self; 4] = [Self::Error, Self::Warning, Self::Success, Self::Info];

    fn tone(self) -> atoms::Tone {
        match self {
            Self::Error => atoms::Tone::Error,
            Self::Warning => atoms::Tone::Warning,
            Self::Success => atoms::Tone::Success,
            Self::Info => atoms::Tone::Neutral,
        }
    }

    /// Whether the toast dismisses itself when its time runs out.
    fn times_out(self) -> bool {
        self != Self::Error
    }
}

/// A stack of toasts at the top trailing corner of the window: Armature's
/// `toast_group` organism.
///
/// The application owns the messages: at most one of each kind, set with
/// [`ToastGroup::message`], and whether it is disconnected from its server,
/// with [`ToastGroup::disconnected`]. [`ToastGroup::show`] returns the kind
/// to clear when a person dismisses a toast or its time runs out. A new
/// message of a kind replaces the one showing and restarts its time.
///
/// A toast never takes the focus. Each has a "Dismiss" icon button, a Tab
/// stop where the application draws the group; when a person dismisses a
/// toast from that button, the focus returns to where it was before it
/// entered the stack. An error toast stays until dismissed. Any other toast
/// dismisses itself after 8 seconds of egui's input time, pausing while the
/// pointer is over it or the focus is in it. The connection toast, "Connection
/// lost" and "Reconnecting…", shows while disconnected and has no button.
///
/// Errors and the connection toast are in an assertive alert region, the
/// others in a polite status region. Both regions are always present, so a
/// new toast is announced. Draw one group, once per frame.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{ToastGroup, ToastKind};
///
/// let mut saved = Some("Saved.");
/// if let Some(kind) = ToastGroup::new("toasts").message(ToastKind::Success, saved).show(ui) {
///     assert_eq!(kind, ToastKind::Success);
///     saved = None;
/// }
/// # });
/// ```
#[must_use = "show the toasts with `ToastGroup::show`"]
pub struct ToastGroup<'a> {
    id_salt: IdSalt,
    messages: [Option<&'a str>; 4],
    disconnected: bool,
    dismiss_label: &'a str,
    connection_title: &'a str,
    connection_label: &'a str,
}

/// How long a toast other than an error shows, in seconds.
const TOAST_SECONDS: f64 = 8.0;

/// The time left on one toast, and the message it was started for.
#[derive(Clone, Debug)]
struct ToastTimer {
    message: String,
    left: f64,
    /// egui's input time when the time left was last counted.
    counted: f64,
}

impl<'a> ToastGroup<'a> {
    /// An empty group.
    pub fn new(id_salt: impl AsIdSalt) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            messages: [None; 4],
            disconnected: false,
            dismiss_label: "Dismiss",
            connection_title: "Connection lost",
            connection_label: "Reconnecting…",
        }
    }

    /// The message of `kind` to show, or `None` for no toast of that kind.
    pub fn message(mut self, kind: ToastKind, message: Option<&'a str>) -> Self {
        self.messages[kind as usize] = message;
        self
    }

    /// Show the connection toast while the application is disconnected.
    pub fn disconnected(mut self, disconnected: bool) -> Self {
        self.disconnected = disconnected;
        self
    }

    /// The dismiss buttons' name, in place of "Dismiss".
    pub fn dismiss_label(mut self, words: &'a str) -> Self {
        self.dismiss_label = words;
        self
    }

    /// The connection toast's title and words, in place of "Connection lost"
    /// and "Reconnecting…".
    pub fn connection_words(mut self, title: &'a str, label: &'a str) -> Self {
        self.connection_title = title;
        self.connection_label = label;
        self
    }

    /// Draw the stack. Returns the kind to clear, if a toast was dismissed or
    /// ran out of time this frame.
    pub fn show(self, ui: &mut Ui) -> Option<ToastKind> {
        let id = ui.make_persistent_id(self.id_salt);
        let before_id = id.with("before");
        let p = foundations::palette(ui);
        let room = ui.ctx().content_rect();
        let narrow = room.width() < NARROW_WIDTH;
        let width = if narrow {
            room.width() - foundations::SPACE_4 * 2.0
        } else {
            (foundations::SEARCH_WIDTH * 1.5).min(room.width() - foundations::SPACE_SHELL * 2.0)
        };
        let corner = if narrow {
            foundations::SPACE_4
        } else {
            foundations::SPACE_SHELL
        };
        let focused = ui.memory(egui::Memory::focused);
        let button_id = |kind: ToastKind| id.with(("dismiss", kind));
        let in_stack = ToastKind::ALL.into_iter().any(|kind| focused == Some(button_id(kind)));
        if !in_stack && let Some(outside) = focused {
            ui.data_mut(|data| data.insert_temp(before_id, outside));
        }
        let mut dismissed = None;
        egui::Area::new(id.with("stack"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-corner, corner))
            .show(ui.ctx(), |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = foundations::SPACE_2;
                let alerts = egui::UiBuilder::new().accessibility_role(Role::Alert);
                let connection =
                    self.disconnected.then_some([self.connection_title, self.connection_label]);
                let alert_words = connection
                    .into_iter()
                    .flatten()
                    .chain(self.messages[ToastKind::Error as usize]);
                ui.scope_with_bounds(alerts, |ui| {
                    live(ui, accesskit::Live::Assertive, alert_words);
                    if self.disconnected {
                        toast_frame(ui, p, |ui| {
                            crate::molecules::notice(
                                ui,
                                atoms::Tone::Warning,
                                Some(self.connection_title),
                                |ui| ui.label(self.connection_label),
                            );
                        });
                    }
                    dismissed = dismissed.or(self.toast(ui, id, ToastKind::Error, &button_id));
                });
                let statuses = egui::UiBuilder::new().accessibility_role(Role::Status);
                let status_words = [ToastKind::Warning, ToastKind::Success, ToastKind::Info]
                    .into_iter()
                    .filter_map(|kind| self.messages[kind as usize]);
                ui.scope_with_bounds(statuses, |ui| {
                    live(ui, accesskit::Live::Polite, status_words);
                    for kind in [ToastKind::Warning, ToastKind::Success, ToastKind::Info] {
                        dismissed = dismissed.or(self.toast(ui, id, kind, &button_id));
                    }
                });
            });
        if let Some(kind) = dismissed
            && focused == Some(button_id(kind))
            && let Some(before) = ui.data(|data| data.get_temp::<Id>(before_id))
        {
            ui.memory_mut(|memory| memory.request_focus(before));
        }
        dismissed
    }

    /// One toast of `kind`, if it has a message. Returns `kind` when the
    /// person dismisses it or its time runs out.
    fn toast(
        &self,
        ui: &mut Ui,
        id: Id,
        kind: ToastKind,
        button_id: &dyn Fn(ToastKind) -> Id,
    ) -> Option<ToastKind> {
        let timer_id = id.with(("timer", kind));
        let Some(message) = self.messages[kind as usize] else {
            ui.data_mut(|data| data.remove::<ToastTimer>(timer_id));
            return None;
        };
        let p = foundations::palette(ui);
        let button = button_id(kind);
        let (response, clicked) = toast_frame(ui, p, |ui| {
            ui.horizontal_top(|ui| {
                let words = ui.available_width()
                    - foundations::compact_control(ui)
                    - ui.spacing().item_spacing.x;
                ui.allocate_ui(egui::vec2(words, 0.0), |ui| {
                    crate::molecules::notice(ui, kind.tone(), None, |ui| ui.label(message));
                });
                let dismiss = atoms::Button::new(self.dismiss_label)
                    .variant(atoms::ButtonVariant::Secondary)
                    .icon(Icon::X)
                    .icon_only()
                    .id(button);
                ui.add(dismiss).clicked()
            })
            .inner
        });
        if clicked {
            return Some(kind);
        }
        if !kind.times_out() {
            return None;
        }
        let now = ui.input(|input| input.time);
        let paused = response.contains_pointer() || ui.memory(|memory| memory.has_focus(button));
        let mut timer = ui
            .data(|data| data.get_temp::<ToastTimer>(timer_id))
            .filter(|timer| timer.message == message)
            .unwrap_or(ToastTimer {
                message: message.to_owned(),
                left: TOAST_SECONDS,
                counted: now,
            });
        if !paused {
            timer.left -= now - timer.counted;
        }
        timer.counted = now;
        if timer.left <= 0.0 {
            ui.data_mut(|data| data.remove::<ToastTimer>(timer_id));
            return Some(kind);
        }
        let wait = std::time::Duration::from_secs_f64(timer.left);
        ui.ctx().request_repaint_after(wait);
        ui.data_mut(|data| data.insert_temp(timer_id, timer));
        None
    }
}

/// Below this window width the toast stack spans the width.
const NARROW_WIDTH: f32 = 640.0;

/// Mark the region `ui` builds as a live region of `politeness`, named by
/// the `words` it shows, because AccessKit's platform adapters announce a
/// live region's name rather than the text inside it.
fn live<'w>(ui: &Ui, politeness: accesskit::Live, words: impl Iterator<Item = &'w str>) {
    let words = words.collect::<Vec<_>>().join(" ");
    ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
        node.set_live(politeness);
        if !words.is_empty() {
            node.set_label(words);
        }
    });
}

/// A toast's surface: paper, a line border and a shadow.
fn toast_frame<R>(ui: &mut Ui, p: Palette, contents: impl FnOnce(&mut Ui) -> R) -> (Response, R) {
    let shown = egui::Frame::new()
        .fill(p.paper)
        .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
        .corner_radius(foundations::RADIUS_PANEL)
        .inner_margin(foundations::margin(foundations::SPACE_2))
        .shadow(egui::Shadow {
            offset: [0, foundations::margin(foundations::SPACE_1)],
            blur: 12,
            spread: 0,
            color: p.shadow,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            contents(ui)
        });
    (shown.response, shown.inner)
}

/// A named region on the paper surface: a level 2 heading with `actions`
/// at its trailing edge, then `contents`.
///
/// Assistive technology meets a region named by the heading. Put loading,
/// empty, invalid and failed states in the contents as words, with a
/// [`crate::molecules::notice`] or an [`atoms::status`]. Returns what
/// `actions` and `contents` return.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::atoms::{self, ButtonVariant};
/// use armature_egui::organisms::panel;
///
/// let (refresh, ()) = panel(
///     ui,
///     "Usage",
///     |ui| atoms::button(ui, "Refresh", ButtonVariant::Secondary).clicked(),
///     |ui| {
///         ui.label("Nothing used yet.");
///     },
/// );
/// # });
/// ```
pub fn panel<A, R>(
    ui: &mut Ui,
    heading: &str,
    actions: impl FnOnce(&mut Ui) -> A,
    contents: impl FnOnce(&mut Ui) -> R,
) -> (A, R) {
    let p = foundations::palette(ui);
    let region = egui::UiBuilder::new()
        .accessibility_role(Role::Region)
        .accessibility_label(heading);
    ui.scope_with_bounds(region, |ui| {
        egui::Frame::new()
            .fill(p.paper)
            .stroke(Stroke::new(foundations::BORDER_WIDTH, p.line))
            .corner_radius(foundations::RADIUS_PANEL)
            .inner_margin(foundations::margin(foundations::SPACE_PANEL_CONTENT))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // The row is as tall as its tallest item, never egui's
                // minimum interaction height. Items centre in the height of
                // the tallest item last frame.
                let row = ui.unique_id().with("heading-row");
                let last = ui.data(|data| data.get_temp::<f32>(row)).unwrap_or_default();
                let interact = ui.spacing().interact_size.y;
                ui.spacing_mut().interact_size.y = last;
                let shown = ui.horizontal(|ui| {
                    ui.spacing_mut().interact_size.y = interact;
                    let title = ui.add(
                        egui::Label::new(
                            RichText::new(heading)
                                .font(foundations::emphasis(ui, foundations::TEXT_HEADING))
                                .line_height(Some(
                                    foundations::TEXT_HEADING * foundations::LINE_HEIGHT,
                                ))
                                .color(p.ink),
                        )
                        .wrap(),
                    );
                    crate::molecules::expose_heading(ui, &title, heading, 2);
                    let acted = ui.with_layout(Layout::right_to_left(Align::Center), actions);
                    (acted.inner, title.rect.height().max(acted.response.rect.height()))
                });
                ui.spacing_mut().interact_size.y = interact;
                let (acted, height) = shown.inner;
                if (height - last).abs() > f32::EPSILON {
                    ui.data_mut(|data| data.insert_temp(row, height));
                    ui.ctx().request_discard("panel heading row height changed");
                }
                foundations::gap(ui, foundations::SPACE_4);
                (acted, contents(ui))
            })
            .inner
    })
    .inner
}

/// One column of a [`DataTable`]: Armature's `col` slot attributes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "pass the column to a `DataTable`"]
pub struct Column<'a> {
    label: &'a str,
    numeric: bool,
    sort_key: Option<&'a str>,
    row_label: bool,
}

impl<'a> Column<'a> {
    /// A column headed `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            numeric: false,
            sort_key: None,
            row_label: false,
        }
    }

    /// Align the column's heading and cells to the trailing edge, for numbers,
    /// and set the cells' text in [`foundations::tabular`] figures.
    pub fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    /// Make the heading a sort button that asks to sort by `key`.
    pub fn sort_key(mut self, key: &'a str) -> Self {
        self.sort_key = Some(key);
        self
    }

    /// Mark the column that names each row. In a selectable table its cells
    /// are emphasised, each holds a button named by its words, which the grid
    /// focuses in place of the cell and which selects the row, and Tab lands
    /// on it in the selected row.
    pub fn row_label(mut self) -> Self {
        self.row_label = true;
        self
    }
}

/// The order of a sorted column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortDirection {
    /// Smallest first.
    #[default]
    Ascending,
    /// Largest first.
    Descending,
}

/// How much room a [`DataTable`]'s cells take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    /// Rows at least 44 points tall, with 12 points above and below the text.
    #[default]
    Default,
    /// Rows at least 34 points tall, with 6 points above and below the text.
    Compact,
}

/// What the person asked a [`DataTable`] to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataTableIntent<K> {
    /// Sort by the column with this sort key. The application decides the
    /// direction, usually the opposite of the current one.
    Sort(String),
    /// Select the row with this key.
    Selected(K),
}

/// A sort button's name as a function of the column label.
pub(crate) type SortLabel<'a> = Box<dyn Fn(&str) -> String + 'a>;

/// Content drawn in place of an empty table's words.
type EmptyContent<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// A table of records with sortable headings and selectable rows: Armature's
/// `data_table`.
///
/// The application owns the rows, their order and the selection. Each frame
/// it passes them in, and [`DataTable::show`] returns what the person asked
/// for. A cell closure draws each cell's content; draw text with
/// [`cell_text`] and a muted second line with [`cell_detail`].
///
/// A table with a sortable column or selectable rows is a grid, and one Tab
/// stop. Tab lands on the cell focused last, else a cell in the selected row,
/// else the first data cell. The arrow keys move one cell, Up and Down by row
/// and Left and Right by column, without wrapping. Home and End go to the
/// first and last cell in the row; Ctrl+Home and Ctrl+End to the first cell
/// in the grid (in the header row) and the last. The header row is part of
/// the grid: Enter or Space on a sort heading returns
/// [`DataTableIntent::Sort`], and the focus stays on the heading. In a
/// selectable table, moving to another body row with Up, Down, Ctrl+Home or
/// Ctrl+End selects it; Left, Right, Home, End and the header row leave the
/// selection alone, and Enter, Space or a click selects. A cell whose only
/// content is one control takes the focus on the control itself, as the
/// row-label cell's button does in a selectable table. The focused
/// cell scrolls into view and keeps the focus across redraws.
///
/// A table with neither is a plain table, with no keyboard behaviour of its
/// own.
///
/// The headings stay in view at the top of the table's scroll region while
/// the rows scroll beneath them, and the rows take no pointer input there.
/// While the focus is in the table the headings scroll with the rows, so
/// they never cover the focused cell.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{Column, DataTable, DataTableIntent, cell_text};
///
/// let trees = [(1, "Alder", 12), (2, "Birch", 30)];
/// let mut selected = None;
/// let columns = [Column::new("Name").row_label().sort_key("name"), Column::new("Age").numeric()];
/// let keys: Vec<_> = trees.iter().map(|(key, ..)| *key).collect();
/// let intent = DataTable::new("trees", "Trees", &columns).selectable().show(
///     ui,
///     &keys,
///     selected.as_ref(),
///     |ui, key, column| {
///         let (_, name, age) = trees.iter().find(|(k, ..)| k == key).unwrap();
///         match column {
///             0 => cell_text(ui, name),
///             _ => cell_text(ui, &age.to_string()),
///         }
///     },
/// );
/// if let Some(DataTableIntent::Selected(key)) = intent {
///     selected = Some(key);
/// }
/// # });
/// ```
#[must_use = "draw the table with `show`"]
pub struct DataTable<'a> {
    id_salt: IdSalt,
    caption: &'a str,
    columns: &'a [Column<'a>],
    caption_hidden: bool,
    striped: bool,
    density: Density,
    sort: Option<(&'a str, SortDirection)>,
    sort_label: SortLabel<'a>,
    empty_label: &'a str,
    empty: Option<EmptyContent<'a>>,
    selectable: bool,
}

impl<'a> DataTable<'a> {
    /// A table named by `caption`, with these columns.
    pub fn new(id_salt: impl AsIdSalt, caption: &'a str, columns: &'a [Column<'a>]) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            caption,
            columns,
            caption_hidden: false,
            striped: true,
            density: Density::Default,
            sort: None,
            sort_label: Box::new(|label| format!("Sort by {label}")),
            empty_label: "No records to display.",
            empty: None,
            selectable: false,
        }
    }

    /// Name the table with its caption without drawing it.
    pub fn caption_hidden(mut self) -> Self {
        self.caption_hidden = true;
        self
    }

    /// Whether every second row takes the `stripe` surface. Default `true`.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// The room the cells take. Default [`Density::Default`].
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// The rows are sorted by the column with this sort key, in this order.
    pub fn sort(mut self, key: &'a str, direction: SortDirection) -> Self {
        self.sort = Some((key, direction));
        self
    }

    /// A sort button's name, as a function of the column label, so a
    /// translation controls the word order. Default "Sort by Name".
    pub fn sort_label(mut self, label: impl Fn(&str) -> String + 'a) -> Self {
        self.sort_label = Box::new(label);
        self
    }

    /// The words shown when there are no rows. Default "No records to
    /// display.".
    pub fn empty_label(mut self, label: &'a str) -> Self {
        self.empty_label = label;
        self
    }

    /// Draw this in place of the empty words when there are no rows, such as
    /// an [`crate::molecules::empty_state`].
    pub fn empty(mut self, empty: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.empty = Some(Box::new(empty));
        self
    }

    /// Let the person select a row.
    pub fn selectable(mut self) -> Self {
        self.selectable = true;
        self
    }

    /// Draw the table for `rows`, keyed by the application, with the
    /// `selected` row. `cell` draws the content of one cell, given the row
    /// and the column index. When the cell's only content is one control,
    /// return that control's response so the grid can focus it; otherwise
    /// return `None`.
    pub fn show<K: Clone + PartialEq + AsIdSalt>(
        self,
        ui: &mut Ui,
        rows: &[K],
        selected: Option<&K>,
        mut cell: impl FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> Option<DataTableIntent<K>> {
        let p = foundations::palette(ui);
        ui.push_id(self.id_salt, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if !self.caption_hidden && !rows.is_empty() {
                egui::Frame::new().inner_margin(foundations::margin(foundations::SPACE_3)).show(
                    ui,
                    |ui| {
                        ui.label(
                            RichText::new(self.caption)
                                .font(foundations::emphasis(ui, foundations::TEXT_BASE)),
                        );
                    },
                );
            }
            let inset = foundations::FOCUS_WIDTH + foundations::FOCUS_OFFSET;
            let width = ui.available_width();
            egui::Frame::new()
                .inner_margin(foundations::margin(inset))
                .show(ui, |ui| {
                    ui.set_width(width - inset * 2.0);
                    if rows.is_empty() {
                        self.draw_empty(ui, p);
                        return None;
                    }
                    if self.is_grid() {
                        return egui::ScrollArea::both()
                            .id_salt("cells")
                            .max_height(foundations::CONTROL_HEIGHT * 12.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| self.grid(ui, rows, selected, false, &mut cell))
                            .inner;
                    }
                    self.scroll_region(ui, p, |ui, focused| {
                        self.grid(ui, rows, selected, focused, &mut cell)
                    })
                })
                .inner
        })
        .inner
    }

    /// A table with a sortable column or selectable rows is a grid.
    fn is_grid(&self) -> bool {
        self.selectable || self.columns.iter().any(|column| column.sort_key.is_some())
    }

    /// A plain table's scroll region: one Tab stop, named by the caption,
    /// whose arrow keys scroll it, as a browser scrolls Armature's focusable
    /// table region. `draw` learns whether the region has the focus.
    fn scroll_region<R>(
        &self,
        ui: &mut Ui,
        p: Palette,
        draw: impl FnOnce(&mut Ui, bool) -> R,
    ) -> R {
        const STEP: f32 = 40.0;
        let id = ui.make_persistent_id("region");
        let rect_id = id.with("rect");
        let last = ui.data(|data| data.get_temp::<Rect>(rect_id)).unwrap_or(Rect::NOTHING);
        let region = ui.interact(last, id, Sense::focusable_noninteractive());
        region.widget_info(|| egui::WidgetInfo::labeled(Role::ScrollView, true, self.caption));
        let mut delta = Vec2::ZERO;
        if region.has_focus() {
            for key in keys::pressed_alone(ui) {
                let step = match key {
                    Key::ArrowUp => egui::vec2(0.0, STEP),
                    Key::ArrowDown => egui::vec2(0.0, -STEP),
                    Key::ArrowLeft => egui::vec2(STEP, 0.0),
                    Key::ArrowRight => egui::vec2(-STEP, 0.0),
                    _ => continue,
                };
                keys::hold_focus(ui);
                delta += step;
            }
        }
        let shown = egui::ScrollArea::both()
            .id_salt("cells")
            .max_height(foundations::CONTROL_HEIGHT * 12.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                if delta != Vec2::ZERO {
                    ui.scroll_with_delta(delta);
                }
                draw(ui, region.has_focus())
            });
        let rect = shown.inner_rect;
        if rect != last {
            ui.data_mut(|data| data.insert_temp(rect_id, rect));
        }
        if region.has_focus() {
            ui.painter().rect_stroke(
                rect.expand(foundations::FOCUS_OFFSET + foundations::FOCUS_WIDTH),
                foundations::RADIUS_BASE,
                Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                egui::StrokeKind::Inside,
            );
        }
        shown.inner
    }

    fn draw_empty(self, ui: &mut Ui, p: Palette) {
        if let Some(empty) = self.empty {
            empty(ui);
            return;
        }
        ui.add_space(foundations::SPACE_3);
        ui.add(egui::Label::new(
            RichText::new(self.empty_label)
                .size(foundations::TEXT_BASE)
                .color(p.ink)
                .line_height(Some(foundations::TEXT_BASE * foundations::LINE_HEIGHT)),
        ));
        ui.add_space(foundations::SPACE_3);
    }

    fn grid<K: Clone + PartialEq + AsIdSalt>(
        &self,
        ui: &mut Ui,
        rows: &[K],
        selected: Option<&K>,
        region_focused: bool,
        cell: &mut dyn FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> Option<DataTableIntent<K>> {
        let base = ui.make_persistent_id("grid");
        let row_ids: Vec<Id> = rows.iter().map(|row| base.with(("row", row))).collect();
        let ids = GridIds {
            base,
            rows: row_ids,
            controls: ui.data(|data| data.get_temp(base.with("controls"))).unwrap_or_default(),
            columns: self.columns,
        };
        let grid = self.is_grid();
        let last = Pos {
            row: rows.len(),
            col: self.columns.len().saturating_sub(1),
        };
        let selected_row = selected.and_then(|key| rows.iter().position(|row| row == key));
        let mut focus = if grid {
            GridFocus::read(ui, &ids, last, self.entry(selected_row))
        } else {
            GridFocus::default()
        };
        focus.within = region_focused
            || focus.current().is_some()
            || ui.memory(|memory| ids.controls.iter().any(|(.., id)| memory.has_focus(*id)));
        let mut intent = None;
        if let Some(to) = focus.moved {
            let from = focus.focused.map_or(0, |at| at.row);
            if self.selectable && to.row > 0 && to.row != from && focus.selects {
                intent = Some(DataTableIntent::Selected(rows[to.row - 1].clone()));
            }
        }

        let role = if grid { Role::Grid } else { Role::Table };
        let table = egui::UiBuilder::new()
            .accessibility_role(role)
            .accessibility_label(self.caption);
        let drawn = ui.scope_with_bounds(table, |ui| {
            let node = ui.unique_id();
            ui.ctx().accesskit_node_builder(node, |node| {
                node.set_row_count(rows.len() + 1);
                node.set_column_count(self.columns.len());
            });
            self.cells(ui, &ids, rows, selected_row, &mut focus, cell)
        });
        if let Some(clicked) = drawn.inner {
            intent = Some(match clicked {
                Clicked::Sort(key) => DataTableIntent::Sort(key.to_owned()),
                Clicked::Row(row) => DataTableIntent::Selected(rows[row].clone()),
            });
        }
        if grid {
            focus.write(ui, &ids);
        }
        intent
    }

    /// Where Tab enters the grid when no cell in it was focused before: a
    /// cell in the selected row, else the first data cell.
    fn entry(&self, selected_row: Option<usize>) -> Pos {
        let label = self.columns.iter().position(|column| column.row_label).unwrap_or(0);
        match selected_row {
            Some(row) => Pos {
                row: row + 1,
                col: label,
            },
            None => Pos { row: 1, col: 0 },
        }
    }

    fn cells<K: AsIdSalt>(
        &self,
        ui: &mut Ui,
        ids: &GridIds<'_>,
        rows: &[K],
        selected_row: Option<usize>,
        focus: &mut GridFocus,
        cell: &mut dyn FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> Option<Clicked<'a>> {
        let p = foundations::palette(ui);
        let sizes_id = ids.base.with("sizes");
        let stored: Vec<Vec2> = ui.data(|data| data.get_temp(sizes_id)).unwrap_or_default();
        let count = (rows.len() + 1) * self.columns.len();
        let sizes = if stored.len() == count {
            stored
        } else {
            vec![Vec2::ZERO; count]
        };
        let geometry = self.geometry(&sizes, rows.len(), ui.available_width());
        let (rect, _) = ui.allocate_exact_size(geometry.size(), Sense::hover());
        let mut measured = vec![Vec2::ZERO; count];
        let mut controls = Vec::new();
        let mut clicked = None;
        let heading_rect = geometry.row_rect(rect, 0);
        let lift = sticky_lift(ui, rect, heading_rect.height(), focus.within);
        // While the headings stay in view, the body rows draw and take
        // pointer input only below them.
        let mut body_clip = ui.clip_rect();
        body_clip.min.y = body_clip.min.y.max(heading_rect.bottom() + lift);
        for row in 0..=rows.len() {
            let (row_rect, clip) = if row == 0 {
                (heading_rect.translate(egui::vec2(0.0, lift)), ui.clip_rect())
            } else {
                (geometry.row_rect(rect, row), body_clip)
            };
            let painter = ui.painter().with_clip_rect(clip);
            if clip.intersects(row_rect) || focus.involves(row) {
                self.paint_row(&painter, row_rect, row, selected_row, focus, ui, p);
            }
            let builder = egui::UiBuilder::new()
                .id_salt(("row", row))
                .max_rect(row_rect)
                .accessibility_role(Role::Row);
            // The cells take no room in the row's `Ui`, so the row's bounds
            // are its rectangle rather than the room its scope used.
            ui.scope_builder(builder, |ui| {
                ui.set_clip_rect(clip);
                let node = ui.unique_id();
                ui.ctx().accesskit_node_builder(node, |node| {
                    node.set_bounds(crate::a11y::bounds(row_rect));
                    node.set_row_index(row);
                    if self.selectable && row > 0 {
                        node.set_selected(selected_row == Some(row - 1));
                    }
                });
                for col in 0..self.columns.len() {
                    let pos = Pos { row, col };
                    let cell_rect = geometry.cell_rect(rect, pos);
                    let cell_rect = if row == 0 {
                        cell_rect.translate(egui::vec2(0.0, lift))
                    } else {
                        cell_rect
                    };
                    let index = row * self.columns.len() + col;
                    let size = sizes[index];
                    let drawn = if row == 0 {
                        self.heading(ui, ids, pos, cell_rect, size, focus, p)
                    } else {
                        self.body_cell(ui, ids, &rows[row - 1], pos, cell_rect, size, focus, cell)
                    };
                    measured[index] = drawn.size;
                    if let Some(control) = drawn.control {
                        controls.push((ids.row_key(row), col, control));
                    }
                    if drawn.clicked.is_some() {
                        clicked = drawn.clicked;
                    }
                }
            });
            // A selectable row with the focus in it draws Armature's focus
            // ring inside its edges, over the selection cue.
            if self.selectable && row > 0 && focus.involves(row) {
                painter.rect_stroke(
                    row_rect,
                    0.0,
                    Stroke::new(foundations::FOCUS_WIDTH, p.focus),
                    egui::StrokeKind::Inside,
                );
            }
        }
        let changed =
            measured.iter().zip(&sizes).any(|(now, before)| (*now - *before).length() > 0.5);
        if changed {
            ui.data_mut(|data| data.insert_temp(sizes_id, measured));
            ui.ctx().request_discard("table cells measured");
        }
        ui.data_mut(|data| data.insert_temp(ids.base.with("controls"), controls));
        clicked
    }

    /// Paint a row's surface, selection cue and bottom border.
    #[allow(clippy::too_many_arguments)]
    fn paint_row(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        row: usize,
        selected_row: Option<usize>,
        focus: &GridFocus,
        ui: &Ui,
        p: Palette,
    ) {
        let fill = if row == 0 {
            Some(p.canvas)
        } else if selected_row == Some(row - 1) {
            Some(p.selected)
        } else if ui.rect_contains_pointer(rect) || focus.current().is_some_and(|at| at.row == row)
        {
            Some(p.hover)
        } else if self.striped && row.is_multiple_of(2) {
            Some(p.stripe)
        } else {
            None
        };
        if let Some(fill) = fill {
            painter.rect_filled(rect, 0.0, fill);
        }
        if row > 0 && selected_row == Some(row - 1) {
            let cue = Rect::from_min_size(
                rect.min,
                egui::vec2(foundations::CUE_WIDTH, rect.height() - foundations::BORDER_WIDTH),
            );
            painter.rect_filled(cue, 0.0, p.accent);
        }
        painter.line_segment(
            [
                rect.left_bottom() - egui::vec2(0.0, foundations::BORDER_WIDTH / 2.0),
                rect.right_bottom() - egui::vec2(0.0, foundations::BORDER_WIDTH / 2.0),
            ],
            Stroke::new(foundations::BORDER_WIDTH, p.line),
        );
    }

    /// A column heading: its words, or a sort button when the column sorts.
    #[allow(clippy::too_many_arguments)]
    fn heading(
        &self,
        ui: &mut Ui,
        ids: &GridIds<'_>,
        pos: Pos,
        rect: Rect,
        size: Vec2,
        focus: &mut GridFocus,
        p: Palette,
    ) -> Drawn<'a> {
        let column = self.columns[pos.col];
        let cell_id = ids.cell(pos);
        let sorted = self
            .sort
            .filter(|(key, _)| column.sort_key == Some(*key))
            .map(|(_, direction)| direction);
        // The cell is a widget of its row before its node is written, so the
        // node is the row's child; a node written first would hang from the
        // root of the tree. egui gives only a focusable widget its bounds, so
        // the node takes the cell's rectangle here.
        let focusable = focus.grid && column.sort_key.is_none();
        let sense = if focusable {
            focus.sense(pos)
        } else {
            Sense::hover()
        };
        let cell_response = ui.interact(rect, cell_id, sense);
        ui.ctx().accesskit_node_builder(cell_id, |node| {
            node.set_bounds(crate::a11y::bounds(rect));
            node.set_role(Role::ColumnHeader);
            node.set_label(column.label);
            node.set_column_index(pos.col);
            node.set_row_index(0);
            if let Some(direction) = sorted {
                node.set_sort_direction(match direction {
                    SortDirection::Ascending => accesskit::SortDirection::Ascending,
                    SortDirection::Descending => accesskit::SortDirection::Descending,
                });
            }
        });
        let font = foundations::emphasis(ui, foundations::TEXT_MICRO);
        let pad = egui::vec2(foundations::SPACE_4, foundations::SPACE_DETAIL);
        let strip = place(rect, pad, size);
        let Some(key) = column.sort_key else {
            if focusable {
                focus.track(&cell_response, pos);
                ring_inside(ui, &cell_response, rect, p);
            }
            let words = ui.painter().layout_no_wrap(column.label.to_owned(), font, p.muted);
            let line = foundations::TEXT_MICRO * foundations::LINE_HEIGHT;
            let size = egui::vec2(words.size().x, line);
            let at = egui::pos2(
                start(strip, size.x, column.numeric),
                strip.center().y - words.size().y / 2.0,
            );
            ui.painter().galley(at, words, p.muted);
            return Drawn::sized(size);
        };
        // The sort button belongs to its column heading in the
        // accessibility tree.
        let inside = egui::UiBuilder::new()
            .id_salt(("heading", pos.col))
            .max_rect(rect)
            .accessibility_parent(cell_id);
        let mut ui = ui.new_child(inside);
        let ui = &mut ui;
        let icon = foundations::TEXT_SMALL;
        let colour = if sorted.is_some() { p.ink } else { p.muted };
        let words = ui.painter().layout_no_wrap(column.label.to_owned(), font, colour);
        let button_size = egui::vec2(
            words.size().x + foundations::SPACE_CONTROL + icon + foundations::SPACE_1 * 2.0,
            foundations::target_size(ui),
        );
        let button_rect = Rect::from_min_size(
            egui::pos2(
                start(strip, button_size.x, column.numeric),
                strip.center().y - button_size.y / 2.0,
            ),
            button_size,
        );
        let response = ui.interact(button_rect, ids.sort(pos.col), focus.sense(pos));
        let name = (self.sort_label)(column.label);
        response.widget_info(|| egui::WidgetInfo::labeled(Role::Button, true, &name));
        focus.track(&response, pos);
        if response.hovered() {
            ui.painter().rect_filled(button_rect, foundations::RADIUS_BASE, p.hover);
        }
        let text_at = button_rect.left_center() + egui::vec2(foundations::SPACE_1, 0.0);
        let text_height = words.size().y;
        ui.painter().galley(text_at - egui::vec2(0.0, text_height / 2.0), words, colour);
        let icon_rect = Rect::from_center_size(
            button_rect.right_center() - egui::vec2(foundations::SPACE_1 + icon / 2.0, 0.0),
            Vec2::splat(icon),
        );
        let faint = sorted.is_none() && !response.hovered();
        let icon_colour = if faint {
            colour.gamma_multiply(foundations::SORT_OPACITY)
        } else {
            colour
        };
        let glyph = match sorted {
            Some(SortDirection::Ascending) => Icon::ArrowUp,
            Some(SortDirection::Descending) => Icon::ArrowDown,
            None => Icon::ArrowUpDown,
        };
        icons::paint(ui.painter(), icon_rect, glyph, icon_colour);
        atoms::focus_ring(ui, &response, p);
        let mut drawn = Drawn::sized(button_size);
        if response.clicked() {
            response.request_focus();
            drawn.clicked = Some(Clicked::Sort(key));
        }
        if focus.moved == Some(pos) {
            response.scroll_to_me(None);
        }
        drawn
    }

    /// A body cell: the caller's content, with the cell's grid behaviour.
    #[allow(clippy::too_many_arguments)]
    fn body_cell<K>(
        &self,
        ui: &mut Ui,
        ids: &GridIds<'_>,
        row: &K,
        pos: Pos,
        rect: Rect,
        size: Vec2,
        focus: &mut GridFocus,
        cell: &mut dyn FnMut(&mut Ui, &K, usize) -> Option<Response>,
    ) -> Drawn<'a> {
        let p = foundations::palette(ui);
        let column = self.columns[pos.col];
        let cell_id = ids.cell(pos);
        let has_control = ids.control(pos).is_some();
        // The cell is a widget of its row before its node is written, so the
        // node is the row's child, and it takes the cell's rectangle as its
        // bounds whether or not it can take the focus.
        let sense = if !focus.grid {
            Sense::hover()
        } else if has_control {
            Sense::CLICK
        } else {
            focus.sense(pos)
        };
        let cell_response = ui.interact(rect, cell_id, sense);
        ui.ctx().accesskit_node_builder(cell_id, |node| {
            node.set_bounds(crate::a11y::bounds(rect));
            node.set_role(if focus.grid {
                Role::GridCell
            } else {
                Role::Cell
            });
            node.set_column_index(pos.col);
            node.set_row_index(pos.row);
        });
        let response = focus.grid.then_some(cell_response);
        let pad = egui::vec2(
            foundations::SPACE_4,
            match self.density {
                Density::Default => foundations::SPACE_3,
                Density::Compact => foundations::SPACE_CONTROL,
            },
        );
        let content = place(rect, pad, size);
        let layout = if column.numeric {
            Layout::top_down(Align::Max)
        } else {
            Layout::top_down(Align::Min)
        };
        let builder = egui::UiBuilder::new()
            .id_salt(("cell", pos.col))
            .max_rect(content)
            .layout(layout)
            .accessibility_parent(cell_id);
        let mut content_ui = ui.new_child(builder);
        content_ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        // A click anywhere in a cell belongs to the cell, not to its words.
        content_ui.style_mut().interaction.selectable_labels = false;
        content_ui.spacing_mut().item_spacing.y = 0.0;
        let font = if self.selectable && column.row_label {
            foundations::emphasis(ui, foundations::TEXT_CONTROL)
        } else {
            FontId::proportional(foundations::TEXT_CONTROL)
        };
        let font = if column.numeric {
            foundations::tabular(ui, font)
        } else {
            font
        };
        content_ui.style_mut().override_font_id = Some(font);
        // A selectable row's label is a button, as Armature's is: the grid
        // focuses the button, which is named by the words inside it.
        let row_button = self.selectable && column.row_label && focus.grid;
        let control = if row_button {
            Some(row_label_button(&mut content_ui, focus.sense(pos), |ui| {
                cell(ui, row, pos.col);
            }))
        } else {
            cell(&mut content_ui, row, pos.col)
        };
        let mut size = content_ui.min_rect().size();
        if self.selectable && column.row_label {
            // The row label is the row's target, as Armature's row button is.
            size.y = size.y.max(foundations::target_size(ui));
        }
        let mut drawn = Drawn::sized(size);
        if let Some(control) = control {
            focus.track(&control, pos);
            if focus.moved == Some(pos) {
                control.scroll_to_me(None);
            }
            if row_button {
                ring_inside(ui, &control, rect, p);
                drawn.clicked = row_chosen(&control, pos, focus);
            }
            drawn.control = Some(control.id);
        }
        if let Some(response) = response {
            if !has_control {
                focus.track(&response, pos);
                ring_inside(ui, &response, rect, p);
            }
            if response.clicked() {
                if !has_control {
                    response.request_focus();
                }
                focus.clicked = Some(pos);
                if self.selectable {
                    drawn.clicked = Some(Clicked::Row(pos.row - 1));
                }
            }
            if focus.moved == Some(pos) && !has_control {
                response.scroll_to_me(None);
            }
        }
        drawn
    }

    fn geometry(&self, sizes: &[Vec2], rows: usize, available: f32) -> Geometry {
        let columns = self.columns.len();
        let pad_x = foundations::SPACE_4 * 2.0;
        let mut widths: Vec<f32> = (0..columns)
            .map(|col| {
                (0..=rows).map(|row| sizes[row * columns + col].x).fold(0.0, f32::max) + pad_x
            })
            .collect();
        let total: f32 = widths.iter().sum();
        if total < available && total > 0.0 {
            let scale = available / total;
            for width in &mut widths {
                *width *= scale;
            }
        }
        let (pad_y, min_height) = match self.density {
            Density::Default => (foundations::SPACE_3, foundations::ROW_HEIGHT),
            Density::Compact => (foundations::SPACE_CONTROL, foundations::ROW_HEIGHT_COMPACT),
        };
        let heights = (0..=rows)
            .map(|row| {
                let content =
                    (0..columns).map(|col| sizes[row * columns + col].y).fold(0.0, f32::max);
                if row == 0 {
                    content.max(foundations::TEXT_MICRO * foundations::LINE_HEIGHT)
                        + foundations::SPACE_DETAIL * 2.0
                        + foundations::BORDER_WIDTH
                } else {
                    (content + pad_y * 2.0 + foundations::BORDER_WIDTH).max(min_height)
                }
            })
            .collect();
        Geometry { widths, heights }
    }
}

/// The strip a cell's content takes: inside the padding, as tall as the
/// content and centred vertically, as Armature's cells centre theirs.
fn place(cell: Rect, pad: Vec2, size: Vec2) -> Rect {
    let inner = Rect::from_min_max(
        cell.min + pad,
        cell.max - egui::vec2(pad.x, pad.y + foundations::BORDER_WIDTH),
    );
    let top = inner.center().y - size.y / 2.0;
    Rect::from_min_size(
        egui::pos2(inner.left(), top),
        egui::vec2(inner.width().max(size.x), size.y),
    )
}

/// Where content `width` wide starts in `strip`: at the leading edge, or at
/// the trailing edge for numbers.
fn start(strip: Rect, width: f32, numeric: bool) -> f32 {
    if numeric {
        strip.right() - width
    } else {
        strip.left()
    }
}

/// Armature's focus ring, inside the cell so the scroll region cannot clip it.
fn ring_inside(ui: &Ui, response: &Response, rect: Rect, p: Palette) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(foundations::BORDER_WIDTH / 2.0),
            0.0,
            Stroke::new(foundations::FOCUS_WIDTH, p.focus),
            egui::StrokeKind::Inside,
        );
    }
}

/// How far the heading row of a table drawn in `table` moves down to stay
/// in view at the top of the scroll region, as Armature's sticky headings
/// do: as far as the table has scrolled up out of view, but not past its
/// last row. While the focus is in the table the headings scroll with the
/// rows, as Armature's do, so they never cover the focused cell.
///
/// The table knows where the focus is from its own cells. It must not ask
/// egui for the focused widget's response: `Context::read_response` runs that
/// widget's interaction, which drops its focus when a click this frame landed
/// elsewhere, even when the click asked to focus it.
fn sticky_lift(ui: &Ui, table: Rect, heading_height: f32, focus_within: bool) -> f32 {
    if focus_within {
        return 0.0;
    }
    let clip = ui.clip_rect();
    (clip.top() - table.top()).clamp(0.0, (table.height() - heading_height).max(0.0))
}

/// A selectable row's label: what `draw` draws, inside a button named by
/// those words, which senses `sense`.
fn row_label_button(ui: &mut Ui, sense: Sense, draw: impl FnOnce(&mut Ui)) -> Response {
    let button = egui::UiBuilder::new()
        .id_salt("row-button")
        .accessibility_role(Role::Button)
        .sense(sense);
    ui.scope_with_bounds(button, draw).response
}

/// The row a click on the row-label `button` at `pos` selects, if it was
/// clicked; the button keeps the focus.
fn row_chosen<'a>(button: &Response, pos: Pos, focus: &mut GridFocus) -> Option<Clicked<'a>> {
    if !button.clicked() {
        return None;
    }
    button.request_focus();
    focus.clicked = Some(pos);
    Some(Clicked::Row(pos.row - 1))
}

/// Text in a table cell, at the cell's size with Armature's 1.5 line
/// height. Returns `None`, as a cell closure does for content that is not a
/// control.
pub fn cell_text(ui: &mut Ui, text: &str) -> Option<Response> {
    let p = foundations::palette(ui);
    let font = ui
        .style()
        .override_font_id
        .clone()
        .unwrap_or_else(|| FontId::proportional(foundations::TEXT_CONTROL));
    line(ui, text, font, p.ink);
    None
}

/// A muted second line in a table cell, at Armature's micro size: the
/// `<small>` in Armature's cells. In the row-label column of a selectable
/// table it is emphasised, like the label. Returns `None`, like
/// [`cell_text`].
pub fn cell_detail(ui: &mut Ui, text: &str) -> Option<Response> {
    let p = foundations::palette(ui);
    // In a row-label cell the second line shares the label's weight, as
    // Armature's row-label button gives it.
    let emphasis = foundations::emphasis(ui, foundations::TEXT_MICRO);
    let emphasised = ui
        .style()
        .override_font_id
        .as_ref()
        .is_some_and(|font| font.family == emphasis.family);
    let font = if emphasised {
        emphasis
    } else {
        FontId::proportional(foundations::TEXT_MICRO)
    };
    line(ui, text, font, p.muted);
    None
}

/// One line of text exactly 1.5 times its size tall, as a browser lays it
/// out; egui would round the line to whole points.
fn line(ui: &mut Ui, text: &str, font: FontId, colour: Color32) {
    let height = font.size * foundations::LINE_HEIGHT;
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, colour);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(galley.size().x, height), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(Role::Label, true, text));
    let at = rect.left_center() - egui::vec2(0.0, galley.size().y / 2.0);
    ui.painter().galley(at, galley, colour);
}

/// What a click on the table asked for.
#[derive(Clone, Copy, Debug)]
enum Clicked<'a> {
    Sort(&'a str),
    Row(usize),
}

/// What drawing one cell produced.
struct Drawn<'a> {
    size: Vec2,
    control: Option<Id>,
    clicked: Option<Clicked<'a>>,
}

impl Drawn<'_> {
    fn sized(size: Vec2) -> Self {
        Self {
            size,
            control: None,
            clicked: None,
        }
    }
}

/// Column widths and row heights, with row 0 the header row.
struct Geometry {
    widths: Vec<f32>,
    heights: Vec<f32>,
}

impl Geometry {
    fn size(&self) -> Vec2 {
        egui::vec2(self.widths.iter().sum(), self.heights.iter().sum())
    }

    fn row_rect(&self, table: Rect, row: usize) -> Rect {
        let top = table.top() + self.heights[..row].iter().sum::<f32>();
        Rect::from_min_size(
            egui::pos2(table.left(), top),
            egui::vec2(table.width(), self.heights[row]),
        )
    }

    fn cell_rect(&self, table: Rect, pos: Pos) -> Rect {
        let row = self.row_rect(table, pos.row);
        let left = table.left() + self.widths[..pos.col].iter().sum::<f32>();
        Rect::from_min_size(
            egui::pos2(left, row.top()),
            egui::vec2(self.widths[pos.col], row.height()),
        )
    }
}

/// A cell's place in the grid. Row 0 is the header row; row `n` is the
/// `n`th body row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pos {
    row: usize,
    col: usize,
}

/// Where one key press moves the focus from `from`, in a grid whose last
/// cell is `last`, or `None` for a key the grid does not move with.
fn navigate(from: Pos, key: Key, modifiers: Modifiers, last: Pos) -> Option<Pos> {
    let control = (modifiers.ctrl || modifiers.command) && !modifiers.shift && !modifiers.alt;
    if control {
        return match key {
            Key::Home => Some(Pos { row: 0, col: 0 }),
            Key::End => Some(last),
            _ => None,
        };
    }
    if !modifiers.is_none() {
        return None;
    }
    let Pos { row, col } = from;
    match key {
        Key::ArrowUp => Some(Pos {
            row: row.saturating_sub(1),
            col,
        }),
        Key::ArrowDown => Some(Pos {
            row: (row + 1).min(last.row),
            col,
        }),
        Key::ArrowLeft => Some(Pos {
            row,
            col: col.saturating_sub(1),
        }),
        Key::ArrowRight => Some(Pos {
            row,
            col: (col + 1).min(last.col),
        }),
        Key::Home => Some(Pos { row, col: 0 }),
        Key::End => Some(Pos { row, col: last.col }),
        _ => None,
    }
}

/// The ids of a grid's cells and their focus targets.
struct GridIds<'a> {
    base: Id,
    rows: Vec<Id>,
    /// The control that fills a cell, by row id (`None` for the header row)
    /// and column, from the previous frame.
    controls: Vec<(Option<Id>, usize, Id)>,
    columns: &'a [Column<'a>],
}

impl GridIds<'_> {
    fn row_key(&self, row: usize) -> Option<Id> {
        row.checked_sub(1).map(|index| self.rows[index])
    }

    fn cell(&self, pos: Pos) -> Id {
        self.base.with(("cell", self.row_key(pos.row), pos.col))
    }

    fn sort(&self, col: usize) -> Id {
        self.base.with(("sort", col))
    }

    fn control(&self, pos: Pos) -> Option<Id> {
        let row = self.row_key(pos.row);
        self.controls
            .iter()
            .find(|(at, col, _)| *at == row && *col == pos.col)
            .map(|(.., control)| *control)
    }

    /// The widget that takes the focus for the cell at `pos`.
    fn target(&self, pos: Pos) -> Id {
        if pos.row == 0 && self.columns[pos.col].sort_key.is_some() {
            self.sort(pos.col)
        } else {
            self.control(pos).unwrap_or_else(|| self.cell(pos))
        }
    }

    /// The position of a remembered cell, if its row is still shown.
    fn remembered_pos(&self, remembered: Option<(Option<Id>, usize)>) -> Option<Pos> {
        let (row, col) = remembered?;
        let row = match row {
            None => 0,
            Some(id) => self.rows.iter().position(|row| *row == id)? + 1,
        };
        (col < self.columns.len()).then_some(Pos { row, col })
    }
}

/// The grid's focus this frame.
#[derive(Debug, Default)]
struct GridFocus {
    grid: bool,
    /// The cell that had the focus at the start of the frame.
    focused: Option<Pos>,
    /// The cell the keys moved the focus to.
    moved: Option<Pos>,
    /// Whether the move selects the row it lands on.
    selects: bool,
    /// The cell clicked this frame.
    clicked: Option<Pos>,
    /// The cell that has the focus at the end of the frame.
    holds: Option<Pos>,
    /// The single Tab stop.
    tab_stop: Option<Pos>,
    /// Tab or Shift+Tab is taking the focus out of the grid.
    leaving: Option<egui::FocusDirection>,
    /// The focus is in the table: on a cell, on a control in one, or on a
    /// plain table's scroll region.
    within: bool,
}

impl GridFocus {
    fn read(ui: &Ui, ids: &GridIds<'_>, last: Pos, entry: Pos) -> Self {
        let remembered: Option<(Option<Id>, usize)> =
            ui.data(|data| data.get_temp(ids.base.with("focus")));
        let all = (0..=last.row).flat_map(|row| (0..=last.col).map(move |col| Pos { row, col }));
        let mut focused =
            ui.memory(|memory| all.clone().find(|pos| memory.has_focus(ids.target(*pos))));
        let mut focus = Self {
            grid: true,
            ..Self::default()
        };
        let entry = ids.remembered_pos(remembered).unwrap_or(entry);
        // Tab and Shift+Tab land on the grid's Tab stop, never on a control
        // in another cell.
        let previous: Option<Id> = ui.data(|data| data.get_temp(ids.base.with("held")));
        if let Some(at) = focused {
            let arrived = previous != Some(ids.target(at));
            let by_tab = ui.memory(|memory| {
                matches!(
                    memory.focused_via(),
                    Some(egui::FocusDirection::Next | egui::FocusDirection::Previous)
                )
            });
            if arrived && by_tab && at != entry {
                ui.memory_mut(|memory| memory.request_focus(ids.target(entry)));
                focused = Some(entry);
            }
        }
        focus.focused = focused;
        let Some(mut at) = focused else {
            focus.tab_stop = Some(entry);
            return focus;
        };
        for (key, modifiers) in keys::pressed(ui) {
            if key == Key::Tab {
                if modifiers.is_none() {
                    focus.leaving = Some(egui::FocusDirection::Next);
                } else if modifiers.shift_only() {
                    focus.leaving = Some(egui::FocusDirection::Previous);
                }
                continue;
            }
            if let Some(to) = navigate(at, key, modifiers, last) {
                // The grid moves the focus itself, even when an edge stops
                // it; egui must not move it to a widget outside.
                keys::hold_focus(ui);
                let vertical = matches!(key, Key::ArrowUp | Key::ArrowDown)
                    || (modifiers.ctrl || modifiers.command);
                focus.selects |= vertical && to.row != at.row;
                at = to;
                focus.moved = Some(at);
            }
        }
        if focus.moved == focused {
            focus.moved = None;
        }
        if let Some(to) = focus.moved {
            ui.memory_mut(|memory| memory.request_focus(ids.target(to)));
        }
        match focus.leaving {
            Some(egui::FocusDirection::Previous) => {
                keys::hold_focus(ui);
                ui.memory_mut(|memory| {
                    memory.surrender_focus(ids.target(at));
                    memory.move_focus(egui::FocusDirection::Previous);
                });
            }
            Some(_) => {
                keys::hold_focus(ui);
                ui.memory_mut(|memory| memory.surrender_focus(ids.target(at)));
            }
            None => {}
        }
        focus.tab_stop = Some(at);
        focus
    }

    /// The cell that has the focus now, or is about to.
    fn current(&self) -> Option<Pos> {
        if self.leaving.is_some() {
            return None;
        }
        self.moved.or(self.focused)
    }

    /// Whether drawing `row` matters to the focus, so it is drawn even when
    /// scrolled out of view.
    fn involves(&self, row: usize) -> bool {
        self.current().is_some_and(|at| at.row == row)
    }

    /// The sense of the focus target at `pos`: focusable only at the Tab stop.
    fn sense(&self, pos: Pos) -> Sense {
        if self.grid && self.tab_stop == Some(pos) {
            Sense::click()
        } else {
            Sense::CLICK
        }
    }

    fn track(&mut self, response: &Response, pos: Pos) {
        if response.has_focus() {
            self.holds = Some(pos);
        }
        if response.clicked() {
            self.holds = Some(pos);
        }
    }

    /// Remember the focused cell, and finish moving the focus out of the
    /// grid on Tab.
    fn write(&self, ui: &Ui, ids: &GridIds<'_>) {
        let at = self.moved.or(self.clicked).or(self.holds);
        if let Some(at) = at {
            ui.data_mut(|data| {
                data.insert_temp(ids.base.with("focus"), (ids.row_key(at.row), at.col));
            });
        }
        let held = self.current().map(|at| ids.target(at));
        ui.data_mut(|data| match held {
            Some(id) => {
                data.insert_temp(ids.base.with("held"), id);
            }
            None => data.remove::<Id>(ids.base.with("held")),
        });
        if self.leaving == Some(egui::FocusDirection::Next) {
            ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::Next));
        }
    }
}

/// A region of details beside or below a list or table of records, on the
/// canvas surface: Armature's `inspector` organism.
///
/// It is a complementary landmark named by its heading, `title`, which is a
/// level 2 heading. A line divides it from what sits before it, along its
/// leading edge. It is no Tab stop and never a live region. A skip link
/// moves the focus to it with [`Inspector::focus`]; it then draws the focus
/// ring and stays focusable until the focus moves on, and Tab goes on into
/// the details.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::Inspector;
///
/// Inspector::new("details", "Tree details").show(ui, |ui| {
///     ui.label("Select a tree to see its details.");
/// });
/// # });
/// ```
#[must_use = "show the inspector with `show`"]
pub struct Inspector<'a> {
    id_salt: IdSalt,
    title: &'a str,
    focus: bool,
    min_height: f32,
    placement: InspectorPlacement,
}

/// Where an [`Inspector`] sits, which sets its divider and rounded corners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InspectorPlacement {
    /// On its own, divided along its leading edge, with square corners.
    Alone,
    /// Inside an inspector template's panel, beside the list.
    Beside,
    /// Inside an inspector template's panel, below the list.
    Below,
}

impl<'a> Inspector<'a> {
    /// An inspector whose heading is `title`.
    pub fn new(id_salt: impl AsIdSalt, title: &'a str) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            title,
            focus: false,
            min_height: 0.0,
            placement: InspectorPlacement::Alone,
        }
    }

    /// Give the inspector the focus this frame, as a skip link to the
    /// details does.
    pub fn focus(mut self, focus: bool) -> Self {
        self.focus = focus;
        self
    }

    /// The least height the region takes, such as the height of the list
    /// beside it.
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = height;
        self
    }

    /// Place the inspector inside an inspector template's panel.
    pub(crate) fn placement(mut self, placement: InspectorPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Show the region with `details` drawn inside, beneath the heading.
    /// Returns the landmark's response and what `details` returned.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        details: impl FnOnce(&mut Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let p = foundations::palette(ui);
        let inset = foundations::margin(foundations::SPACE_PANEL);
        // Inside a panel the panel's border sits outside this region, so its
        // corners round one border width less than the panel's.
        let round = foundations::margin(foundations::RADIUS_PANEL - foundations::BORDER_WIDTH);
        #[allow(clippy::cast_sign_loss)]
        let round = round as u8;
        let corners = match self.placement {
            InspectorPlacement::Alone => egui::CornerRadius::ZERO,
            InspectorPlacement::Beside => egui::CornerRadius {
                nw: 0,
                ne: round,
                sw: 0,
                se: round,
            },
            InspectorPlacement::Below => egui::CornerRadius {
                nw: 0,
                ne: 0,
                sw: round,
                se: round,
            },
        };
        let id = ui.make_persistent_id(self.id_salt);
        let focused = ui.memory(|memory| memory.has_focus(id));
        let landmark = egui::UiBuilder::new()
            .scope_id(id)
            .accessibility_role(Role::Complementary)
            .sense(if focused {
                Sense::FOCUSABLE
            } else {
                Sense::hover()
            });
        let region = ui.scope_with_bounds(landmark, |ui| {
            if self.focus {
                ui.response().request_focus();
            }
            egui::Frame::new()
                .fill(p.canvas)
                .corner_radius(corners)
                .inner_margin(inset)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let padding = f32::from(inset) * 2.0;
                    ui.set_min_height((self.min_height - padding).max(0.0));
                    let heading = ui.label(
                        RichText::new(self.title)
                            .font(foundations::emphasis(ui, foundations::TEXT_BASE)),
                    );
                    crate::molecules::expose_heading(ui, &heading, self.title, 2);
                    ui.ctx().accesskit_node_builder(id, |node| {
                        node.push_labelled_by(heading.id.accesskit_id());
                    });
                    crate::molecules::inspector_details(ui, details)
                })
                .inner
        });
        let rect = region.response.rect;
        if focused {
            atoms::focus_outline(ui, rect, 0.0, p.focus);
        }
        let edge = if self.placement == InspectorPlacement::Below {
            [rect.left_top(), rect.right_top()]
        } else {
            [rect.left_top(), rect.left_bottom()]
        };
        ui.painter().line_segment(edge, Stroke::new(foundations::BORDER_WIDTH, p.line));
        region
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_moves_wrap_and_start_from_the_ends() {
        assert_eq!(menu_move(Key::ArrowDown, Some(3), 4), Some(0));
        assert_eq!(menu_move(Key::ArrowUp, Some(0), 4), Some(3));
        assert_eq!(menu_move(Key::ArrowDown, None, 4), Some(0));
        assert_eq!(menu_move(Key::ArrowUp, None, 4), Some(3));
        assert_eq!(menu_move(Key::End, Some(1), 4), Some(3));
        assert_eq!(menu_move(Key::ArrowDown, None, 0), None, "an empty menu has nowhere to go");
        assert_eq!(menu_move(Key::A, Some(1), 4), None);
    }

    #[test]
    fn typeahead_finds_the_next_item_ignoring_case_and_wraps() {
        let labels = ["Rename", "Archive", "restore"];
        assert_eq!(next_starting_with(&labels, Some(0), 'R'), Some(2));
        assert_eq!(next_starting_with(&labels, Some(2), 'r'), Some(0));
        assert_eq!(next_starting_with(&labels, None, 'a'), Some(1));
        assert_eq!(next_starting_with(&labels, Some(0), 'z'), None);
        assert_eq!(next_starting_with(&[], None, 'a'), None);
    }

    const LAST: Pos = Pos { row: 3, col: 2 };

    fn at(row: usize, col: usize) -> Pos {
        Pos { row, col }
    }

    #[test]
    fn arrows_move_one_cell_without_wrapping() {
        let none = Modifiers::NONE;
        assert_eq!(navigate(at(1, 1), Key::ArrowUp, none, LAST), Some(at(0, 1)));
        assert_eq!(navigate(at(0, 1), Key::ArrowUp, none, LAST), Some(at(0, 1)));
        assert_eq!(navigate(at(3, 1), Key::ArrowDown, none, LAST), Some(at(3, 1)));
        assert_eq!(navigate(at(1, 0), Key::ArrowLeft, none, LAST), Some(at(1, 0)));
        assert_eq!(navigate(at(1, 2), Key::ArrowRight, none, LAST), Some(at(1, 2)));
        assert_eq!(navigate(at(1, 1), Key::ArrowRight, none, LAST), Some(at(1, 2)));
    }

    #[test]
    fn home_and_end_stay_in_the_row_and_control_leaves_it() {
        let none = Modifiers::NONE;
        assert_eq!(navigate(at(2, 1), Key::Home, none, LAST), Some(at(2, 0)));
        assert_eq!(navigate(at(2, 1), Key::End, none, LAST), Some(at(2, 2)));
        assert_eq!(navigate(at(2, 1), Key::Home, Modifiers::CTRL, LAST), Some(at(0, 0)));
        assert_eq!(navigate(at(2, 1), Key::End, Modifiers::COMMAND, LAST), Some(LAST));
        assert_eq!(navigate(at(2, 1), Key::ArrowUp, Modifiers::SHIFT, LAST), None);
        assert_eq!(navigate(at(2, 1), Key::Enter, none, LAST), None);
    }
}
