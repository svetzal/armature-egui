//! A gallery of the components: run `cargo run --example gallery`.
//!
//! The gallery owns its records, query, selection and theme, as an
//! application does, and applies what each component reports.

use armature_egui::foundations::{self, Theme};
use armature_egui::molecules::{self, Field, ThemeSwitchLabels, Tone};
use armature_egui::templates::{ListInspector, ListInspectorIntent, ListItem};
use egui::ThemePreference;

struct Record {
    id: u32,
    name: &'static str,
    group: &'static str,
    note: &'static str,
}

const RECORDS: [Record; 8] = [
    Record {
        id: 1,
        name: "Alder",
        group: "Deciduous",
        note: "Grows on wet ground.",
    },
    Record {
        id: 2,
        name: "Birch",
        group: "Deciduous",
        note: "A pioneer on open land.",
    },
    Record {
        id: 3,
        name: "Cedar",
        group: "Evergreen",
        note: "Scented, rot-resistant wood.",
    },
    Record {
        id: 4,
        name: "Douglas fir",
        group: "Evergreen",
        note: "Tall, with soft needles.",
    },
    Record {
        id: 5,
        name: "Elm",
        group: "Deciduous",
        note: "Wide, vase-shaped crown.",
    },
    Record {
        id: 6,
        name: "Hemlock",
        group: "Evergreen",
        note: "Grows well in shade.",
    },
    Record {
        id: 7,
        name: "Maple",
        group: "Deciduous",
        note: "Bright colour in autumn.",
    },
    Record {
        id: 8,
        name: "Spruce",
        group: "Evergreen",
        note: "Sharp, square needles.",
    },
];

#[derive(Default)]
struct Gallery {
    theme: ThemePreference,
    name: String,
    query: String,
    selected: Option<u32>,
}

impl Gallery {
    fn matches(&self) -> Vec<ListItem<'static, u32>> {
        let needle = self.query.to_lowercase();
        RECORDS
            .iter()
            .filter(|record| {
                record.name.to_lowercase().contains(&needle)
                    || record.group.to_lowercase().contains(&needle)
            })
            .map(|record| ListItem {
                key: record.id,
                label: record.name,
                secondary: Some(record.group),
            })
            .collect()
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            molecules::heading(ui, "Armature for egui", Some("Components and their states."));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let labels = ThemeSwitchLabels::default();
                if let Some(theme) = molecules::theme_switch(ui, self.theme, &labels) {
                    self.theme = theme;
                    ui.ctx().set_theme(theme);
                }
            });
        });
        ui.add_space(foundations::SPACE_4);
        ui.columns(2, |columns| {
            columns[0].set_max_width(320.0);
            let error = self.name.trim().is_empty().then_some("Enter a name.");
            columns[0].add(
                Field::new("name", "Name", &mut self.name)
                    .hint("The name people use for it.")
                    .placeholder("Alder")
                    .error(error),
            );
            for (tone, title, body) in [
                (Tone::Neutral, "Guidance", "Search by name or by group."),
                (Tone::Success, "Saved", "Your changes are saved."),
                (Tone::Warning, "Check the dates", "Two records end before they start."),
                (Tone::Error, "Not saved", "The file is read only."),
            ] {
                molecules::notice(&mut columns[1], tone, Some(title), |ui| ui.label(body));
            }
        });
    }

    fn records(&mut self, ui: &mut egui::Ui) {
        let items = self.matches();
        let selected = RECORDS.iter().find(|record| Some(record.id) == self.selected);
        let intent = ListInspector::new("records", "Tree details")
            .search_label("Search trees")
            .no_matches("No matching trees", "No tree matches this search.")
            .show(ui, &self.query, &items, self.selected.as_ref(), |ui| match selected {
                Some(record) => {
                    ui.label(record.name);
                    ui.label(record.note);
                }
                None => {
                    ui.label("Select a tree to see its details.");
                }
            });
        match intent {
            Some(ListInspectorIntent::QueryChanged(query)) => self.query = query,
            Some(ListInspectorIntent::Selected(id)) => self.selected = Some(id),
            Some(ListInspectorIntent::ClearSearch) => self.query.clear(),
            None => {}
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.controls(ui);
            ui.separator();
            self.records(ui);
        });
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Armature for egui",
        eframe::NativeOptions::default(),
        Box::new(|creation| {
            foundations::install(&creation.egui_ctx, Theme::default());
            Ok(Box::<Gallery>::default())
        }),
    )
}
