//! Armature's tree view: nested nodes a person expands, collapses and
//! selects, as the APG Tree View with a roving Tab stop.

use crate::a11y::BoundedScope as _;
use crate::atoms::{self, full_opacity, paint_ring};
use crate::foundations::{self, Palette};
use crate::icons::{self, Icon};
use crate::keys;
use egui::{
    AsIdSalt, Id, IdSalt, Key, Rect, Response, Role, Sense, Ui, UiBuilder, Widget, WidgetInfo,
    accesskit,
};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::iter::Peekable;
use std::slice;

/// One node of a [`TreeView`]: the key the application knows it by, the
/// words that name it, and its children.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode<K> {
    /// The node's key, such as a record's id. Keys are unique in a tree.
    pub key: K,
    /// The words that name the node, which also find it by its first letter.
    pub words: String,
    /// The node's children, if it is a parent.
    pub children: Children<K>,
}

/// What is under a [`TreeNode`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Children<K> {
    /// An end node: it has no children and does not expand.
    None,
    /// A parent whose children the application has not loaded yet. While it
    /// is expanded it is busy, and the tree asks for its children in
    /// [`TreeOutput::load`].
    NotLoaded,
    /// A parent and its children. An expanded parent with none shows
    /// "Empty".
    Loaded(Vec<TreeNode<K>>),
}

impl<K> TreeNode<K> {
    /// An end node for `key`, named `words`.
    pub fn end(key: K, words: impl Into<String>) -> Self {
        Self {
            key,
            words: words.into(),
            children: Children::None,
        }
    }

    /// A parent for `key`, named `words`, holding `children`.
    pub fn parent(key: K, words: impl Into<String>, children: Vec<Self>) -> Self {
        Self {
            key,
            words: words.into(),
            children: Children::Loaded(children),
        }
    }

    /// A parent for `key`, named `words`, whose children load when it is
    /// expanded.
    pub fn not_loaded(key: K, words: impl Into<String>) -> Self {
        Self {
            key,
            words: words.into(),
            children: Children::NotLoaded,
        }
    }

    pub(super) fn is_parent(&self) -> bool {
        !matches!(self.children, Children::None)
    }

    /// Whether the node, `expanded` or not, is a parent waiting for its
    /// children.
    pub(super) fn is_busy(&self, expanded: bool) -> bool {
        expanded && matches!(self.children, Children::NotLoaded)
    }

    /// Whether the node, `expanded` or not, shows that it has no children.
    pub(super) fn shows_empty(&self, expanded: bool) -> bool {
        expanded && matches!(&self.children, Children::Loaded(children) if children.is_empty())
    }
}

/// Which nodes of a [`TreeView`] are expanded and selected. The application
/// owns it and keeps it between frames, so a redraw keeps both.
#[derive(Clone, Debug)]
pub struct TreeState<K> {
    /// The keys of the expanded parents. A key of an end node is ignored.
    pub expanded: HashSet<K>,
    /// The keys of the selected nodes: at most one in a single-select tree.
    /// Collapsing a parent keeps the selection of the nodes it hides.
    pub selected: HashSet<K>,
    /// The node last selected or unselected, where Shift+Space starts.
    anchor: Option<K>,
}

impl<K> Default for TreeState<K> {
    fn default() -> Self {
        Self {
            expanded: HashSet::new(),
            selected: HashSet::new(),
            anchor: None,
        }
    }
}

/// What a [`TreeView`] reports after a frame.
#[derive(Debug)]
pub struct TreeOutput<K> {
    /// The tree's response, changed when the selection changed.
    pub response: Response,
    /// The parents expanded this frame whose children are
    /// [`Children::NotLoaded`]: load their children. Each stays busy until
    /// they arrive.
    pub load: Vec<K>,
}

/// A tree of nodes a person expands, collapses and selects: Armature's
/// `tree_view` organism, the APG Tree View.
///
/// The tree is one Tab stop. Tab lands on the selected node, the first
/// selected one in a multi-select tree, or the first node when none is
/// selected or the selected one is inside a collapsed parent. Down and Up
/// move the focus between visible nodes without wrapping; Home and End move
/// it to the first and last. Right expands a collapsed parent, then moves to
/// its first child; Left collapses an expanded parent, or moves to the
/// parent. `*` expands every collapsed sibling of the focused node, and a
/// printable character moves to the next node whose words start with it.
///
/// Selection never follows the focus. In a single-select tree Enter and Space
/// select the focused node. In a [`TreeView::multi_select`] tree they select
/// or unselect it; Shift+Down and Shift+Up move and select or unselect;
/// Shift+Space selects from the node last selected or unselected to the
/// focused one; and Ctrl+A selects every visible node, or unselects them
/// all. A click on a chevron expands or collapses its parent; a click on a
/// node's words focuses it and selects it.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use armature_egui::organisms::{TreeNode, TreeState, TreeView};
///
/// let roots = vec![
///     TreeNode::parent(1, "Conifers", vec![TreeNode::end(2, "Pine"), TreeNode::end(3, "Spruce")]),
///     TreeNode::not_loaded(4, "Broadleaves"),
/// ];
/// let mut state = TreeState::default();
/// let output = TreeView::new("trees", "Trees", &roots, &mut state).show(ui);
/// for key in output.load {
///     // Start loading the children of `key`.
/// }
/// # });
/// ```
#[must_use = "show the tree with `tree.show(ui)` or `ui.add(tree)`"]
pub struct TreeView<'a, K> {
    id_salt: IdSalt,
    label: &'a str,
    roots: &'a [TreeNode<K>],
    state: &'a mut TreeState<K>,
    multi: bool,
    loading: &'a str,
    empty: &'a str,
    no_items: &'a str,
}

