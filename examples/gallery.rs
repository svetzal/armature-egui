//! A gallery of the components: run `cargo run --example gallery`. Set
//! `ARMATURE_GALLERY_BACKGROUND=1` to open it without taking the focus.
//!
//! The gallery owns its records, query, selection and theme, as an
//! application does, and applies what each component reports.

#[path = "gallery/tables.rs"]
mod tables;

use armature_egui::atoms::{
    self, Button, ButtonVariant, InputType, MenuItem, Meter, Paragraph, Progress, Spinner,
    Timestamp, TimestampFormat, TimestampWords, Tone, link, status,
};
use armature_egui::dates::{self, Date, Month};
use armature_egui::foundations;
#[cfg(not(test))]
use armature_egui::foundations::Theme;
use armature_egui::icons::Icon;
use armature_egui::layouts::ResizableSplit;
use armature_egui::molecules::Pagination;
use armature_egui::molecules::{
    self, CheckboxField, ConfirmDialog, ConfirmIntent, Field, Identifier, Message,
    MultiSelectField, PageHeading, RadioGroup, RadioLayout, RadioOption, RecordHeader, SelectField,
    SliderField, StepList, StepListState, StepState, SwitchField, ThemeSwitchLabels, Trace,
    collapsible, facts, page_heading, record_header,
};
use armature_egui::organisms::{
    ActionMenu, Calendar, Column, DatePicker, Density, DropZone, ReorderableItem, ReorderableList,
    SortDirection, cell_detail, cell_text, panel,
};
use armature_egui::organisms::{
    AttachedFile, Attachments, Children, ComboboxField, ComboboxOption, Composer, Conversation,
    Feed, FeedArticle, FeedEnd, FileState, TreeGrid, TreeNode, TreeState, TreeView,
};
use armature_egui::templates::{
    ListInspector, ListInspectorIntent, ListItem, TableInspector, TableInspectorIntent,
};
use egui::ThemePreference;
use std::time::{Duration, SystemTime};

/// 2026-09-26T14:05:09Z, the catalogue's moment, `seconds` later.
fn catalogue_moment(seconds: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_790_431_509 + seconds)
}

struct Record {
    id: u32,
    name: &'static str,
    height: u32,
    group: &'static str,
    note: &'static str,
}

const RECORDS: [Record; 8] = [
    Record {
        id: 1,
        name: "Alder",
        height: 20,
        group: "Deciduous",
        note: "Grows on wet ground.",
    },
    Record {
        id: 2,
        name: "Birch",
        height: 25,
        group: "Deciduous",
        note: "A pioneer on open land.",
    },
    Record {
        id: 3,
        name: "Cedar",
        height: 45,
        group: "Evergreen",
        note: "Scented, rot-resistant wood.",
    },
    Record {
        id: 4,
        name: "Douglas fir",
        height: 85,
        group: "Evergreen",
        note: "Tall, with soft needles.",
    },
    Record {
        id: 5,
        name: "Elm",
        height: 30,
        group: "Deciduous",
        note: "Wide, vase-shaped crown.",
    },
    Record {
        id: 6,
        name: "Hemlock",
        height: 50,
        group: "Evergreen",
        note: "Grows well in shade.",
    },
    Record {
        id: 7,
        name: "Maple",
        height: 35,
        group: "Deciduous",
        note: "Bright colour in autumn.",
    },
    Record {
        id: 8,
        name: "Spruce",
        height: 60,
        group: "Evergreen",
        note: "Sharp, square needles.",
    },
];

/// Open Armature's guidance on tones, as a link in an application would.
fn open_tones(ui: &egui::Ui) {
    ui.ctx().open_url(egui::OpenUrl::new_tab("https://hex.pm/packages/armature"));
}

/// Every glyph in the base icon set, each with its Lucide name.
fn icon_set(ui: &mut egui::Ui) {
    panel(
        ui,
        "Icons",
        |_| (),
        |ui| {
            ui.horizontal_wrapped(|ui| {
                for glyph in Icon::ALL {
                    ui.allocate_ui(egui::vec2(120.0, 24.0), |ui| {
                        ui.horizontal(|ui| {
                            atoms::icon(ui, glyph);
                            ui.label(glyph.name());
                        });
                    });
                }
            });
        },
    );
}

/// A tree's details: its header, then its facts.
fn details(ui: &mut egui::Ui, record: &Record) {
    let context = format!("T-{:03}", record.id);
    let header = RecordHeader::new(record.name).context(&context).status("Available");
    record_header(ui, &header, |_| ());
    facts(ui, |list| {
        list.text("Group", record.group);
        list.text("Height", &format!("{} m", record.height));
        list.fact("Seed source", |ui| status(ui, "Open", Tone::Success));
    });
    ui.add(Paragraph::new(record.note));
}

struct Gallery {
    theme: ThemePreference,
    name: String,
    group: usize,
    notes: String,
    accepted: bool,
    query: String,
    selected: Option<u32>,
    notes_table: tables::Notes,
    table: TableState,
    trees: Trees,
    folders: Folders,
    files: Files,
    /// The list's share of the resizable split, kept by the application.
    list_share: u8,
    progress: Progressing,
    order: Order,
    activity: Activity,
    support: Support,
    attached: Vec<Attached>,
    /// The queues in the order the gallery keeps, and what it said of the
    /// last move.
    queues: (Vec<String>, String),
    traced: Traced,
    composing: Composing,
    /// When the first relative timestamp's record was observed.
    observed_at: SystemTime,
    /// The record whose identifier shows.
    record: u32,
    /// How far the launch has got: the stage that runs, 0 to 3.
    launch: usize,
}

/// A composer's message, the messages taken, why the last one was refused,
/// and whether a reply is on its way.
#[derive(Default)]
struct Composing {
    message: String,
    taken: Vec<String>,
    error: Option<&'static str>,
    waiting: bool,
}

/// What the application keeps of a trace: whether it and each step with
/// details are open, and whether the reply is drafted.
struct Traced {
    open: bool,
    steps: [bool; 2],
    drafted: bool,
}

/// A file on its way to being sent: its key, name and how far its upload
/// has got, in percent, or `None` once it is ready.
struct Attached {
    key: u32,
    name: String,
    done: Option<f32>,
}

