//! A button that opens a menu of actions.

use crate::a11y::BoundedScope as _;
use crate::atoms;
use crate::foundations;
use crate::icons::Icon;
use crate::keys;
use egui::{
    AsIdSalt, Id, IdSalt, Key, Modifiers, Rect, Response, Role, Sense, Stroke, Ui, Vec2, accesskit,
};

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
    let typed = keys::typed(ui);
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