impl<'a, K: Clone + Eq + Hash> TreeView<'a, K> {
    /// A tree named `label` of `roots`, expanded and selected as `state`
    /// says.
    pub fn new(
        id_salt: impl AsIdSalt,
        label: &'a str,
        roots: &'a [TreeNode<K>],
        state: &'a mut TreeState<K>,
    ) -> Self {
        Self {
            id_salt: IdSalt::new(id_salt),
            label,
            roots,
            state,
            multi: false,
            loading: "Loading",
            empty: "Empty",
            no_items: "No items",
        }
    }

    /// Let the person select any number of nodes.
    pub fn multi_select(mut self) -> Self {
        self.multi = true;
        self
    }

    /// The words that describe a busy parent. Default "Loading".
    pub fn loading_label(mut self, words: &'a str) -> Self {
        self.loading = words;
        self
    }

    /// The words under an expanded parent with no children. Default "Empty".
    pub fn empty_label(mut self, words: &'a str) -> Self {
        self.empty = words;
        self
    }

    /// The words in place of a tree with no nodes. Default "No items".
    pub fn no_items_label(mut self, words: &'a str) -> Self {
        self.no_items = words;
        self
    }

    /// Draw the tree, apply this frame's keys and clicks to its state, and
    /// say which parents need their children loaded.
    pub fn show(self, ui: &mut Ui) -> TreeOutput<K> {
        let p = foundations::palette(ui);
        let id = ui.make_persistent_id(self.id_salt);
        if self.roots.is_empty() {
            let words =
                egui::RichText::new(self.no_items).size(foundations::TEXT_BASE).color(p.muted);
            return TreeOutput {
                response: ui.label(words),
                load: Vec::new(),
            };
        }
        let node_id = |key: &K| node_id(id, key);
        let before = self.state.selected.clone();
        let mut load = Vec::new();
        let mut focused = focused_key(ui, self.roots, &self.state.expanded, &node_id);
        if let Some(start) = focused.take() {
            let mut focus = start.clone();
            for each in presses(ui, self.multi) {
                if matches!(each, Press::Down | Press::Up | Press::Right | Press::Left) {
                    keys::hold_focus(ui);
                }
                let pressed = press(self.roots, self.state, &focus, each, self.multi);
                focus = pressed.focus;
                load.extend(pressed.load);
            }
            if focus != start {
                ui.memory_mut(|memory| memory.request_focus(node_id(&focus)));
            }
            focused = Some(focus);
        }

        let rows = rows(self.roots, &self.state.expanded);
        let stop = tab_stop(ui, self.roots, &rows, &self.state.selected, &node_id);
        let mut drawing = Drawing {
            node_id: &node_id,
            state: &*self.state,
            stop,
            words: Words {
                loading: self.loading,
                empty: self.empty,
            },
            p,
            clicked: None,
        };
        let tree = UiBuilder::new()
            .id_salt(id)
            .accessibility_role(Role::Tree)
            .accessibility_label(self.label);
        let mut response = ui
            .scope_with_bounds(tree, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                draw_rows(ui, &mut rows.iter().peekable(), 0, &mut drawing);
            })
            .response;
        let clicked = drawing.clicked.take();
        let multi = self.multi;
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_size_of_set(self.roots.len());
            if multi {
                node.set_multiselectable();
            }
        });
        if let Some(click) = clicked {
            load.extend(apply_click(ui, self.roots, self.state, click, focused, multi, &node_id));
            ui.ctx().request_repaint();
        }
        if self.state.selected != before {
            response.mark_changed();
        }
        TreeOutput { response, load }
    }
}

impl<K: Clone + Eq + Hash> Widget for TreeView<'_, K> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).response
    }
}

/// One visible node, in the order a tree or treegrid shows them.
pub(super) struct Row<'n, K> {
    pub(super) node: &'n TreeNode<K>,
    /// The index of the parent's row.
    pub(super) parent: Option<usize>,
    pub(super) expanded: bool,
    /// Zero for a top-level node.
    pub(super) level: usize,
    /// Zero-based, among the node's siblings.
    pub(super) position: usize,
    /// How many siblings, the node with them.
    pub(super) set_size: usize,
}