/// A support chat: who said what, oldest first, the reply being written,
/// and whether the log goes to the newest this frame.
struct Support {
    said: Vec<(&'static str, String)>,
    reply: String,
    to_newest: bool,
}

/// The catalogue's activity stream: entries `first` to `last` of the
/// `latest`, less the dismissed ones, and the mentions.
struct Activity {
    first: u32,
    last: u32,
    latest: u32,
    loading: Option<FeedEnd>,
    dismissed: Vec<u32>,
    mentions: Vec<u32>,
}

/// Activity entries arrive four at a time.
const FEED_PAGE: u32 = 4;
const FEED_PEOPLE: [&str; 5] = [
    "Ada Lovelace",
    "Alan Turing",
    "Grace Hopper",
    "Radia Perlman",
    "Edsger Dijkstra",
];
const FEED_ACTIONS: [&str; 6] = [
    "updated the March invoice",
    "commented on the release plan",
    "closed the billing question",
    "added a contact to Northwind",
    "uploaded the signed agreement",
    "moved the review to Thursday",
];

/// One activity entry's byline and body words.
fn entry_words(number: u32) -> (String, String) {
    let person = FEED_PEOPLE[number as usize % FEED_PEOPLE.len()];
    let action = FEED_ACTIONS[number as usize % FEED_ACTIONS.len()];
    (format!("Entry {number}, {person}"), format!("{person} {action}."))
}

/// A feed of the activity `entries`, each with a Dismiss button. Returns
/// what the person asked for and the entry they dismissed.
fn entry_feed(
    ui: &mut egui::Ui,
    feed: Feed<'_>,
    entries: &[u32],
) -> (Option<FeedEnd>, Option<u32>) {
    let words: Vec<(String, String)> = entries.iter().map(|n| entry_words(*n)).collect();
    let articles: Vec<_> = entries
        .iter()
        .zip(&words)
        .map(|(n, (byline, body))| FeedArticle {
            key: *n,
            label: byline,
            description: body,
        })
        .collect();
    let mut dismissed = None;
    let shown = feed.show(ui, &articles, |ui, at| {
        let (byline, body) = &words[at];
        // The space a browser puts around the catalogue's paragraph.
        ui.spacing_mut().item_spacing.y = foundations::TEXT_BASE;
        ui.add(Paragraph::new(byline));
        ui.add(Paragraph::new(body));
        if atoms::button(ui, "Dismiss", ButtonVariant::Secondary).clicked() {
            dismissed = Some(entries[at]);
        }
    });
    (shown.load, dismissed)
}

/// The order form the gallery's typed inputs fill in.
struct Order {
    quantity: String,
    planted: String,
    delivery: String,
    /// A date and time, as `datetime-local`.
    pickup: String,
    /// The breadcrumb page last followed.
    followed: Option<&'static str>,
    email: String,
    /// The customer chosen in the combobox.
    customer: Option<ComboboxOption<u32>>,
    /// The date picker's value.
    due: String,
    kinds: [bool; 6],
    /// The month the delivery calendar shows, and the day chosen.
    month: Month,
    delivery_day: Option<Date>,
}

const KINDS: [&str; 6] = ["Alder", "Birch", "Cedar", "Douglas fir", "Elm", "Fir"];

/// The settings, progress and sections the gallery's second row shows.
struct Progressing {
    updates: bool,
    locked: bool,
    delivery: Option<usize>,
    plan: Option<usize>,
    reminder: Option<usize>,
    contact: Option<usize>,
    imported: u8,
    exporting: bool,
    sections: [bool; 3],
    brightness: f64,
    distance: f64,
    volume: f64,
    storage_free: f64,
}

const DELIVERY: [RadioOption<'static>; 4] = [
    RadioOption::new("Standard"),
    RadioOption::new("Express"),
    RadioOption::disabled("Collect in store"),
    RadioOption::new("Overnight"),
];

const PLANS: [RadioOption<'static>; 3] = [
    RadioOption::new("Starter").description("One site and email support."),
    RadioOption::new("Team").description("Five sites, shared logins and phone support."),
    RadioOption::disabled("Enterprise").description("Talk to us first; it needs a contract."),
];
const REMINDERS: [RadioOption<'static>; 2] = [
    RadioOption::new("A day before").description("Sent at 9:00 the day before."),
    RadioOption::new("An hour before"),
];
const CONTACT: [RadioOption<'static>; 3] = [
    RadioOption::new("Email"),
    RadioOption::new("Phone"),
    RadioOption::new("Post"),
];

/// The steps of the gallery's import.
const IMPORT_STEPS: u8 = 4;

/// The trees a row menu can remove, after a question.
struct Trees {
    names: Vec<&'static str>,
    confirming: Option<&'static str>,
    status: String,
}

const TREES: [&str; 3] = ["Alder", "Birch", "Cedar"];

/// The folders the tree view browses. The archive's folders load a second
/// after it is first expanded, as from a server.
#[derive(Default)]
struct Folders {
    state: TreeState<u32>,
    /// When the archive's folders were asked for, in seconds.
    asked: Option<f64>,
    archive_loaded: bool,
}

/// How long the archive's folders take to arrive, in seconds.
const ARCHIVE_DELAY: f64 = 1.0;

impl Folders {
    /// Bring the archive's folders when the pretend server has them.
    fn arrive(&mut self, ui: &egui::Ui) {
        let now = ui.input(|input| input.time);
        if let Some(asked) = self.asked {
            if now - asked >= ARCHIVE_DELAY {
                self.archive_loaded = true;
                self.asked = None;
            } else {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(ARCHIVE_DELAY));
            }
        }
    }

    /// Ask the pretend server for the archive's folders.
    fn ask(&mut self, ui: &egui::Ui, load: &[u32]) {
        if load.contains(&20) {
            self.asked = Some(ui.input(|input| input.time));
        }
    }

    fn roots(&self) -> Vec<TreeNode<u32>> {
        let archive = if self.archive_loaded {
            TreeNode::parent(
                20,
                "Archive",
                vec![TreeNode::end(21, "2024"), TreeNode::end(22, "2025")],
            )
        } else {
            TreeNode::not_loaded(20, "Archive")
        };
        vec![
            TreeNode::parent(
                1,
                "Nursery",
                vec![
                    TreeNode::parent(
                        2,
                        "Conifers",
                        vec![TreeNode::end(3, "Cedar"), TreeNode::end(4, "Fir")],
                    ),
                    TreeNode::parent(
                        5,
                        "Broadleaves",
                        vec![TreeNode::end(6, "Alder"), TreeNode::end(7, "Birch")],
                    ),
                ],
            ),
            TreeNode::parent(10, "Orders", Vec::new()),
            archive,
            TreeNode::end(30, "Price list"),
        ]
    }
}

/// The folders again, as files with a kind and a size, sorted within each
/// folder by the application.
#[derive(Default)]
struct Files {
    folders: Folders,
    sort: &'static str,
    direction: SortDirection,
}

impl Files {
    /// A node's kind: a folder, or a price list or a planting sheet.
    fn kind(node: &TreeNode<u32>) -> &'static str {
        match (&node.children, node.key) {
            (Children::None, 30) => "Price list",
            (Children::None, _) => "Sheet",
            _ => "Folder",
        }
    }

    /// A node's size in kilobytes, made up from its key.
    fn size(key: u32) -> u32 {
        key * 7 % 23 + 2
    }

    /// Sort `nodes`, and each folder's children, by the chosen column.
    fn sorted(&self, mut nodes: Vec<TreeNode<u32>>) -> Vec<TreeNode<u32>> {
        for node in &mut nodes {
            if let Children::Loaded(children) = &mut node.children {
                *children = self.sorted(std::mem::take(children));
            }
        }
        nodes.sort_by(|a, b| match self.sort {
            "kind" => Self::kind(a).cmp(Self::kind(b)).then_with(|| a.words.cmp(&b.words)),
            "size" => Self::size(a.key).cmp(&Self::size(b.key)),
            _ => a.words.cmp(&b.words),
        });
        if self.direction == SortDirection::Descending {
            nodes.reverse();
        }
        nodes
    }
}

/// The table inspector's state, owned by the application.
struct TableState {
    query: String,
    selected: Option<u32>,
    sort: &'static str,
    direction: SortDirection,
    page: usize,
    page_size: usize,
}

