//! Words told to assistive technology alone.

use egui::{Role, accesskit};

/// Make `node` a polite, atomic status that assistive technology announces
/// as `text` whenever `text` changes.
pub(crate) fn announce(node: &mut accesskit::Node, text: &str) {
    node.set_role(Role::Status);
    node.set_label(text);
    node.set_live(accesskit::Live::Polite);
    node.set_live_atomic();
}