impl<K> Row<'_, K> {
    pub(super) fn key(&self) -> &K {
        &self.node.key
    }

    /// Say what the row is to assistive technology: its place in the tree,
    /// whether it is `selected` and expanded, and, in `words`, that its
    /// children are loading or that it has none.
    pub(super) fn describe(&self, item: &mut accesskit::Node, selected: bool, words: &Words<'_>) {
        item.set_level(self.level);
        item.set_position_in_set(self.position);
        item.set_size_of_set(self.set_size);
        item.set_selected(selected);
        if self.node.is_parent() {
            item.set_expanded(self.expanded);
        }
        if self.node.is_busy(self.expanded) {
            item.set_busy();
            item.set_description(words.loading);
        } else if self.node.shows_empty(self.expanded) {
            item.set_description(words.empty);
        }
    }

    /// Paint what is in the chevron column: a busy parent's spinner, another
    /// parent's chevron, or nothing for an end node. The row's contents start
    /// at `left`, and `middle` is the middle of its line.
    pub(super) fn paint_toggle(
        &self,
        ui: &Ui,
        painter: &egui::Painter,
        left: f32,
        middle: f32,
        p: Palette,
    ) {
        let size = foundations::TEXT_SMALL;
        let centre = egui::pos2(left + indent(self.level) + size / 2.0, middle);
        if self.node.is_busy(self.expanded) {
            paint_ring(ui, painter, centre, size, p.muted);
        } else if self.node.is_parent() {
            let chevron = if self.expanded {
                Icon::ChevronDown
            } else {
                Icon::ChevronRight
            };
            let glyph = Rect::from_center_size(centre, egui::Vec2::splat(size));
            icons::paint(painter, glyph, chevron, p.muted);
        }
    }

    /// Whether a click at `x` expands or collapses the row, whose words start
    /// at `words_left`: anywhere before a parent's words.
    pub(super) fn toggles_at(&self, x: f32, words_left: f32) -> bool {
        self.node.is_parent() && x < words_left
    }
}

/// The id of the node `key` in the tree or treegrid whose id is `base`.
pub(super) fn node_id<K: Hash>(base: Id, key: &K) -> Id {
    let mut hasher = DefaultHasher::new();
    key.hash(&mut hasher);
    base.with(("node", hasher.finish()))
}

/// The visible nodes of `roots`: every top-level node, and the children of
/// each expanded parent whose children are loaded.
pub(super) fn rows<'n, K: Eq + Hash>(
    roots: &'n [TreeNode<K>],
    expanded: &HashSet<K>,
) -> Vec<Row<'n, K>> {
    fn push<'n, K: Eq + Hash>(
        rows: &mut Vec<Row<'n, K>>,
        nodes: &'n [TreeNode<K>],
        (parent, level): (Option<usize>, usize),
        expanded: &HashSet<K>,
    ) {
        for (position, node) in nodes.iter().enumerate() {
            let index = rows.len();
            let open = node.is_parent() && expanded.contains(&node.key);
            rows.push(Row {
                node,
                parent,
                expanded: open,
                level,
                position,
                set_size: nodes.len(),
            });
            if let (true, Children::Loaded(children)) = (open, &node.children) {
                push(rows, children, (Some(index), level + 1), expanded);
            }
        }
    }
    let mut rows = Vec::new();
    push(&mut rows, roots, (None, 0), expanded);
    rows
}

/// A key the tree acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    Down,
    Up,
    Right,
    Left,
    Home,
    End,
    /// `*`.
    ExpandSiblings,
    /// A printable character.
    Find(char),
    /// Enter or Space.
    Select,
    ShiftDown,
    ShiftUp,
    /// Shift+Space.
    SelectRange,
    /// Ctrl+A.
    SelectAll,
}

/// What one press did: where the focus is now, and the parents it expanded
/// whose children are not loaded.
struct Pressed<K> {
    focus: K,
    load: Vec<K>,
}

