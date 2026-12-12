//! Organisms: regions of a page built from atoms and molecules.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations::{self, Palette};
use crate::icons::Icon;
use crate::keys;
use crate::modal::{self, DialogFocus, Initial};
use egui::{
    Align, AsIdSalt, Id, IdSalt, Key, Layout, Modifiers, Rect, Response, RichText, Role, Sense,
    Stroke, Ui, Vec2, accesskit,
};

mod attachments;
mod calendar;
mod combobox;
mod composer;
mod conversation;
mod date_picker;
mod drop_zone;
mod feed;
mod navigation;
mod reorderable_list;
mod top_bar;
mod tree;
mod tree_grid;

pub(crate) use crate::table::{SortLabel, grid};

pub use attachments::{AttachedFile, Attachments, AttachmentsOutput, FileState};
pub use calendar::{Calendar, CalendarWords};
pub use combobox::{ComboboxField, ComboboxOption, ComboboxOutput};
pub use composer::{Composer, ComposerOutput};
pub use conversation::Conversation;
pub use date_picker::DatePicker;
pub use drop_zone::{DropZone, DropZoneOutput};
pub use feed::{Feed, FeedArticle, FeedEnd, FeedOutput};
pub(crate) use navigation::RailLayout;
pub use navigation::{Destination, GroupedNav, NavGroup, SideNav, SideNavResponse};
pub use reorderable_list::{
    ReorderableItem, ReorderableList, ReorderableListOutput, ReorderableListWords, Reordered,
};
pub use top_bar::top_bar;
pub(crate) use top_bar::top_bar_inset;
pub use tree::{Children, TreeNode, TreeOutput, TreeState, TreeView};
pub use tree_grid::{TreeGrid, TreeGridOutput};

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
/// use armature_egui::atoms::Paragraph;
/// use armature_egui::organisms::Tabs;
///
/// let mut selected = 0;
/// let words = ["Refreshed 0 times.", "No notes yet."];
/// let shown = Tabs::new("record", "Example record", &["Overview", "Notes"], selected)
///     .show(ui, |ui, index| ui.add(Paragraph::new(words[index])));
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
    tone_words: crate::molecules::NoticeWords<'a>,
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
            tone_words: crate::molecules::NoticeWords::ENGLISH,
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

    /// The tone words each toast but an information one starts with, for
    /// assistive technology, in place of "Success", "Warning" and "Error".
    pub fn tone_words(mut self, words: crate::molecules::NoticeWords<'a>) -> Self {
        self.tone_words = words;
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
                let warning = self.disconnected.then_some(self.tone_words.warning);
                let alert_words = warning
                    .into_iter()
                    .chain(connection.into_iter().flatten())
                    .chain(self.said(ToastKind::Error));
                ui.scope_with_bounds(alerts, |ui| {
                    live(ui, accesskit::Live::Assertive, alert_words);
                    if self.disconnected {
                        toast_frame(ui, p, |ui| {
                            crate::molecules::notice_with_words(
                                ui,
                                atoms::Tone::Warning,
                                Some(self.connection_title),
                                &self.tone_words,
                                |ui| ui.add(atoms::Paragraph::new(self.connection_label)),
                            );
                        });
                    }
                    dismissed = dismissed.or(self.toast(ui, id, ToastKind::Error, &button_id));
                });
                let statuses = egui::UiBuilder::new().accessibility_role(Role::Status);
                let status_words = [ToastKind::Warning, ToastKind::Success, ToastKind::Info]
                    .into_iter()
                    .flat_map(|kind| self.said(kind));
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

    /// What the toast of `kind` says, if it has a message: its tone words,
    /// if any, then the message.
    fn said(&self, kind: ToastKind) -> Vec<&'a str> {
        let Some(message) = self.messages[kind as usize] else {
            return Vec::new();
        };
        self.tone_words.of(kind.tone()).into_iter().chain([message]).collect()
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
                    let words = &self.tone_words;
                    crate::molecules::notice_with_words(ui, kind.tone(), None, words, |ui| {
                        ui.add(atoms::Paragraph::new(message))
                    });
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
/// use armature_egui::atoms::{self, ButtonVariant, Paragraph};
/// use armature_egui::organisms::panel;
///
/// let (refresh, ()) = panel(
///     ui,
///     "Usage",
///     |ui| atoms::button(ui, "Refresh", ButtonVariant::Secondary).clicked(),
///     |ui| {
///         ui.add(Paragraph::new("Nothing used yet."));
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

pub use crate::table::{
    Column, DataTable, DataTableIntent, Density, SortDirection, cell_detail, cell_text,
};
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
/// use armature_egui::atoms::Paragraph;
/// use armature_egui::organisms::Inspector;
///
/// Inspector::new("details", "Tree details").show(ui, |ui| {
///     ui.add(Paragraph::new("Select a tree to see its details."));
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
}
