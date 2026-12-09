//! Where the focus is, read from the accessibility tree.

// Each test binary includes this file and uses only some of its helpers.
#![allow(dead_code)]

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _, by};
use egui_kittest::{Harness, Node};

/// The node that has the focus, if any.
pub fn focused<'h, State>(harness: &'h Harness<'_, State>) -> Option<Node<'h>> {
    harness.query_all(by()).find(Node::is_focused)
}

/// The name of the node that has the focus.
pub fn focused_label<State>(harness: &Harness<'_, State>) -> Option<String> {
    focused(harness).and_then(|node| node.accesskit_node().label())
}

/// The name of the node that has the focus, when it has `role`.
pub fn focused_label_with_role<State>(harness: &Harness<'_, State>, role: Role) -> Option<String> {
    focused(harness)
        .filter(|node| node.accesskit_node().role() == role)
        .and_then(|node| node.accesskit_node().label())
}