/// Apply `press` to the tree with the focus on `focus`, changing `state`.
fn press<K: Clone + Eq + Hash>(
    roots: &[TreeNode<K>],
    state: &mut TreeState<K>,
    focus: &K,
    press: Press,
    multi: bool,
) -> Pressed<K> {
    let rows = rows(roots, &state.expanded);
    let mut pressed = Pressed {
        focus: focus.clone(),
        load: Vec::new(),
    };
    let Some(at) = rows.iter().position(|row| row.key() == focus) else {
        return pressed;
    };
    let row = &rows[at];
    let last = rows.len() - 1;
    let mut move_to = |index: usize| pressed.focus = rows[index].key().clone();
    match press {
        Press::Down => move_to((at + 1).min(last)),
        Press::Up => move_to(at.saturating_sub(1)),
        Press::Home => move_to(0),
        Press::End => move_to(last),
        Press::Right if row.node.is_parent() && !row.expanded => {
            expand(state, row.node, &mut pressed.load);
        }
        Press::Right => {
            if rows.get(at + 1).is_some_and(|next| next.parent == Some(at)) {
                move_to(at + 1);
            }
        }
        Press::Left if row.expanded => {
            state.expanded.remove(row.key());
        }
        Press::Left => {
            if let Some(parent) = row.parent {
                move_to(parent);
            }
        }
        Press::ExpandSiblings => {
            for sibling in rows.iter().filter(|other| other.parent == row.parent) {
                if sibling.node.is_parent() && !sibling.expanded {
                    expand(state, sibling.node, &mut pressed.load);
                }
            }
        }
        Press::Find(character) => {
            if let Some(index) = next_starting_with(&rows, at, character) {
                move_to(index);
            }
        }
        Press::Select => select(state, row.key(), multi),
        Press::ShiftDown | Press::ShiftUp if multi => {
            let index = if press == Press::ShiftDown {
                (at + 1).min(last)
            } else {
                at.saturating_sub(1)
            };
            if index != at {
                move_to(index);
                select(state, rows[index].key(), true);
            }
        }
        Press::SelectRange if multi => {
            let from = state
                .anchor
                .as_ref()
                .and_then(|anchor| rows.iter().position(|row| row.key() == anchor))
                .unwrap_or(at);
            for row in &rows[from.min(at)..=from.max(at)] {
                state.selected.insert(row.key().clone());
            }
        }
        Press::SelectAll if multi => {
            if rows.iter().all(|row| state.selected.contains(row.key())) {
                for row in &rows {
                    state.selected.remove(row.key());
                }
            } else {
                state.selected.extend(rows.iter().map(|row| row.key().clone()));
            }
        }
        Press::ShiftDown | Press::ShiftUp | Press::SelectRange | Press::SelectAll => {}
    }
    pressed
}

/// Expand `parent`, and ask for its children when they are not loaded.
pub(super) fn expand<K: Clone + Eq + Hash>(
    state: &mut TreeState<K>,
    parent: &TreeNode<K>,
    load: &mut Vec<K>,
) {
    state.expanded.insert(parent.key.clone());
    if parent.children == Children::NotLoaded {
        load.push(parent.key.clone());
    }
}

/// Select `key`: alone in a single-select tree; in a multi-select tree,
/// select or unselect it and keep the rest. It becomes the anchor.
fn select<K: Clone + Eq + Hash>(state: &mut TreeState<K>, key: &K, multi: bool) {
    if !multi {
        state.selected.clear();
        state.selected.insert(key.clone());
    } else if !state.selected.remove(key) {
        state.selected.insert(key.clone());
    }
    state.anchor = Some(key.clone());
}

/// The next visible node after `at`, wrapping round to `at` itself, whose
/// words start with `character`, ignoring case.
fn next_starting_with<K>(rows: &[Row<'_, K>], at: usize, character: char) -> Option<usize> {
    let wanted: String = character.to_lowercase().collect();
    (1..=rows.len())
        .map(|step| (at + step) % rows.len())
        .find(|index| rows[*index].node.words.to_lowercase().starts_with(&wanted))
}

/// This frame's presses the tree acts on, in order: the keys, then the
/// typed characters.
fn presses(ui: &Ui, multi: bool) -> Vec<Press> {
    let mut presses: Vec<Press> = keys::pressed(ui)
        .into_iter()
        .filter_map(|(key, modifiers)| {
            let command =
                (modifiers.ctrl || modifiers.command) && !modifiers.shift && !modifiers.alt;
            if command {
                return (key == Key::A && multi).then_some(Press::SelectAll);
            }
            if modifiers.shift_only() {
                return match key {
                    Key::ArrowDown => Some(Press::ShiftDown),
                    Key::ArrowUp => Some(Press::ShiftUp),
                    Key::Space => Some(Press::SelectRange),
                    _ => None,
                };
            }
            if !modifiers.is_none() {
                return None;
            }
            match key {
                Key::ArrowDown => Some(Press::Down),
                Key::ArrowUp => Some(Press::Up),
                Key::ArrowRight => Some(Press::Right),
                Key::ArrowLeft => Some(Press::Left),
                Key::Home => Some(Press::Home),
                Key::End => Some(Press::End),
                Key::Enter | Key::Space => Some(Press::Select),
                _ => None,
            }
        })
        .collect();
    presses.extend(keys::typed(ui).into_iter().map(|typed| match typed {
        '*' => Press::ExpandSiblings,
        other => Press::Find(other),
    }));
    presses
}

/// The key of the visible node that has the focus, if any.
fn focused_key<K: Clone + Eq + Hash>(
    ui: &Ui,
    roots: &[TreeNode<K>],
    expanded: &HashSet<K>,
    node_id: &dyn Fn(&K) -> Id,
) -> Option<K> {
    rows(roots, expanded)
        .iter()
        .find(|row| ui.memory(|memory| memory.has_focus(node_id(row.key()))))
        .map(|row| row.key().clone())
}

/// The key of the one node Tab reaches: the focused node; else the first
/// selected node in the tree's order, when it is visible; else the first
/// node.
fn tab_stop<K: Clone + Eq + Hash>(
    ui: &Ui,
    roots: &[TreeNode<K>],
    rows: &[Row<'_, K>],
    selected: &HashSet<K>,
    node_id: &dyn Fn(&K) -> Id,
) -> K {
    let focused = rows.iter().find(|row| ui.memory(|memory| memory.has_focus(node_id(row.key()))));
    let first_selected =
        || first_selected(roots, selected).and_then(|key| rows.iter().find(|row| row.key() == key));
    focused.or_else(first_selected).unwrap_or(&rows[0]).key().clone()
}

/// The first selected node in the tree's order, shown or hidden.
fn first_selected<'n, K: Eq + Hash>(
    nodes: &'n [TreeNode<K>],
    selected: &HashSet<K>,
) -> Option<&'n K> {
    nodes.iter().find_map(|node| {
        if selected.contains(&node.key) {
            return Some(&node.key);
        }
        match &node.children {
            Children::Loaded(children) => first_selected(children, selected),
            Children::None | Children::NotLoaded => None,
        }
    })
}

