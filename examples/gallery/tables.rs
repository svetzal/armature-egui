//! Two compositions with native Tab order. The inspector in gallery.rs uses a grid.
use armature_egui::atoms::{self, ButtonVariant, Input, Paragraph};
use armature_egui::foundations;
use armature_egui::molecules::{TableFrame, TableHeading};
use armature_egui::organisms::{SortDirection, cell_text};
use egui::{Key, Ui};

pub fn simple(ui: &mut Ui) {
    let headings = [TableHeading::new("Name"), TableHeading::new("Group")];
    TableFrame::new("trees", "Trees", &headings).show(ui, &["Alder", "Cedar"], |ui, name, col| {
        cell_text(
            ui,
            match (col, *name) {
                (0, name) => name,
                (_, "Alder") => "Deciduous",
                _ => "Evergreen",
            },
        )
    });
}

#[derive(Default)]
struct Note {
    draft: String,
    saved: Option<String>,
}

impl Note {
    fn form(&mut self, ui: &mut Ui, name: &str) {
        armature_egui::layouts::cluster(ui, |ui| {
            let label = atoms::label(ui, &format!("Note for {name}"));
            let size = egui::vec2(154.0, foundations::control_height(ui));
            let input = ui
                .allocate_ui(size, |ui| {
                    ui.add(Input::new("note", &mut self.draft).labelled_by(label.id))
                })
                .inner;
            let enter = input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if atoms::button(ui, "Save note", ButtonVariant::Primary).clicked() || enter {
                self.saved = Some(self.draft.clone());
            }
        });
        if let Some(saved) = &self.saved {
            let words = format!("Saved for {name}: {saved}");
            let status = ui.add(Paragraph::new(&words));
            ui.ctx().accesskit_node_builder(status.id, |node| {
                node.set_role(egui::Role::Status);
                node.set_label(words);
                node.set_live(egui::accesskit::Live::Polite);
                node.set_live_atomic();
            });
        }
    }
}

#[derive(Default)]
pub struct Notes {
    order: SortDirection,
    open: [bool; 2],
    entries: [Note; 2],
    followed: Option<&'static str>,
}

impl Notes {
    pub fn show(&mut self, ui: &mut Ui) {
        let names = ["Alder", "Birch", "Cedar"];
        let mut rows = [0, 1, 2];
        if self.order == SortDirection::Descending {
            rows.reverse();
        }
        let mut headings = vec![TableHeading::new("Name").row_label().sort_key("name")];
        if ui.available_width() > 512.0 {
            headings.push(TableHeading::new("Access"));
        }
        headings.push(TableHeading::new("Actions"));
        let mut toggle = None;
        let sort = TableFrame::new("notes", "Field notes", &headings)
            .sort("name", self.order)
            .show_with_details(
                ui,
                &rows,
                |&key| self.open.get(key).copied(),
                |ui, &key, col, detail| {
                    let name = names[key];
                    if col == 0 {
                        let link = atoms::link(ui, name);
                        if link.clicked() {
                            self.followed = Some(name);
                        }
                        Some(link)
                    } else if col + 1 == headings.len() {
                        let button = detail?.disclosure(ui, &format!("Notes for {name}"));
                        if button.clicked() {
                            toggle = Some(key);
                        }
                        Some(button)
                    } else {
                        cell_text(ui, if detail.is_some() { "Editor" } else { "Reader" })
                    }
                },
                |ui, &key| self.entries[key].form(ui, names[key]),
            );
        if let Some(key) = toggle {
            self.open[key] = !self.open[key];
        }
        if sort.as_deref() == Some("name") {
            self.order = match self.order {
                SortDirection::Ascending => SortDirection::Descending,
                SortDirection::Descending => SortDirection::Ascending,
            };
        }
        if let Some(name) = self.followed {
            ui.add_space(foundations::SPACE_2);
            ui.add(Paragraph::new(&format!("Viewing {name}.")));
        }
    }
}