impl Gallery {
    /// The gallery as it first opens, with its calendar on `today`'s month.
    fn starting(today: Date) -> Self {
        Self {
            theme: ThemePreference::default(),
            name: String::new(),
            group: 0,
            notes: String::new(),
            accepted: false,
            query: String::new(),
            selected: None,
            notes_table: tables::Notes::default(),
            table: TableState {
                query: String::new(),
                selected: None,
                sort: "name",
                direction: SortDirection::Ascending,
                page: 1,
                page_size: 5,
            },
            trees: Trees {
                names: TREES.to_vec(),
                confirming: None,
                status: "Nothing removed yet.".to_owned(),
            },
            folders: Folders::default(),
            files: Files::default(),
            list_share: 40,
            progress: Progressing {
                updates: false,
                locked: true,
                delivery: Some(0),
                plan: Some(0),
                reminder: Some(0),
                contact: None,
                imported: 0,
                exporting: false,
                sections: [true, false, false],
                brightness: 40.0,
                distance: 10.0,
                volume: 70.0,
                storage_free: 40.0,
            },
            order: Order {
                quantity: "3".to_owned(),
                planted: "2026-04-15".to_owned(),
                delivery: "09:30".to_owned(),
                pickup: "2026-04-15T16:00".to_owned(),
                followed: None,
                email: String::new(),
                customer: None,
                due: String::new(),
                kinds: [false, true, false, false, false, false],
                month: Month::of(today),
                delivery_day: None,
            },
            activity: Activity {
                first: 17,
                last: 24,
                latest: 30,
                loading: None,
                dismissed: Vec::new(),
                mentions: vec![1, 2],
            },
            support: Support {
                said: vec![
                    ("Ada Lovelace", "Is the March invoice ready?".to_owned()),
                    ("You", "Sending it now.".to_owned()),
                    ("Ada Lovelace", "Thank you. Could it go to accounts as well?".to_owned()),
                ],
                reply: String::new(),
                to_newest: false,
            },
            queues: queue_order(),
            attached: vec![
                Attached {
                    key: 1,
                    name: "march-invoice.pdf".to_owned(),
                    done: None,
                },
                Attached {
                    key: 2,
                    name: "site-photos.jpg".to_owned(),
                    done: Some(40.0),
                },
                Attached {
                    key: 3,
                    name: "panel-schedule.xlsx".to_owned(),
                    done: Some(100.0),
                },
            ],
            traced: Traced {
                open: false,
                steps: [false, false],
                drafted: false,
            },
            composing: Composing::default(),
            observed_at: catalogue_moment(0),
            record: 142,
            launch: 1,
        }
    }
}