/// A click on a node.
enum Click<K> {
    /// On its chevron: expand or collapse it.
    Chevron(K),
    /// On its words: focus and select it.
    Words(K),
}

/// The words a tree or treegrid shows besides the nodes'.
pub(super) struct Words<'a> {
    /// Describes a parent waiting for its children.
    pub(super) loading: &'a str,
    /// Describes an expanded parent with no children.
    pub(super) empty: &'a str,
}

/// What drawing the nodes reads and reports.
struct Drawing<'d, 'a, K> {
    node_id: &'d dyn Fn(&K) -> Id,
    state: &'d TreeState<K>,
    stop: K,
    words: Words<'a>,
    p: Palette,
    clicked: Option<Click<K>>,
}

/// Draw the next of `rows` at `level`, each expanded parent's children in a
/// group after it. The rows are in the order the tree shows them, so a
/// deeper row starts a group.
fn draw_rows<K: Clone + Eq + Hash>(
    ui: &mut Ui,
    rows: &mut Peekable<slice::Iter<'_, Row<'_, K>>>,
    level: usize,
    drawing: &mut Drawing<'_, '_, K>,
) {
    while let Some(row) = rows.next_if(|row| row.level == level) {
        let response = draw_row(ui, row, drawing);
        if row.node.shows_empty(row.expanded) {
            draw_empty(ui, level + 1, drawing.words.empty, drawing.p);
        }
        let children = rows.peek().filter(|next| next.level > level).map(|child| child.set_size);
        if let Some(count) = children {
            let group = UiBuilder::new()
                .accessibility_role(Role::Group)
                .accessibility_parent(response.id);
            let shown = ui.scope_with_bounds(group, |ui| {
                draw_rows(ui, rows, level + 1, drawing);
            });
            ui.ctx().accesskit_node_builder(shown.response.id, |group| {
                group.set_size_of_set(count);
            });
        }
    }
}

/// How far a node's chevron column is indented at `level`, from where the
/// row's contents start: one [`foundations::SPACE_4`] for each level.
#[allow(clippy::cast_precision_loss)]
fn indent(level: usize) -> f32 {
    // A tree is never deep enough for a level to lose precision as a float.
    level as f32 * foundations::SPACE_4
}

/// Where a node's words start at `level`, from where the row's contents
/// start: after the chevron column.
pub(super) fn words_start(level: usize) -> f32 {
    indent(level) + foundations::TEXT_SMALL + foundations::SPACE_2
}

/// Draw one node's row and say what it is to assistive technology.
fn draw_row<K: Clone + Eq + Hash>(
    ui: &mut Ui,
    row: &Row<'_, K>,
    drawing: &mut Drawing<'_, '_, K>,
) -> Response {
    let p = drawing.p;
    let node = row.node;
    let width = ui.available_width();
    // The row's contents start after its inline padding.
    let words_at = foundations::SPACE_2 + words_start(row.level);
    let foundations::TextBlock {
        galley,
        height: lines,
    } = foundations::text_block(
        ui,
        &node.words,
        egui::FontId::proportional(foundations::TEXT_BASE),
        p.ink,
        (width - words_at - foundations::SPACE_2).max(0.0),
    );
    let height = (lines + foundations::SPACE_1 * 2.0).max(foundations::target_size(ui));
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    // One node is the Tab stop; the tree moves the focus between the rest.
    let sense = if node.key == drawing.stop {
        Sense::click()
    } else {
        Sense::CLICK
    };
    let response = ui.interact(rect, (drawing.node_id)(&node.key), sense);
    let selected = drawing.state.selected.contains(&node.key);
    response.widget_info(|| WidgetInfo::labeled(Role::TreeItem, true, &node.words));
    ui.ctx().accesskit_node_builder(response.id, |item| {
        row.describe(item, selected, &drawing.words);
    });
    if response.clicked_by(egui::PointerButton::Primary) {
        let on_chevron = response
            .interact_pointer_pos()
            .is_some_and(|at| row.toggles_at(at.x, rect.left() + words_at));
        drawing.clicked = Some(if on_chevron {
            Click::Chevron(node.key.clone())
        } else {
            Click::Words(node.key.clone())
        });
    }
    if ui.is_rect_visible(rect) {
        let painter = full_opacity(ui);
        if selected {
            painter.rect_filled(rect, 0.0, p.selected);
            let cue = Rect::from_min_size(rect.min, egui::vec2(foundations::CUE_WIDTH, height));
            painter.rect_filled(cue, 0.0, p.accent);
        } else if response.hovered() {
            painter.rect_filled(rect, 0.0, p.hover);
        }
        let left = rect.left() + foundations::SPACE_2;
        row.paint_toggle(ui, &painter, left, rect.center().y, p);
        painter.galley(
            egui::pos2(rect.left() + words_at, rect.center().y - lines / 2.0),
            galley,
            p.ink,
        );
        if response.has_focus() {
            atoms::focus_inside(&painter, rect, 0.0, p.focus);
        }
    }
    response
}

