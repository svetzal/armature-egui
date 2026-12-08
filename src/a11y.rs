//! What egui leaves out of the accessibility tree, filled in.

use egui::{InnerResponse, Rect, Ui, UiBuilder, accesskit};

/// A scope whose accessibility node knows where it is.
pub(crate) trait BoundedScope {
    /// [`Ui::scope_builder`], then the scope's node takes the rectangle the
    /// scope used as its bounds. egui gives a widget's node its bounds but
    /// not a `Ui`'s, so a group, region or row would have none, and a screen
    /// reader could not show or reach it on screen. See [`bounds`].
    fn scope_with_bounds<R>(
        &mut self,
        builder: UiBuilder,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R>;
}

impl BoundedScope for Ui {
    fn scope_with_bounds<R>(
        &mut self,
        builder: UiBuilder,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let shown = self.scope_builder(builder, add);
        let bounds = bounds(shown.response.rect);
        self.ctx()
            .accesskit_node_builder(shown.response.id, |node| node.set_bounds(bounds));
        shown
    }
}

/// Make the modal or popup layer `ui` is drawn in a plain container to
/// assistive technology. egui gives the layer a dialog node of its own, with
/// no name and no bounds, around the dialog, menu or list drawn in it, so a
/// screen reader would meet a nameless dialog first.
pub(crate) fn plain_layer(ui: &Ui) {
    let layer = ui
        .stack()
        .iter()
        .find(|frame| matches!(frame.kind(), Some(egui::UiKind::Modal | egui::UiKind::Popup)));
    if let Some(layer) = layer {
        ui.ctx().accesskit_node_builder(layer.unique_id, |node| {
            node.set_role(accesskit::Role::GenericContainer);
        });
    }
}

/// `rect` as an accessibility node's bounds. egui writes bounds only for a
/// widget that can take the focus, so any other node that should be found on
/// screen, such as a scope or a table cell, needs them written.
pub(crate) fn bounds(rect: Rect) -> accesskit::Rect {
    accesskit::Rect {
        x0: rect.min.x.into(),
        y0: rect.min.y.into(),
        x1: rect.max.x.into(),
        y1: rect.max.y.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::BoundedScope as _;
    use egui::{UiBuilder, accesskit::Role};
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT as _, Queryable as _};

    #[test]
    fn a_scope_node_has_the_bounds_of_the_rectangle_it_used() {
        let harness = Harness::new_ui(|ui| {
            ui.add_space(30.0);
            let group = UiBuilder::new().accessibility_role(Role::Group);
            ui.scope_with_bounds(group, |ui| ui.label("Inside"));
        });
        let group = harness.get_by_role(Role::Group);
        let bounds = group.accesskit_node().data().bounds().expect("bounds");
        let label = harness.get_by_label("Inside").rect();
        assert_eq!(bounds.y0, f64::from(label.min.y));
        assert_eq!(bounds.y1, f64::from(label.max.y));
        assert!(bounds.y0 >= 30.0, "below the space, at {}", bounds.y0);
    }
}
