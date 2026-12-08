//! The accessibility nodes that have no place on screen.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{AccessKitNode, NodeT as _};

/// Each node in `harness`'s accessibility tree that has no finite bounds
/// with a width and a height, as its role, name and bounds. A screen reader
/// shows and reaches a node by its bounds, and egui writes them only for
/// widgets that can take the focus, so a region, group or list drawn with a
/// plain `Ui` scope would have none. The nodes platforms skip, egui's
/// unnamed containers and panels, and an empty text input's text run, which
/// has no width, are left out.
pub fn placeless<State>(harness: &Harness<'_, State>) -> Vec<String> {
    let mut found = Vec::new();
    for child in harness.root().accesskit_node().children() {
        walk(&child, &mut found);
    }
    found
}

fn walk(node: &AccessKitNode<'_>, found: &mut Vec<String>) {
    let bounds = node.raw_bounds();
    let sized = bounds.is_some_and(|rect| {
        [rect.x0, rect.y0, rect.x1, rect.y1].iter().all(|v| v.is_finite())
            && rect.x1 > rect.x0
            && rect.y1 > rect.y0
    });
    let skipped = matches!(node.role(), Role::GenericContainer | Role::Pane | Role::TextRun);
    if !sized && !skipped {
        found.push(format!("{:?} {:?} {bounds:?}", node.role(), node.label()));
    }
    for child in node.children() {
        walk(&child, found);
    }
}