/// Draw `words` under an expanded parent with no children, indented as a
/// child at `level`.
fn draw_empty(ui: &mut Ui, level: usize, words: &str, p: Palette) {
    let font = egui::FontId::proportional(foundations::TEXT_SMALL);
    let line = foundations::TEXT_SMALL * foundations::LINE_HEIGHT;
    let galley = ui.painter().layout_no_wrap(words.to_owned(), font, p.muted);
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), line + foundations::SPACE_1 * 2.0),
        Sense::hover(),
    );
    let left = rect.left() + foundations::SPACE_2 + words_start(level);
    let at = egui::pos2(left, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, p.muted);
}

/// Apply a click after the nodes are drawn, with the focus on `focused`
/// when the frame began. Returns the parents expanded
/// whose children are not loaded.
fn apply_click<K: Clone + Eq + Hash>(
    ui: &Ui,
    roots: &[TreeNode<K>],
    state: &mut TreeState<K>,
    click: Click<K>,
    focused: Option<K>,
    multi: bool,
    node_id: &dyn Fn(&K) -> Id,
) -> Vec<K> {
    let mut load = Vec::new();
    match click {
        Click::Words(key) => {
            select(state, &key, multi);
            ui.memory_mut(|memory| memory.request_focus(node_id(&key)));
        }
        // The click surrendered the focus; give it back to the node that
        // held it, or to the parent when collapsing hides that node.
        Click::Chevron(key) if state.expanded.contains(&key) => {
            let hides_focus = focused.as_ref().is_some_and(|focused| {
                let rows = rows(roots, &state.expanded);
                is_inside(&rows, focused, &key)
            });
            state.expanded.remove(&key);
            let to = if hides_focus { Some(key) } else { focused };
            if let Some(to) = to {
                ui.memory_mut(|memory| memory.request_focus(node_id(&to)));
            }
        }
        Click::Chevron(key) => {
            if let Some(row) = rows(roots, &state.expanded).iter().find(|row| *row.key() == key) {
                expand(state, row.node, &mut load);
            }
            if let Some(focused) = focused {
                ui.memory_mut(|memory| memory.request_focus(node_id(&focused)));
            }
        }
    }
    load
}