/// The gallery's customers whose names contain `words`, ignoring case.
fn customers(words: &str) -> Vec<ComboboxOption<u32>> {
    const CUSTOMERS: [(u32, &str, &str); 10] = [
        (1, "Aurora Tree Farm", "Uxbridge"),
        (2, "Bayview Landscaping", "Whitby"),
        (3, "Cedar Hollow Nursery", "Port Perry"),
        (4, "Durham Parks", "Oshawa"),
        (5, "Elm Street Co-op", "Ajax"),
        (6, "Forest Glen Gardens", "Pickering"),
        (7, "Greenbelt Growers", "Clarington"),
        (8, "Harbour Orchards", "Bowmanville"),
        (9, "Ironwood Arborists", "Brooklin"),
        (10, "Juniper Ridge Estates", "Scugog"),
    ];
    let words = words.to_lowercase();
    CUSTOMERS
        .iter()
        .filter(|(_, name, _)| name.to_lowercase().contains(&words))
        .map(|(key, name, town)| ComboboxOption::new(*key, *name).detail(*town))
        .collect()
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
        let heading = PageHeading::new("Armature for egui")
            .eyebrow("Gallery")
            .description("Components and their states.");
        let theme = page_heading(ui, &heading, |ui| {
            molecules::theme_switch(ui, self.theme, &ThemeSwitchLabels::default())
        });
        if let Some(theme) = theme {
            self.theme = theme;
            ui.ctx().set_theme(theme);
        }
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
            let groups = ["Deciduous", "Evergreen"];
            let group = SelectField::new("group", "Group", &groups, self.group)
                .hint("Evergreens keep their leaves all year.");
            if let Some(chosen) = group.show(&mut columns[0]).inner {
                self.group = chosen;
            }
            columns[0].add(
                Field::new("notes", "Notes", &mut self.notes)
                    .textarea(3)
                    .hint("Anything a visitor should know."),
            );
            columns[0].add(
                CheckboxField::new("Accept terms", &mut self.accepted)
                    .hint("Check the box to agree to the terms."),
            );
            let (about, ()) = panel(
                &mut columns[1],
                "Feedback",
                |ui| link(ui, "About tones").clicked(),
                |ui| {
                    for (tone, title, body) in [
                        (Tone::Neutral, "Guidance", "Search by name or by group."),
                        (Tone::Success, "Saved", "Your changes are saved."),
                        (Tone::Warning, "Check the dates", "Two records end before they start."),
                        (Tone::Error, "Not saved", "The file is read only."),
                    ] {
                        molecules::notice(ui, tone, Some(title), |ui| ui.add(Paragraph::new(body)));
                    }
                    // With no title, the icon and the words read before the
                    // content still say the tone.
                    for (tone, body) in [
                        (Tone::Success, "Your changes are saved."),
                        (Tone::Warning, "This address has not been checked yet."),
                        (Tone::Error, "The file could not be read. Choose another file."),
                    ] {
                        molecules::notice(ui, tone, None, |ui| ui.add(Paragraph::new(body)));
                    }
                },
            );
            if about {
                open_tones(&columns[1]);
            }
        });
    }

    /// The input's types, with bounds the application checks for its own
    /// errors, and a multiple select.
    fn order(&mut self, ui: &mut egui::Ui) {
        let order = &mut self.order;
        let trail = ["Orders", "Order 1042", "Trees"];
        if let Some(page) =
            armature_egui::molecules::Breadcrumb::new("order-trail", &trail).show(ui)
        {
            order.followed = Some(trail[page]);
        }
        if let Some(page) = order.followed {
            ui.add(Paragraph::new(&format!("Followed the breadcrumb to {page}.")));
        }
        ui.columns(2, |columns| {
            let [left, right] = columns else { return };
            left.set_max_width(320.0);
            let (fewest, most) = ("1", "12");
            let error = InputType::Number
                .out_of_range(&order.quantity, Some(fewest), Some(most))
                .then_some("Order 1 to 12 trees.");
            left.add(
                Field::new("quantity", "Quantity", &mut order.quantity)
                    .input_type(InputType::Number)
                    .min(fewest)
                    .max(most)
                    .hint("Up and Down change it by one.")
                    .error(error),
            );
            let (first, last) = ("2020-01-01", "2026-12-31");
            let error = InputType::Date
                .out_of_range(&order.planted, Some(first), Some(last))
                .then_some("Choose a date from 2020 to 2026.");
            left.add(
                Field::new("planted", "Planted", &mut order.planted)
                    .input_type(InputType::Date)
                    .min(first)
                    .max(last)
                    .hint("As 2026-04-15.")
                    .error(error),
            );
            left.add(
                Field::new("delivery", "Delivery time", &mut order.delivery)
                    .input_type(InputType::Time)
                    .hint("As 09:30."),
            );
            left.add(
                Field::new("pickup", "Pickup", &mut order.pickup)
                    .input_type(InputType::DateTime)
                    .hint("A date, then a time, as 2026-04-15, 16:00."),
            );
            left.add(
                Field::new("email", "Email", &mut order.email)
                    .input_type(InputType::Email)
                    .placeholder("name@example.com"),
            );
            left.add(
                ComboboxField::new("customer", "Customer", &mut order.customer, customers)
                    .hint("Type part of a name, then choose with Enter or a click."),
            );
            let today = dates::today(left.ctx());
            left.add(
                DatePicker::new("due", "Due date", &mut order.due)
                    .min(today)
                    .max(today.add_days(90).unwrap_or(today))
                    .hint("Type it, or choose it from the calendar."),
            );
            let error = (!order.kinds.contains(&true)).then_some("Choose at least one kind.");
            right.add(
                MultiSelectField::new("kinds", "Kinds", &KINDS, &mut order.kinds)
                    .hint("Space or a click chooses; Shift with an arrow chooses as it moves.")
                    .error(error),
            );
            atoms::label(right, "Delivery day");
            let today = dates::today(right.ctx());
            let last = today.add_days(60).unwrap_or(today);
            right.add(
                Calendar::new("delivery-day", &mut order.month, &mut order.delivery_day)
                    .min(today)
                    .max(last),
            );
            let chosen = order
                .delivery_day
                .map_or_else(|| "No day chosen yet.".to_owned(), |day| format!("Chosen: {day}."));
            right.label(chosen);
        });
    }

    /// Settings that apply at once, a choice of one, progress, busy actions
    /// and an accordion.
    fn progressing(&mut self, ui: &mut egui::Ui) {
        let state = &mut self.progress;
        ui.columns(2, |columns| {
            let [left, right] = columns else { return };
            left.set_max_width(320.0);
            left.add(
                SwitchField::new("Email me updates", &mut state.updates).hint("Applies at once."),
            );
            left.add_enabled_ui(false, |ui| {
                ui.add(SwitchField::new("Locked setting", &mut state.locked))
            });
            let updates = if state.updates { "on" } else { "off" };
            left.add(Paragraph::new(&format!("Email updates are {updates}.")));
            left.add(
                RadioGroup::new("Delivery", &DELIVERY, &mut state.delivery)
                    .hint("Express arrives the next working day."),
            );
            left.add(RadioGroup::new("Plan", &PLANS, &mut state.plan).layout(RadioLayout::Cards));
            left.add(RadioGroup::new("Reminders", &REMINDERS, &mut state.reminder));
            let error = state.contact.is_none().then_some("Choose how to contact you.");
            left.add(RadioGroup::new("Contact", &CONTACT, &mut state.contact).error(error));
            Self::sliders(left, state);
            right.add(
                Progress::new("Import").value(f32::from(state.imported), f32::from(IMPORT_STEPS)),
            );
            right.horizontal(|ui| {
                let advance = ui.add_enabled_ui(state.imported < IMPORT_STEPS, |ui| {
                    atoms::button(ui, "Advance", ButtonVariant::Primary)
                });
                if advance.inner.clicked() {
                    state.imported += 1;
                }
                if atoms::button(ui, "Reset", ButtonVariant::Secondary).clicked() {
                    state.imported = 0;
                }
            });
            right.add(Progress::new("Storage").value(3.2, 8.0).value_label("3.2 of 8 GB"));
            right.add(Progress::new("Preparing export"));
            Self::meters(right, &mut state.storage_free);
            right.add(Spinner::new());
            right.add(Spinner::new().label("Loading records").show_label());
            right.horizontal(|ui| {
                if ui.add(Button::new("Export records").busy(state.exporting)).clicked() {
                    state.exporting = true;
                }
                ui.add(
                    Button::new("Export as CSV")
                        .variant(ButtonVariant::Secondary)
                        .busy(state.exporting),
                );
                let finish = ui.add_enabled_ui(state.exporting, |ui| {
                    atoms::button(ui, "Finish export", ButtonVariant::Secondary)
                });
                if finish.inner.clicked() {
                    state.exporting = false;
                }
            });
            right.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let [shipping, returns, care] = &mut state.sections;
                collapsible(ui, "shipping", "Shipping", shipping, |ui| {
                    ui.add(Paragraph::new("Orders leave the warehouse within two working days."));
                    link(ui, "Read the shipping terms");
                });
                collapsible(ui, "returns", "Returns", returns, |ui| {
                    ui.add(Paragraph::new(
                        "Return an unused item within thirty days for a refund.",
                    ));
                });
                collapsible(ui, "care", "Care", care, |ui| {
                    ui.add(Paragraph::new("Wipe clean with a damp cloth."));
                });
            });
        });
    }

    /// The catalogue's meters: free storage with buttons that use and free
    /// 8 GB, a neutral one, and one whose optimum is low.
    fn meters(ui: &mut egui::Ui, free: &mut f64) {
        let words = match *free {
            f if f < 10.0 => format!("{f} GB free, low"),
            f if f <= 30.0 => format!("{f} GB free, getting low"),
            f => format!("{f} GB free, plenty"),
        };
        ui.add(
            Meter::new("Storage free", *free)
                .range(0.0, 64.0)
                .low(10.0)
                .high(30.0)
                .optimum(64.0)
                .value_label(&words),
        );
        ui.horizontal(|ui| {
            if atoms::button(ui, "Use 8 GB", ButtonVariant::Secondary).clicked() {
                *free = (*free - 8.0).max(0.0);
            }
            if atoms::button(ui, "Free 8 GB", ButtonVariant::Secondary).clicked() {
                *free = (*free + 8.0).min(64.0);
            }
        });
        ui.add(Meter::new("Profile complete", 72.0));
        ui.add(
            Meter::new("Response time", 180.0)
                .range(0.0, 1000.0)
                .low(200.0)
                .high(500.0)
                .optimum(0.0)
                .value_label("180 ms, fast"),
        );
    }

    /// The catalogue's sliders: a stepped one with a hint, one that is
    /// invalid above 40 km, and a disabled one.
    fn sliders(ui: &mut egui::Ui, state: &mut Progressing) {
        ui.add(
            SliderField::new("Brightness", &mut state.brightness)
                .step(5.0)
                .unit("%")
                .hint("Applies to every screen."),
        );
        let error = (state.distance > 40.0).then_some("Choose 40 km or less.");
        ui.add(
            SliderField::new("Search distance", &mut state.distance)
                .range(0.0, 50.0)
                .unit(" km")
                .error(error),
        );
        ui.add_enabled_ui(false, |ui| {
            ui.add(SliderField::new("Volume", &mut state.volume).unit("%"))
        });
        ui.add(Paragraph::new(&format!(
            "Brightness is {}% and distance {} km.",
            state.brightness, state.distance
        )));
    }

    /// Each row's menu has "Remove…", which asks first.
    fn trees(&mut self, ui: &mut egui::Ui) {
        let trees = &mut self.trees;
        panel(
            ui,
            "Remove with a question",
            |_| (),
            |ui| {
                let heading = ui.add(
                    egui::Label::new(egui::RichText::new("Trees").strong())
                        .sense(egui::Sense::focusable_noninteractive()),
                );
                for name in trees.names.clone() {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        let label = format!("Actions for {name}");
                        let menu = ActionMenu::new(name, &label)
                            .item(MenuItem::new("Remove…").tone(Tone::Error))
                            .show(ui);
                        if menu.inner == Some(0) {
                            trees.confirming = Some(name);
                        }
                    });
                }
                if trees.names.len() < TREES.len()
                    && atoms::button(ui, "Restore the trees", atoms::ButtonVariant::Secondary)
                        .clicked()
                {
                    trees.names = TREES.to_vec();
                    "Restored the trees.".clone_into(&mut trees.status);
                }
                ui.add(Paragraph::new(&trees.status));
                let name = trees.confirming.unwrap_or_default();
                let title = format!("Remove {name}?");
                let dialog = ConfirmDialog::new("remove-tree", &title, "Remove")
                    .tone(Tone::Error)
                    .return_focus(heading.id);
                let explanation =
                    format!("{name} leaves the list. You can restore the trees afterwards.");
                match dialog
                    .show(ui, trees.confirming.is_some(), |ui| ui.add(Paragraph::new(&explanation)))
                {
                    Some(ConfirmIntent::Confirm) => {
                        trees.names.retain(|tree| *tree != name);
                        trees.status = format!("Removed {name}.");
                        trees.confirming = None;
                    }
                    Some(ConfirmIntent::Cancel) => {
                        trees.status = format!("Kept {name}.");
                        trees.confirming = None;
                    }
                    None => {}
                }
            },
        );
    }

    /// The catalogue's activity feed, which loads four entries at a time at
    /// either end, and a feed of mentions that empties to "No items".
    fn activity(&mut self, ui: &mut egui::Ui) {
        let activity = &mut self.activity;
        panel(
            ui,
            "Activity",
            |_| (),
            |ui| {
                let entries: Vec<u32> = (activity.first..=activity.last)
                    .filter(|n| !activity.dismissed.contains(n))
                    .collect();
                let feed = Feed::new("activity", "Activity")
                    .more(activity.first > 1, activity.last < activity.latest)
                    .loading(activity.loading);
                let (load, dismissed) = entry_feed(ui, feed, &entries);
                if load.is_some() {
                    activity.loading = load;
                }
                activity.dismissed.extend(dismissed);
                ui.horizontal(|ui| {
                    let arrive = ui.add_enabled_ui(activity.loading.is_some(), |ui| {
                        atoms::button(ui, "Finish loading", ButtonVariant::Secondary)
                    });
                    if arrive.inner.clicked() {
                        match activity.loading.take() {
                            Some(FeedEnd::Before) => {
                                activity.first = activity.first.saturating_sub(FEED_PAGE).max(1);
                            }
                            Some(FeedEnd::After) => {
                                activity.last = (activity.last + FEED_PAGE).min(activity.latest);
                            }
                            None => {}
                        }
                    }
                    if atoms::button(ui, "Add an entry", ButtonVariant::Secondary).clicked() {
                        if activity.last == activity.latest {
                            activity.last += 1;
                        }
                        activity.latest += 1;
                    }
                });
                let (_, dismissed) =
                    entry_feed(ui, Feed::new("mentions", "Mentions"), &activity.mentions);
                activity.mentions.retain(|n| Some(*n) != dismissed);
            },
        );
    }

    /// Files to send: a ready one that opens, an upload, and one too large
    /// to send, each with a remove button.
    fn attachments(&mut self, ui: &mut egui::Ui) {
        let attached = &mut self.attached;
        panel(
            ui,
            "Attachments",
            |_| (),
            |ui| {
                // The gallery has no file chooser: "Choose files" attaches
                // an example file, as a chooser would.
                let zone = DropZone::new("attach")
                    .title("Drop files to attach")
                    .hint("PDF, image or text, up to 2 MB each and three files.")
                    .show(ui);
                let mut names: Vec<String> = zone
                    .dropped
                    .iter()
                    .filter_map(|file| file.path().file_name())
                    .map(|name| name.to_string_lossy().into_owned())
                    .collect();
                if zone.choose {
                    names.push("chosen-notes.txt".to_owned());
                }
                for name in names {
                    let key = attached.iter().map(|file| file.key).max().unwrap_or(0) + 1;
                    attached.push(Attached {
                        key,
                        name,
                        done: Some(0.0),
                    });
                }
                let files: Vec<AttachedFile<'_, u32>> = attached
                    .iter()
                    .map(|file| AttachedFile {
                        kind: Some(if file.key == 2 { "JPEG" } else { "PDF" }),
                        size: Some("2.4 MB"),
                        state: match file.done {
                            None => FileState::Ready,
                            Some(done) if done >= 100.0 => {
                                FileState::Error("Not uploaded. A file can be up to 10 MB.")
                            }
                            Some(done) => FileState::Uploading(Some(done)),
                        },
                        opens: file.done.is_none(),
                        ..AttachedFile::new(file.key, &file.name)
                    })
                    .collect();
                let output = Attachments::new("attachments", "Files to send")
                    .removable(true)
                    .show(ui, &files);
                if let Some(key) = output.opened {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(format!(
                        "https://example.com/files/{key}"
                    )));
                }
                if let Some(key) = output.removed {
                    attached.retain(|file| file.key != key);
                }
                if atoms::button(ui, "Continue uploads", ButtonVariant::Secondary).clicked() {
                    for file in attached.iter_mut() {
                        file.done = match file.done {
                            Some(done) if done < 70.0 => Some(done + 30.0),
                            Some(done) if done < 100.0 => None,
                            other => other,
                        };
                    }
                }
            },
        );
    }

    /// The catalogue's queue order: the gallery keeps the order and refuses
    /// any move that takes Archive off the last place, so that row goes
    /// back; "Add a queue" changes the order, and a picked-up row stays
    /// picked up.
    fn queues(&mut self, ui: &mut egui::Ui) {
        let (queues, note) = &mut self.queues;
        panel(
            ui,
            "Queue order",
            |_| (),
            |ui| {
                let items: Vec<_> = queues
                    .iter()
                    .map(|queue| ReorderableItem::new(queue.clone(), queue.as_str()))
                    .collect();
                let output =
                    ReorderableList::new("queues", "Queue order").show(ui, &items, |ui, item| {
                        ui.label(item.label);
                    });
                if let Some(moved) = output.reordered {
                    let mut order = queues.clone();
                    order.retain(|queue| *queue != moved.key);
                    order.insert(moved.position - 1, moved.key.clone());
                    if order.last().is_some_and(|queue| queue == "Archive") {
                        *queues = order;
                        *note = format!("Moved {} to position {}.", moved.key, moved.position);
                    } else {
                        "Archive stays last, so that move was refused.".clone_into(note);
                    }
                }
                ui.label(note.as_str());
                if atoms::button(ui, "Add a queue", ButtonVariant::Secondary).clicked() {
                    let queue = format!("Queue {}", queues.len() - 6);
                    queues.insert(queues.len() - 1, queue.clone());
                    *note = format!("Added {queue}.");
                }
            },
        );
    }

    /// The catalogue's timestamps: one moment in each form, with a label,
    /// in the application's own words, recorded words, missing, and
    /// relative ones counting from the catalogue's fixed now, 14:10:30 UTC.
    /// "Observe again" moves the first relative one's moment.
    fn timestamps(&mut self, ui: &mut egui::Ui) {
        let observed_at = &mut self.observed_at;
        panel(
            ui,
            "Timestamps",
            |_| (),
            |ui| {
                let at = catalogue_moment(0);
                let now = catalogue_moment(321);
                let row = |ui: &mut egui::Ui, words: &str, timestamp: Timestamp<'_>| {
                    ui.horizontal_wrapped(|ui| {
                        if !words.is_empty() {
                            ui.label(words);
                        }
                        ui.add(timestamp);
                    });
                };
                row(ui, "Date:", Timestamp::new(at).format(TimestampFormat::Date));
                row(ui, "Date and time:", Timestamp::new(at));
                row(ui, "Precise:", Timestamp::new(at).format(TimestampFormat::Precise));
                row(ui, "", Timestamp::parse("2026-09-26T10:05:09-04:00").label("Observed"));
                row(ui, "Own words:", Timestamp::new(at).own_words("Sep 26, 14:05 UTC"));
                let recorded = Timestamp::parse("at boot, before the clock was set");
                row(ui, "Recorded:", recorded.label("Observed"));
                let never = TimestampWords {
                    missing: "Never published",
                    ..TimestampWords::ENGLISH
                };
                row(ui, "Published:", Timestamp::missing().words(never));
                row(ui, "Last seen:", Timestamp::new(*observed_at).relative(now));
                let ahead = Timestamp::new(catalogue_moment(9_321)).relative(now);
                row(ui, "Next check:", ahead.format(TimestampFormat::Date));
                row(ui, "Saved:", Timestamp::new(catalogue_moment(291)).relative(now));
                if atoms::button(ui, "Observe again", ButtonVariant::Secondary).clicked() {
                    *observed_at = catalogue_moment(291);
                }
            },
        );
    }

    /// The catalogue's identifiers: a record ID in a sentence, then a
    /// commit SHA and a long address in a narrow column with copy buttons.
    /// "Next record" redraws them without clearing the copy words.
    fn identifiers(&mut self, ui: &mut egui::Ui) {
        let record = &mut self.record;
        panel(
            ui,
            "Identifiers",
            |_| (),
            |ui| {
                let id = format!("R-{record}");
                ui.horizontal_wrapped(|ui| {
                    ui.label("Record");
                    ui.add(Identifier::new(&id));
                    ui.label("was updated.");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Commit");
                    let sha = "9f2c4e1a7b3d5f60812a4c6e8b0d2f4a6c8e0b1d";
                    ui.add(Identifier::new(sha).copy("commit SHA"));
                });
                ui.allocate_ui(egui::vec2(foundations::SEARCH_WIDTH, 0.0), |ui| {
                    let address =
                        "storage-account-7f3a.region-north.example.com/archive/2026/09/26";
                    ui.add(Identifier::new(address).copy("archive address"));
                });
                if atoms::button(ui, "Next record", ButtonVariant::Secondary).clicked() {
                    *record += 1;
                }
            },
        );
    }

    /// The catalogue's step lists: a numbered launch in every state, which
    /// "Advance" moves on a stage, and a flow with the step the reader is on.
    fn step_lists(&mut self, ui: &mut egui::Ui) {
        let launch = &mut self.launch;
        panel(
            ui,
            "Step lists",
            |_| (),
            |ui| {
                const STAGES: [&str; 4] = [
                    "Copy the system",
                    "Start the agent",
                    "Check the address",
                    "Open to visitors",
                ];
                let at = *launch;
                StepList::new("launch", "Launch stages").numbered(true).show(ui, |steps| {
                    for (index, title) in STAGES.iter().enumerate() {
                        let state = match index {
                            i if i < at => StepListState::Done,
                            2 if at == 2 => StepListState::Error,
                            i if i == at => StepListState::Running,
                            _ => StepListState::Waiting,
                        };
                        match state {
                            StepListState::Done => steps.step_with_detail(title, state, |ui| {
                                ui.add(Timestamp::new(catalogue_moment(0)).label("Finished"));
                            }),
                            StepListState::Running => steps.step_with_detail(title, state, |ui| {
                                ui.label("Waiting for its first report.");
                            }),
                            StepListState::Error => steps.step_with_detail(title, state, |ui| {
                                ui.label("The address did not answer within 30 seconds.");
                            }),
                            _ => steps.step(title, state),
                        }
                    }
                });
                if atoms::button(ui, "Advance", ButtonVariant::Secondary).clicked() {
                    *launch = (at + 1) % 4;
                }
                StepList::new("signup", "Getting a number").show(ui, |steps| {
                    steps.step("Choose an area", StepListState::Done);
                    steps.step("Pick a number", StepListState::Current);
                    steps.step("Confirm", StepListState::Waiting);
                });
                // Steps that say their state in their own words.
                StepList::new("checks", "Site checks").show(ui, |steps| {
                    steps.step("Point the address", StepListState::Done);
                    steps.step_with_detail(
                        "Send a test email",
                        StepListState::Error.in_words("Needs attention"),
                        |ui| {
                            ui.label("The mail server refused the message.");
                        },
                    );
                    let renew = StepListState::Waiting.in_words("Waiting for attention");
                    steps.step("Renew the certificate", renew);
                    let backup = StepListState::Waiting.in_words("Not yet verified");
                    steps.step("Restore a backup", backup);
                });
                // Ordered stages with no state at all.
                StepList::new("stages", "How a site takes shape").numbered(true).show(
                    ui,
                    |steps| {
                        steps.step_with_detail("Describe the work", None, |ui| {
                            ui.label("What you do and where you do it.");
                        });
                        steps.step("Shape the pages", None);
                        steps.step("Publish", None);
                    },
                );
            },
        );
    }

    /// The steps behind a reply: one done with details, one that failed
    /// with details, and one under way, with a button that finishes it.
    fn trace(&mut self, ui: &mut egui::Ui) {
        let traced = &mut self.traced;
        panel(
            ui,
            "Trace",
            |_| (),
            |ui| {
                let drafted = traced.drafted;
                let words = if drafted {
                    "Worked through 3 steps"
                } else {
                    "Drafting the reply"
                };
                let [searched, checked] = &mut traced.steps;
                let _ = Trace::new("reply-trace", words).show(ui, &mut traced.open, |steps| {
                    steps.step_with_details(
                        "Searched the invoices",
                        StepState::Done,
                        searched,
                        "Found 14 invoices for March; 2 are unpaid.",
                    );
                    steps.step_with_details(
                        "Checked the bank feed",
                        StepState::Error,
                        checked,
                        "The bank feed did not answer within 30 seconds.",
                    );
                    let state = if drafted {
                        StepState::Done
                    } else {
                        StepState::Running
                    };
                    steps.step("Draft the reply", state);
                });
                let next = if drafted {
                    "Start again"
                } else {
                    "Finish the reply"
                };
                if atoms::button(ui, next, ButtonVariant::Secondary).clicked() {
                    traced.drafted = !drafted;
                }
            },
        );
    }

    /// A composer that takes a message unless it starts with a slash, with
    /// a switch that says a reply is on its way.
    fn composer(&mut self, ui: &mut egui::Ui) {
        let composing = &mut self.composing;
        panel(
            ui,
            "Composer",
            |_| (),
            |ui| {
                for words in &composing.taken {
                    ui.add(Message::end("You", words));
                }
                let output =
                    Composer::new("compose", "Message to Ada Lovelace", &mut composing.message)
                        .rows(3)
                        .send_disabled(composing.waiting)
                        .error(composing.error)
                        .show(ui);
                if output.sent {
                    if composing.message.starts_with('/') {
                        composing.error =
                            Some("Commands are not available here. Write the message as words.");
                    } else if !composing.message.trim().is_empty() {
                        composing.taken.push(std::mem::take(&mut composing.message));
                        composing.error = None;
                    }
                }
                ui.add(SwitchField::new("A reply is on its way", &mut composing.waiting));
            },
        );
    }

    /// A support chat that follows its newest message, with a reply that
    /// sends it there and a button that brings a message in.
    fn conversation(&mut self, ui: &mut egui::Ui) {
        let support = &mut self.support;
        panel(
            ui,
            "Conversation",
            |_| (),
            |ui| {
                let keys: Vec<usize> = (0..support.said.len()).collect();
                let said = &support.said;
                let _ = Conversation::new("support", "Support chat")
                    .to_newest(std::mem::take(&mut support.to_newest))
                    .show(ui, &keys, |ui, at| {
                        let (who, words) = &said[at];
                        if *who == "You" {
                            ui.add(Message::end(who, words));
                        } else {
                            ui.add(Message::start(who, words));
                        }
                    });
                ui.add(Field::new("reply", "Reply", &mut support.reply));
                ui.horizontal(|ui| {
                    if atoms::button(ui, "Send", ButtonVariant::Primary).clicked()
                        && !support.reply.trim().is_empty()
                    {
                        support.said.push(("You", std::mem::take(&mut support.reply)));
                        support.to_newest = true;
                    }
                    if atoms::button(ui, "Receive a message", ButtonVariant::Secondary).clicked() {
                        let n = support.said.len() + 1;
                        support.said.push(("Ada Lovelace", format!("Message {n}.")));
                    }
                });
            },
        );
    }

    /// A tree of folders; the archive's load from a pretend server.
    fn folders(&mut self, ui: &mut egui::Ui) {
        let folders = &mut self.folders;
        folders.arrive(ui);
        panel(
            ui,
            "Browse folders",
            |_| (),
            |ui| {
                let roots = folders.roots();
                let output = TreeView::new("folders", "Folders", &roots, &mut folders.state)
                    .multi_select()
                    .show(ui);
                folders.ask(ui, &output.load);
                let count = folders.state.selected.len();
                ui.label(format!("{count} selected"));
            },
        );
    }

    /// A treegrid of files, sorted within each folder, with the archive's
    /// loading from a pretend server.
    fn files(&mut self, ui: &mut egui::Ui) {
        let files = &mut self.files;
        files.folders.arrive(ui);
        panel(
            ui,
            "Browse files",
            |_| (),
            |ui| {
                let roots = files.sorted(files.folders.roots());
                let columns = [
                    Column::new("Name").sort_key("name"),
                    Column::new("Kind").sort_key("kind"),
                    Column::new("Size").numeric().sort_key("size"),
                ];
                let mut grid = TreeGrid::new("files", "Files", &columns);
                if !files.sort.is_empty() {
                    grid = grid.sort(files.sort, files.direction);
                }
                let output = grid.show(ui, &roots, &mut files.folders.state, |ui, key, column| {
                    let node = find(&roots, *key)?;
                    match column {
                        1 => cell_text(ui, Files::kind(node)),
                        _ => cell_text(ui, &format!("{} KB", Files::size(*key))),
                    }
                });
                files.folders.ask(ui, &output.load);
                if let Some(key) = output.sort {
                    let key = match key.as_str() {
                        "kind" => "kind",
                        "size" => "size",
                        _ => "name",
                    };
                    files.direction =
                        if files.sort == key && files.direction == SortDirection::Ascending {
                            SortDirection::Descending
                        } else {
                            SortDirection::Ascending
                        };
                    files.sort = key;
                }
            },
        );
    }

    /// A list and its details, with a separator to resize them.
    fn resizable(&mut self, ui: &mut egui::Ui) {
        let share = self.list_share;
        panel(
            ui,
            "Resize the panes",
            |_| (),
            |ui| {
                let shown = ResizableSplit::new("resizable", "Resize the list", share).show(
                    ui,
                    |ui| {
                        ui.label("List");
                        atoms::button(ui, "First pane", ButtonVariant::Secondary);
                    },
                    |ui| {
                        ui.label("Details");
                        atoms::button(ui, "Second pane", ButtonVariant::Secondary);
                    },
                );
                if let Some(settled) = shown.settled {
                    self.list_share = settled;
                }
                ui.add(Paragraph::new(&format!(
                    "The list takes {}% of the width.",
                    self.list_share
                )));
            },
        );
    }

    fn records(&mut self, ui: &mut egui::Ui) {
        let items = self.matches();
        let selected = RECORDS.iter().find(|record| Some(record.id) == self.selected);
        let status = selected.map(|record| format!("{} selected.", record.name));
        let mut inspector = ListInspector::new("records", "Trees")
            .inspector_title("Tree details")
            .search_label("Search trees")
            .empty_label("No trees to display.")
            .no_results_title("No matching trees")
            .no_results_label(|query| format!("No trees match “{query}”."))
            .count_label(|total| format!("{total} trees"));
        if let Some(status) = &status {
            inspector = inspector.selection_label(status);
        }
        let intent =
            inspector.show(ui, &self.query, &items, self.selected.as_ref(), |ui| match selected {
                Some(record) => details(ui, record),
                None => {
                    ui.add(Paragraph::new("Select a tree to see its details."));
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

impl Gallery {
    fn table(&mut self, ui: &mut egui::Ui) {
        let state = &mut self.table;
        let needle = state.query.to_lowercase();
        let mut found: Vec<&Record> = RECORDS
            .iter()
            .filter(|record| {
                record.name.to_lowercase().contains(&needle)
                    || record.group.to_lowercase().contains(&needle)
            })
            .collect();
        found.sort_by_key(|record| match state.sort {
            "id" => (record.id, ""),
            "height" => (record.height, ""),
            _ => (0, record.name),
        });
        if state.direction == SortDirection::Descending {
            found.reverse();
        }
        let total = found.len();
        let pages = total.div_ceil(state.page_size).max(1);
        state.page = state.page.min(pages);
        let first = (state.page - 1) * state.page_size;
        let keys: Vec<u32> =
            found.iter().skip(first).take(state.page_size).map(|record| record.id).collect();
        let last = first + keys.len();
        let shown_first = if total == 0 { 0 } else { first + 1 };
        let paging = Pagination::new(state.page, pages, shown_first, last, total)
            .page_sizes(&[5, 10, 25], state.page_size);
        let columns = [
            Column::new("Identifier").sort_key("id"),
            Column::new("Name").row_label().sort_key("name"),
            Column::new("Height").numeric().sort_key("height"),
        ];
        let selected = RECORDS.iter().find(|record| Some(record.id) == state.selected);
        let status = selected.map(|record| format!("{} selected.", record.name));
        let mut inspector =
            TableInspector::new("table-records", "Trees by height", &columns, paging)
                .density(Density::Compact)
                .sort(state.sort, state.direction)
                .inspector_title("Tree details")
                .search_label("Search trees")
                .search_placeholder("Name or group")
                .search_maxlength(80)
                .search_debounce(std::time::Duration::from_millis(250))
                .count_label(|total| format!("{total} trees"));
        if let Some(status) = &status {
            inspector = inspector.selection_label(status);
        }
        let intent = inspector.show(
            ui,
            &state.query,
            &keys,
            state.selected.as_ref(),
            |ui, key, column| {
                let record = RECORDS.iter().find(|record| record.id == *key)?;
                match column {
                    0 => cell_text(ui, &format!("T-{:03}", record.id)),
                    1 => {
                        cell_text(ui, record.name);
                        cell_detail(ui, record.group)
                    }
                    _ => cell_text(ui, &format!("{} m", record.height)),
                }
            },
            |ui| match selected {
                Some(record) => details(ui, record),
                None => {
                    ui.add(Paragraph::new("Select a tree to see its details."));
                }
            },
        );
        match intent {
            Some(TableInspectorIntent::QueryChanged(query)) => {
                state.query = query;
                state.page = 1;
            }
            Some(TableInspectorIntent::ClearSearch) => state.query.clear(),
            Some(TableInspectorIntent::Selected(id)) => state.selected = Some(id),
            Some(TableInspectorIntent::Sort(key)) => {
                let key = match key.as_str() {
                    "id" => "id",
                    "height" => "height",
                    _ => "name",
                };
                state.direction =
                    if state.sort == key && state.direction == SortDirection::Ascending {
                        SortDirection::Descending
                    } else {
                        SortDirection::Ascending
                    };
                state.sort = key;
            }
            Some(TableInspectorIntent::Page(page)) => state.page = page,
            Some(TableInspectorIntent::PageSize(size)) => {
                state.page_size = size;
                state.page = 1;
            }
            None => {}
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// The catalogue's empty states: one with a title and an action, and one
/// that is a single message with no title.
fn empty_states(ui: &mut egui::Ui) {
    ui.columns(2, |columns| {
        panel(
            &mut columns[0],
            "Example records",
            |_| (),
            |ui| {
                molecules::empty_state(ui, "No records yet", "Add a record to begin.", |actions| {
                    actions.add(|ui| atoms::button(ui, "Add record", ButtonVariant::Primary));
                });
            },
        );
        panel(
            &mut columns[1],
            "Example enquiries",
            |_| (),
            |ui| {
                molecules::empty_state(ui, None, "Enquiries appear here as they arrive.", |_| ());
            },
        );
    });
}

/// The catalogue's queues, in their first order, and the note beside them.
fn queue_order() -> (Vec<String>, String) {
    let queues = [
        "Inbox",
        "Invoices",
        "Receipts",
        "Contracts",
        "Reports",
        "Drafts",
        "Archive",
    ];
    (queues.map(str::to_owned).to_vec(), "Archive stays last.".to_owned())
}

impl Gallery {
    /// Every section of the gallery, in a scroll area.
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.controls(ui);
                ui.separator();
                self.progressing(ui);
                ui.separator();
                self.timestamps(ui);
                ui.separator();
                self.identifiers(ui);
                ui.separator();
                self.step_lists(ui);
                ui.separator();
                self.order(ui);
                ui.separator();
                self.records(ui);
                ui.add_space(foundations::SPACE_6);
                tables::simple(ui);
                ui.add_space(foundations::SPACE_6);
                self.notes_table.show(ui);
                ui.add_space(foundations::SPACE_6);
                self.table(ui);
                ui.add_space(foundations::SPACE_6);
                self.trees(ui);
                ui.add_space(foundations::SPACE_6);
                self.activity(ui);
                ui.add_space(foundations::SPACE_6);
                self.conversation(ui);
                ui.add_space(foundations::SPACE_6);
                self.attachments(ui);
                ui.add_space(foundations::SPACE_6);
                self.queues(ui);
                ui.add_space(foundations::SPACE_6);
                empty_states(ui);
                ui.add_space(foundations::SPACE_6);
                self.trace(ui);
                ui.add_space(foundations::SPACE_6);
                self.composer(ui);
                ui.add_space(foundations::SPACE_6);
                self.folders(ui);
                ui.add_space(foundations::SPACE_6);
                self.files(ui);
                ui.add_space(foundations::SPACE_6);
                self.resizable(ui);
                ui.add_space(foundations::SPACE_6);
                icon_set(ui);
            });
        });
    }
}

#[cfg(not(test))]
fn main() -> eframe::Result {
    eframe::run_native(
        "Armature for egui",
        native_options(std::env::var_os("ARMATURE_GALLERY_BACKGROUND").is_some()),
        Box::new(|creation| {
            foundations::install(&creation.egui_ctx, Theme::default());
            Ok(Box::new(Gallery::starting(dates::today(&creation.egui_ctx))))
        }),
    )
}

/// The window options. With `background`, from the environment variable
/// `ARMATURE_GALLERY_BACKGROUND`, the gallery opens behind the active
/// application without taking the focus, for checks of its accessibility
/// tree from another process while someone works at the computer.
#[cfg(not(test))]
fn native_options(background: bool) -> eframe::NativeOptions {
    let mut options = eframe::NativeOptions::default();
    if background {
        options.viewport = options.viewport.with_active(false);
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::EventLoopBuilderExtMacOS as _;
            options.event_loop_builder = Some(Box::new(|builder| {
                builder.with_activate_ignoring_other_apps(false);
            }));
        }
    }
    options
}

/// The node `key` in `nodes`, or in their children.
fn find(nodes: &[TreeNode<u32>], key: u32) -> Option<&TreeNode<u32>> {
    nodes.iter().find_map(|node| {
        if node.key == key {
            return Some(node);
        }
        match &node.children {
            Children::Loaded(children) => find(children, key),
            _ => None,
        }
    })
}

#[cfg(test)]
#[path = "../tests/support/placeless.rs"]
mod placeless;

#[cfg(test)]
mod tests {
    use super::Gallery;
    use super::placeless::placeless;
    use armature_egui::dates::{self, Date};
    use armature_egui::foundations::{self, Theme};
    use egui_kittest::Harness;

    /// Every node a screen reader can find has a place on screen, in every
    /// section of the gallery.
    #[test]
    fn every_node_in_the_gallery_has_bounds_with_a_size() {
        let today = Date::new(2027, 3, 18).expect("2027-03-18 is a real date");
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1400.0, 9000.0))
            .with_max_steps(16)
            .with_context_setup(move |ctx| {
                foundations::install(ctx, Theme::default());
                dates::set_today(ctx, Some(today));
            })
            .build_ui_state(|ui, gallery: &mut Gallery| gallery.show(ui), Gallery::starting(today));
        harness.run();
        let found = placeless(&harness);
        assert!(found.is_empty(), "nodes without a place on screen:\n{}", found.join("\n"));
    }
}