/// Whether the visible node `key` is inside `parent`.
pub(super) fn is_inside<K: Eq>(rows: &[Row<'_, K>], key: &K, parent: &K) -> bool {
    let mut at = rows.iter().position(|row| row.key() == key);
    while let Some(index) = at {
        at = rows[index].parent;
        if at.is_some_and(|up| rows[up].key() == parent) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{Children, Press, TreeNode, TreeState, Words, is_inside, press, rows, words_start};
    use egui::accesskit::{Node, Role};

    /// Fruit (Apple, Berry (Blue, Rasp)), Grain (not loaded), Herb (no
    /// children), Nut.
    fn tree() -> Vec<TreeNode<u32>> {
        vec![
            TreeNode::parent(
                1,
                "Fruit",
                vec![
                    TreeNode::end(2, "Apple"),
                    TreeNode::parent(
                        3,
                        "Berry",
                        vec![TreeNode::end(4, "Blue"), TreeNode::end(5, "Rasp")],
                    ),
                ],
            ),
            TreeNode::not_loaded(6, "Grain"),
            TreeNode::parent(7, "Herb", Vec::new()),
            TreeNode::end(8, "Nut"),
        ]
    }

    fn state(expanded: &[u32], selected: &[u32]) -> TreeState<u32> {
        TreeState {
            expanded: expanded.iter().copied().collect(),
            selected: selected.iter().copied().collect(),
            anchor: None,
        }
    }

    fn keys(roots: &[TreeNode<u32>], state: &TreeState<u32>) -> Vec<u32> {
        rows(roots, &state.expanded).iter().map(|row| row.node.key).collect()
    }

    /// The focus after `presses` from `focus`, single-select.
    fn after(state: &mut TreeState<u32>, focus: u32, presses: &[Press]) -> u32 {
        let roots = tree();
        presses
            .iter()
            .fold(focus, |focus, each| press(&roots, state, &focus, *each, false).focus)
    }

    fn sorted(state: &TreeState<u32>) -> Vec<u32> {
        let mut selected: Vec<u32> = state.selected.iter().copied().collect();
        selected.sort_unstable();
        selected
    }

    #[test]
    fn visible_rows_are_the_top_level_and_expanded_loaded_children() {
        let roots = tree();
        assert_eq!(keys(&roots, &state(&[], &[])), [1, 6, 7, 8]);
        assert_eq!(keys(&roots, &state(&[1], &[])), [1, 2, 3, 6, 7, 8]);
        assert_eq!(keys(&roots, &state(&[1, 3, 6], &[])), [1, 2, 3, 4, 5, 6, 7, 8]);
        // A collapsed parent hides an expanded child.
        assert_eq!(keys(&roots, &state(&[3], &[])), [1, 6, 7, 8]);
    }

    #[test]
    fn a_row_knows_its_parent_level_position_and_set_size() {
        let roots = tree();
        let expanded = state(&[1, 3], &[]).expanded;
        let rows = rows(&roots, &expanded);
        let rasp = &rows[4];
        assert_eq!(rasp.node.key, 5);
        assert_eq!((rasp.level, rasp.position, rasp.set_size), (2, 1, 2));
        assert_eq!((rows[5].level, rows[5].position, rows[5].set_size), (0, 1, 4));
        assert_eq!(rasp.parent.map(|at| rows[at].node.key), Some(3));
        assert!(rows[0].expanded && !rows[5].expanded);
        assert!(is_inside(&rows, &5, &1));
        assert!(!is_inside(&rows, &1, &5));
    }

    #[test]
    fn a_row_describes_its_place_and_state() {
        let roots = tree();
        let expanded = state(&[6, 7], &[]).expanded;
        let rows = rows(&roots, &expanded);
        let words = Words {
            loading: "Loading",
            empty: "Empty",
        };
        let describe = |at: usize, selected| {
            let mut node = Node::new(Role::TreeItem);
            rows[at].describe(&mut node, selected, &words);
            node
        };
        let states: Vec<_> = (0..rows.len())
            .map(|at| {
                let node = describe(at, false);
                let description = node.description().map(str::to_owned);
                (node.is_expanded(), node.is_busy(), description)
            })
            .collect();
        assert_eq!(
            states,
            [
                (Some(false), false, None),
                (Some(true), true, Some("Loading".to_owned())),
                (Some(true), false, Some("Empty".to_owned())),
                (None, false, None),
            ],
            "collapsed, busy, empty and end nodes"
        );
        let nut = describe(3, true);
        assert_eq!(
            (nut.level(), nut.position_in_set(), nut.size_of_set()),
            (Some(0), Some(3), Some(4))
        );
        assert_eq!(nut.is_selected(), Some(true));
        assert_eq!(describe(3, false).is_selected(), Some(false));
    }

    #[test]
    fn a_parent_toggles_before_its_words_and_an_end_node_nowhere() {
        let roots = tree();
        let rows = rows(&roots, &state(&[], &[]).expanded);
        let (parent, end) = (&rows[0], &rows[3]);
        let words = words_start(parent.level);
        assert!(parent.toggles_at(words - 0.5, words));
        assert!(!parent.toggles_at(words, words));
        assert!(!parent.toggles_at(words + 0.5, words));
        assert!(!end.toggles_at(words - 0.5, words));
    }

    #[test]
    fn down_and_up_move_between_visible_nodes_and_stop_at_the_ends() {
        let mut state = state(&[1], &[]);
        assert_eq!(after(&mut state, 1, &[Press::Down, Press::Down]), 3);
        assert_eq!(after(&mut state, 8, &[Press::Down]), 8);
        assert_eq!(after(&mut state, 1, &[Press::Up]), 1);
        assert_eq!(after(&mut state, 6, &[Press::Up]), 3);
        assert_eq!(after(&mut state, 6, &[Press::Home]), 1);
        assert_eq!(after(&mut state, 1, &[Press::End]), 8);
        assert_eq!(sorted(&state), Vec::<u32>::new(), "moving selects nothing");
    }

    #[test]
    fn right_expands_then_moves_to_the_first_child() {
        let mut state = state(&[], &[]);
        assert_eq!(after(&mut state, 1, &[Press::Right]), 1);
        assert!(state.expanded.contains(&1));
        assert_eq!(after(&mut state, 1, &[Press::Right]), 2);
        assert_eq!(after(&mut state, 2, &[Press::Right]), 2, "an end node");
    }

    #[test]
    fn right_on_an_empty_or_busy_parent_stays() {
        let mut state = state(&[6, 7], &[]);
        assert_eq!(after(&mut state, 6, &[Press::Right]), 6);
        assert_eq!(after(&mut state, 7, &[Press::Right]), 7);
    }

    #[test]
    fn expanding_a_parent_not_loaded_asks_for_its_children() {
        let roots = tree();
        let mut state = state(&[], &[]);
        let pressed = press(&roots, &mut state, &6, Press::Right, false);
        assert_eq!(pressed.load, [6]);
        assert_eq!(pressed.focus, 6);
        let again = press(&roots, &mut state, &6, Press::Right, false);
        assert_eq!(again.load, [] as [u32; 0], "busy: it waits");
        let loaded = press(&roots, &mut state, &1, Press::Right, false);
        assert_eq!(loaded.load, [] as [u32; 0]);
    }

    #[test]
    fn left_collapses_then_moves_to_the_parent() {
        let mut state = state(&[1, 3], &[4]);
        assert_eq!(after(&mut state, 4, &[Press::Left]), 3);
        assert_eq!(after(&mut state, 3, &[Press::Left]), 3);
        assert!(!state.expanded.contains(&3));
        assert_eq!(after(&mut state, 3, &[Press::Left]), 1);
        assert_eq!(after(&mut state, 8, &[Press::Left]), 8, "a top-level end node");
        assert_eq!(sorted(&state), [4], "collapsing keeps the hidden selection");
    }

    #[test]
    fn star_expands_every_collapsed_sibling_and_keeps_the_focus() {
        let roots = tree();
        let mut state = state(&[], &[]);
        let pressed = press(&roots, &mut state, &8, Press::ExpandSiblings, false);
        assert_eq!(pressed.focus, 8);
        assert_eq!(pressed.load, [6]);
        let mut expanded: Vec<u32> = state.expanded.iter().copied().collect();
        expanded.sort_unstable();
        assert_eq!(expanded, [1, 6, 7], "not Berry, a level down");
    }

    #[test]
    fn a_character_finds_the_next_node_by_its_first_letter_and_wraps() {
        let mut state = state(&[1, 3], &[]);
        let find = |character| Press::Find(character);
        assert_eq!(after(&mut state, 1, &[find('b')]), 3);
        assert_eq!(after(&mut state, 3, &[find('B')]), 4);
        assert_eq!(after(&mut state, 4, &[find('b')]), 3, "wraps");
        assert_eq!(after(&mut state, 1, &[find('f')]), 1, "only itself");
        assert_eq!(after(&mut state, 1, &[find('z')]), 1);
    }

    #[test]
    fn single_select_selects_the_focused_node_alone() {
        let mut state = state(&[1], &[8]);
        after(&mut state, 2, &[Press::Select]);
        assert_eq!(sorted(&state), [2]);
        after(&mut state, 2, &[Press::Select]);
        assert_eq!(sorted(&state), [2], "Enter again keeps it selected");
        after(&mut state, 2, &[Press::ShiftDown, Press::SelectAll, Press::SelectRange]);
        assert_eq!(sorted(&state), [2], "multi-select keys do nothing");
    }

    #[test]
    fn multi_select_toggles_and_keeps_the_rest() {
        let roots = tree();
        let mut state = state(&[], &[8]);
        press(&roots, &mut state, &1, Press::Select, true);
        assert_eq!(sorted(&state), [1, 8]);
        press(&roots, &mut state, &1, Press::Select, true);
        assert_eq!(sorted(&state), [8]);
    }

    #[test]
    fn shift_arrows_move_and_toggle_the_node_they_reach() {
        let roots = tree();
        let mut state = state(&[], &[7]);
        let moved = press(&roots, &mut state, &1, Press::ShiftDown, true);
        assert_eq!(moved.focus, 6);
        let moved = press(&roots, &mut state, &6, Press::ShiftDown, true);
        assert_eq!(moved.focus, 7);
        assert_eq!(sorted(&state), [6], "Herb was selected, so it unselects");
        let moved = press(&roots, &mut state, &1, Press::ShiftUp, true);
        assert_eq!(moved.focus, 1);
        assert_eq!(sorted(&state), [6], "at the top, nothing to reach");
    }

    #[test]
    fn shift_space_selects_from_the_anchor_to_the_focus() {
        let roots = tree();
        let mut state = state(&[1], &[]);
        press(&roots, &mut state, &8, Press::Select, true);
        press(&roots, &mut state, &2, Press::SelectRange, true);
        assert_eq!(sorted(&state), [2, 3, 6, 7, 8]);
        let mut fresh = self::state(&[], &[]);
        press(&roots, &mut fresh, &6, Press::SelectRange, true);
        assert_eq!(sorted(&fresh), [6], "no anchor: the focused node");
    }

    #[test]
    fn ctrl_a_selects_every_visible_node_then_unselects_them() {
        let roots = tree();
        let mut state = state(&[], &[4]);
        press(&roots, &mut state, &1, Press::SelectAll, true);
        assert_eq!(sorted(&state), [1, 4, 6, 7, 8]);
        press(&roots, &mut state, &1, Press::SelectAll, true);
        assert_eq!(sorted(&state), [4], "the hidden node keeps its selection");
    }

    #[test]
    fn an_end_node_has_no_children_and_does_not_expand() {
        let roots = tree();
        assert_eq!(roots[3].children, Children::None);
        let mut state = state(&[8], &[]);
        assert!(!rows(&roots, &state.expanded)[3].expanded);
        assert_eq!(after(&mut state, 8, &[Press::Right]), 8);
    }
}
