# armature-egui

Accessible [egui](https://github.com/emilk/egui) components that share the
[Armature](https://hex.pm/packages/armature) design system's token roles,
component names and observable behaviour.

Armature is a Phoenix component library. This crate is its egui companion. It
shares Armature's contract, not its code. The rule is idiomatic in each
language, visually and behaviourally in parity:

- The Rust API is natural egui. Each component takes `&mut Ui`, accepts
  closures for content, and returns a `Response` or a value that says what the
  person asked for. Your application owns its data, its selection and its
  filtering.
- What a person sees and does matches Armature's Phoenix components: token
  values, spacing, type scale and weights, radii, borders, focus rings,
  selected states, default words, keyboard behaviour and focus movement.
  Armature is the visual reference.
- Full keyboard behaviour is the norm, not the exception. Every interactive
  component has the keyboard model its
  [WAI-ARIA Authoring Practices](https://www.w3.org/WAI/ARIA/apg/patterns/)
  pattern defines, in Armature and here. The keys are listed under
  [Keyboard](#keyboard), and tests press them.

Where egui cannot match Armature, the gap is listed under
[Known gaps](#known-gaps).

## Install

```toml
[dependencies]
armature-egui = "0.1"
egui = "0.38"
```

The crate depends on `egui` only. Your application chooses its integration,
such as `eframe`.

## Quick start

Install the theme once, then draw components and apply what they report:

```rust,no_run
use armature_egui::foundations::{self, Theme};
use armature_egui::molecules::{self, Field, PageHeading, ThemeSwitchLabels};

fn setup(ctx: &egui::Context) {
    foundations::install(ctx, Theme::default());
}

fn draw(ui: &mut egui::Ui, name: &mut String, theme: &mut egui::ThemePreference) {
    let heading = PageHeading::new("Settings").description("Choose how the application looks.");
    let choice = molecules::page_heading(ui, &heading, |ui| {
        molecules::theme_switch(ui, *theme, &ThemeSwitchLabels::default())
    });
    if let Some(choice) = choice {
        *theme = choice;
        ui.ctx().set_theme(choice);
    }
    let error = name.trim().is_empty().then_some("Enter a name.");
    ui.add(Field::new("name", "Name", name).hint("The name people use.").error(error));
}
```

Run the gallery in light and dark. Its three tables show a simple list,
independent note forms and a single selection with an inspector. Try opening
both notes and sorting while you edit.

```bash
cargo run --example gallery
```

## Components

[UX-CONTRACT.md](UX-CONTRACT.md) is the contract both libraries implement:
what must match, the keys, semantics and default words of each component.
[PARITY.md](PARITY.md) lists every Armature component and the state of its
egui counterpart.

| Armature level | Armature name | armature-egui | Notes |
| --- | --- | --- | --- |
| Foundations | token contract | `foundations::{Palette, Theme, install, palette, emphasis, tabular}` | Colour roles, measurements and Barlow; see below. |
| Atoms | `button` | `atoms::button`, `atoms::Button` | `ButtonVariant::{Primary, Secondary}`; `Button` adds the error tone, leading or trailing icons, and `busy`: a spinner over the words, no click, and the focus kept. |
| Atoms | `eyebrow` | `atoms::eyebrow` | Small upper-case muted context. |
| Atoms | `label` | `atoms::label` | Emphasised words that name a control; pass its id to the control. |
| Atoms | base prose | `atoms::Paragraph` | Body text in ink, or muted, wrapping at Armature's 1.5 line height, in the base size or a notice's control size. Use it for your own words in panels, dialogs, sheets and notices. |
| Atoms | `input` | `atoms::Input` | Single-line text; accessible name or visible label, placeholder, invalid, disabled, and a type (`InputType`: password, email, url, tel, search, number, date, time), a date or time edited in parts; `min`, `max` and `step` as HTML's. |
| Atoms | `textarea` | `atoms::Input::multiline` | Multiline text of a given number of rows. |
| Atoms | `select` | `atoms::Select` | Select-only combobox; returns the chosen index. Options can sit in named `OptionGroup`s, as `optgroup`s; `fill` takes the given width; `submits` makes Enter on the closed select submit, read from `show_output`; `invalid` draws the error border. |
| Atoms | `select` (multiple) | `atoms::MultiSelect` | A multi-selectable list box of options the application flags as chosen; `rows` sets how many show, four unless set; `invalid` draws the error border. |
| Atoms | `icon` | `atoms::icon`, `icons::Icon`, `icons::Glyph` | Armature's 36 Lucide glyphs, or the application's own SVG markup, as vectors; hidden from assistive technology. |
| Atoms | `link` | `atoms::link` | Accent, underlined words; Enter follows it, Space does not. |
| Atoms | `menu_item` | `atoms::MenuItem` | One action in a menu; error tone; a disabled item stays focusable. |
| Atoms | `tab` | `atoms::Tab` | One tab in a tab list: muted words, or ink with the selected cue bar when selected. |
| Layouts | `stack` | `layouts::stack` | Children stacked vertically with the 16 point gap. |
| Layouts | `cluster` | `layouts::cluster` | Children in a row, centred across it, with the 16 point gap; wraps when space runs out. |
| Layouts | `grid` | `layouts::grid` | Equal columns at least 192 points wide, as many as fit; one column below 520 points. |
| Layouts | `split` | `layouts::split` | Two equal regions side by side; stacked when two 192 point regions no longer fit. |
| Layouts | `split` with a separator | `layouts::ResizableSplit` | A split whose separator resizes the panes by drag or keys; the application keeps the primary pane's share, a whole percentage. |
| Layouts | the `armature-nav-layout` container | `layouts::nav_layout` | A region whose width decides between a grouped navigation's links and its picker; the app shell's content area is one. |
| Atoms | `spinner` | `atoms::Spinner` | A turning ring, a polite status named "Loading" unless given other words, which it can show. |
| Atoms | `meter` | `atoms::Meter` | A value in a known range, such as disk use: the label and value words above a round-ended bar, filled in ink, or in the success, warning or error tone that HTML's meter regions give the value. |
| Atoms | `progress` | `atoms::Progress` | A labelled bar: determinate with its value words, the percentage by default, or indeterminate with a moving segment. |
| Atoms | `disclosure` | `atoms::disclosure` | A full-width button with a chevron that shows or hides the content it controls. |
| Atoms | `timestamp` | `atoms::Timestamp` | A moment in UTC in words: a date, a date and time (the default) or a precise time, or relative words such as "5 minutes ago" that keep current, with the exact moment beside them in muted words; a label, the application's own words, recorded words and "Not recorded" for no moment. |
| Atoms | `status` | `atoms::status` | Short status words in a chip tinted by `Tone`; not interactive. |
| Molecules | `page_heading` | `molecules::page_heading` | Title (level 1 heading), eyebrow, description, actions. |
| Molecules | `field` | `molecules::Field` | Visible label, persistent hint, placeholder, error. `input_type` gives the input's type; `textarea` makes it a text area. |
| Molecules | `field` (select) | `molecules::SelectField` | A `Select` with a visible label, persistent hint and error. A prompt is the first option. |
| Molecules | `field` (select, multiple) | `molecules::MultiSelectField` | A `MultiSelect` with a visible label, persistent hint and error. |
| Molecules | `field` (checkbox) | `molecules::CheckboxField` | A box before its emphasised label in one clickable row, with hint and error beneath. |
| Molecules | `field` (switch) | `molecules::SwitchField` | A setting that applies at once: a track and thumb before the label in one clickable row, with hint and error beneath. |
| Molecules | `field` (range) | `molecules::SliderField` | A value from a range, with one thumb: the label and the value with its unit above a track filled to the thumb; arrows, Page Up and Page Down, Home and End, and the pointer move it on the steps. |
| Molecules | `radio_group` | `molecules::RadioGroup` | A legend above one radio per row, some of them disabled `RadioOption`s, each with an optional description under its label; `RadioLayout::Cards` draws each option as a card in equal columns that stack when narrow, checked by a click anywhere on it. One Tab stop; the arrow keys move and check. |
| Molecules | `collapsible` | `molecules::collapsible` | A disclosure button and the content it shows while the application keeps it open. |
| Molecules | `notice` | `molecules::notice`, `molecules::result_notice`, `molecules::NoticeWords` | `atoms::Tone::{Neutral, Success, Warning, Error}`. A success, warning or error notice shows its tone icon and starts with its tone in words for assistive technology, titled or not; a neutral one has neither. `result_notice` reports a result: an atomic polite status, or an alert for an error. |
| Molecules | `theme_switch` | `molecules::theme_switch` | System, Light or Dark; uses `egui::ThemePreference`. |
| Molecules | `confirm_dialog` | `molecules::ConfirmDialog` | A modal question with Cancel before Confirm; error tone; returns a `ConfirmIntent`. |
| Molecules | `empty_state` | `molecules::empty_state` | An optional title, the explanation (muted after a title, ink alone), and zero or more actions. |
| Molecules | `pagination` | `molecules::pagination` | Range status, page-size select, Previous and Next; returns a `PaginationIntent`. |
| Molecules | `breadcrumb` | `molecules::Breadcrumb` | The trail from the top page to the current one in a navigation landmark: links to the pages above, the current page as plain words, muted chevrons between; wraps on a narrow screen; returns the page followed. |
| Molecules | `identifier` | `molecules::Identifier` | A technical value, such as a record ID or a commit SHA, shown exactly in the monospace face and wrapping anywhere; `copy` adds a copy button named for what it copies, with "Copied" or the failure words in a polite status for 4 seconds. |
| Molecules | `facts` | `molecules::facts` | A description list: small muted labels, emphasised values. |
| Molecules | `record_header` | `molecules::record_header` | Level 2 title, context, status badge, actions, divider beneath. |
| Molecules | `icon_button` | `molecules::IconButton` | A square icon-only button named in words, with a base-set or the application's own glyph; a toggle when `pressed`. |
| Molecules | `toolbar` | `molecules::Toolbar` | Groups of controls with separators, a wrapping row or vertical; one Tab stop. |
| Molecules | `table_frame` | `molecules::TableFrame` | A captioned native table with independent controls in reading order. |
| Molecules | `table_heading` | `molecules::TableHeading` | A column with optional sort button, numeric alignment and row heading. |
| Molecules | `table_detail` | `molecules::TableDetail` | A disclosure linked to its full-width detail row. |
| Molecules | `table_toolbar` | `molecules::TableToolbar` | A named search with a clear button, a polite result count and trailing actions above a list or table; returns a `TableToolbarIntent`. |
| Molecules | `list_row` | `molecules::ListRow` | Single-select listbox option, named by its label, with a muted second line. |
| Molecules | `message` | `molecules::Message`, `molecules::message_marker` | One turn in a conversation: the speaker and time, the words, a status (an error status in the error colour) and a note, on a bordered surface at most 85% wide, paper at the inline start for someone else and recessed at the end for the reader; a marker is a centred muted line between turns. |
| Molecules | `step_list` | `molecules::StepList`, `molecules::StepListState` | The stages of a piece of work or a flow, as an ordered list: each step's number (optional), title and state in words (not started, current, running, done or failed, or the step's own words through `in_words`), with an optional detail; the current step is marked current. A step with no state (`None`) is an ordered stage only. |
| Molecules | `trace` | `molecules::Trace`, `molecules::StepState` | The steps behind a reply, such as the tools an agent called, behind a collapsed disclosure: an ordered list of steps, each with its state (running, done or failed) in words at the inline end, and a step with details is a disclosure of its own. |
| Organisms | `side_nav` | `organisms::SideNav` | A navigation landmark of links on the dark rail, with an optional brand (mark, title as a home link, subtitle), caption and footnote (words, or drawn with `footnote_ui`); marks the current page and returns the link chosen. |
| Organisms | `top_bar` | `organisms::top_bar` | A banner named by its context, shown in small muted words, with the actions at the trailing end, or under the context when they do not fit. |
| Organisms | `grouped_nav` | `organisms::GroupedNav` | Captioned groups of links; inside a nav layout narrower than 760 points, a labelled select of the destinations with a Go button. Returns the `Destination` chosen. |
| Organisms | `panel` | `organisms::panel` | A paper region named by its level 2 heading, with actions. |
| Organisms | `action_menu` | `organisms::ActionMenu` | An ellipsis icon trigger or a text trigger with a chevron, opening a menu of items in optional named groups; returns the item activated. |
| Organisms | `dialog` | `organisms::Dialog` | A modal dialog for a short task: title bar with Close, contents, optional trailing actions; reports a close request. |
| Organisms | `sheet` | `organisms::Sheet` | A dialog the full height of the window at its trailing edge, for the details of one thing; modal, or non-modal beside a usable page. |
| Organisms | `calendar` | `organisms::Calendar` | A month of days to choose one from, between month buttons, with `min`, `max`, the week's first day and the words as parameters; marks today and keeps to the months of its bounds. |
| Organisms | `date_picker` | `organisms::DatePicker` | A date field with a calendar button that opens the calendar in a dialog below the input; choosing a day fills the field and reports a change, as typing does. |
| Organisms | `combobox` | `organisms::ComboboxField` | A text input whose popup lists the options the application's closure gives for the typed words, each with an optional muted detail; Enter or a click chooses one, and the value is the chosen option, never the typed words; a clear button. |
| Organisms | `tree_grid` | `organisms::TreeGrid` | Rows that expand and collapse with columns of cells, as the application's `TreeNode`s and `TreeState`; rows and cells both take the focus, single-select, sort headings, and a parent's children can load later. |
| Organisms | `tree_view` | `organisms::TreeView` | Nested nodes to expand, collapse and select, single-select or multi-select, as the application's `TreeNode`s and `TreeState`; a parent's children can load later, with the parent busy until they arrive. |
| Organisms | `feed` | `organisms::Feed` | A scrolling list of articles, such as an activity stream, that asks the application for more at either end as the reader reaches it, with a spinner while it loads and "No items" when it is empty; the application draws each article and gives its label and description words. |
| Organisms | `tabs` | `organisms::Tabs` | A tab list with the selected tab's panel, in a row or vertical; the caller owns the selection. |
| Organisms | `conversation` | `organisms::Conversation` | A log of messages, oldest first, that opens at the newest and follows new messages while the reader is there; scrolled back, a jump control counts the new messages and goes back. "Nothing has been said yet." when it is empty. |
| Organisms | `attachments` | `organisms::Attachments`, `AttachedFile`, `FileState` | A named group of files, each a row with its name (a link when it opens), kind and size; an upload shows its progress in place of the name and a failed file says why. With `removable`, each has a remove button; "No files attached." when it is empty. |
| Organisms | `composer` | `organisms::Composer`, `ComposerOutput` | Where the reader writes their next message: a labelled text area, where Enter sends, and a primary "Send" button below it at the inline end. The application takes the message and clears it, or keeps it with an error. |
| Organisms | `drop_zone` | `organisms::DropZone`, `DropZoneOutput` | Where a person drops files to upload, with "Choose files" for everyone who does not drag; it reports the dropped files and when to open the platform's file chooser, which is the application's. |
| Organisms | `reorderable_list` | `organisms::ReorderableList`, `ReorderableItem`, `Reordered` | A list a person puts in order with each item's move button, by the keys or a drag; every step is announced, and the application gets the item and its new position on a drop and keeps the order. |
| Organisms | `toast_group` | `organisms::ToastGroup` | One message per kind (error, warning, success, info) and a connection toast, stacked at the top trailing corner; returns the kind to clear. |
| Organisms | `data_table` | `organisms::DataTable` | Columns, sort headings, selectable rows, density, empty words or content; a keyboard grid when it sorts or selects. `cell_text` and `cell_detail` draw cell text. |
| Organisms | `inspector` | `organisms::Inspector` | A details region on the canvas: a complementary landmark named by its level 2 heading; takes the focus when a skip link asks. |
| Templates | `app_shell` | `templates::AppShell` | The application frame: a skip link, the side navigation as a rail (narrower under 800 points, a row above the page under 520), the top bar, and the main region named by its page heading. The application draws the top bar's actions, the heading's actions and the content, which is a nav layout. `focus_heading` moves the focus to the page heading after the rail changes the page. Returns what the rail returns. |
| Templates | `table_inspector` | `templates::TableInspector` | Search, data table, pagination and details, with toolbar `actions`. |
| Templates | `list_inspector` | `templates::ListInspector` | Search, rows, empty state and details, with toolbar `actions`. |

### Page heading

`page_heading` takes a `PageHeading` (a title, an optional eyebrow and an
optional description) and a closure that draws the page's actions at the
trailing edge. The title is a level 1 heading. Armature's Phoenix
`page_heading` has no description; the egui one keeps it because both
prototypes needed one.

### Empty state

`empty_state` has an optional title, an explanation and a closure that adds
zero or more actions through `EmptyStateActions::add`. Pass the title, or
`None` when the explanation is the one message. The title is emphasised
words, not a heading; after it the explanation is muted, and alone it is
ink. Everything is centred and wraps, inside
Armature's empty-state padding (24 vertical, 16 horizontal) with 8 between
parts. The actions sit in a row that wraps, each line centred, 8 apart. It
has no surface or border of its own and never announces itself.

### Field

`Field` merges two prototypes. The label is visible and names the control.
The hint stays visible beneath the control. The error appears beneath the hint,
draws the control's boundary in the error colour, and reports the control as
invalid. The hint and the error describe the control for assistive technology.
A placeholder is separate example text inside the empty control; it never
replaces the hint. The field fills the width its layout gives it, so constrain
it with `Ui::set_max_width` or a column. Its id comes from the salt you give
it, so focus and cursor survive redraws.

### ListRow

`ListRow` is one selectable row: a single-select listbox option named by its
label, with an optional muted second line that describes it. Put rows in a
`Ui` whose accessibility role is `ListBox`, named for what it lists:

```rust
use armature_egui::molecules::ListRow;

fn trees(ui: &mut egui::Ui, alder_selected: bool) -> bool {
    let listbox = egui::UiBuilder::new()
        .accessibility_role(egui::accesskit::Role::ListBox)
        .accessibility_label("Trees");
    ui.scope_builder(listbox, |ui| {
        let row = ListRow::new("alder", "Alder").secondary("Wet ground");
        ui.add(row.selected(alder_selected)).clicked()
    })
    .inner
}
```

A row is at least 44 points tall, its 1-point `line` divider included, and
grows with its text, which wraps. The text sits 12 from the top and bottom and
16 from the sides, so a one-line row is 44.5 and a two-line row is 61. The
label is 13 points at weight 600 with a 19.5 line height; the second line is
11 points at weight 400 with a 16.5 line height. Hovered and focused rows take
the `hover` surface. A selected row takes the `selected` surface and a
cue-width bar in `accent` along its leading edge. The focus ring is drawn 3
points inside the row, so on a focused, selected row it covers the bar.

### ListInspector

`ListInspector` is Armature's `list_inspector`: a searchable list beside the
details of the selected record, on a paper panel with a 1-point `line` border
and a 6-point radius. `ListInspector::new(id_salt, list_label)` takes the
name of the list box, such as "Trees"; as in Armature, it has no default.
Each frame you pass the query, the records that match it and the selected key.
`show` returns a `ListInspectorIntent`:

- `QueryChanged(text)`: store the text and filter again.
- `Selected(key)`: store the selection.
- `ClearSearch`: clear the query. The search has the focus again.

The toolbar holds the search and the result count. The search is 240 points
wide and 32 tall, with a leading search icon. It has no visible label; its
accessible name is "Search records". While the query is not empty, a clear
button sits inside its trailing edge. The count ("50 results", with digits
grouped as in "1,234 results") sits 12 points after the search and is a polite
live region.

The rows are `ListRow` options in a single-select list box, and the list is
one Tab stop. Tab lands on the selected row, or on the first row when none is
selected, and Shift+Tab leaves the list. Up and Down move to the previous and
next row, and Home and End to the first and last. Movement stops at the ends.
Selection follows the focus, so each move returns `Selected(key)`; Enter and
Space also select. Several presses in one frame apply in order, so rapid
presses end with the focus and the selection on the same row. The focused row
scrolls into view, and the focus survives redraws.

When a search finds nothing, the list shows an empty state titled "No
matching records" that names the query ("No records match “alder”.") and
offers "Clear search". Either clear action returns the focus to the search
and leaves the selection alone. With no query and no records the list shows
the plain words "No records to display.". The selection status ("No record
selected." until you pass another) is not drawn; it is a polite live region
for assistive technology. The details region is headed "Record details" (a
level 2 heading, 14 points at weight 600) and sits on the `canvas` surface
beside the list when the template is at least 704 points wide (Armature's
`44rem` container query), and below it when it is not.

Every word is configurable for translation. The no-results explanation and
the count are functions, so a translation controls the word order:

| Builder method | Default |
| --- | --- |
| `new(id_salt, list_label)` | none: name the list box |
| `inspector_title` | "Record details" |
| `selection_label` | "No record selected." |
| `search_label` | "Search records" |
| `clear_label` | "Clear search" |
| `count_label` | a function giving "1,234 results" |
| `empty_label` | "No records to display." |
| `no_results_title` | "No matching records" |
| `no_results_label` | a function giving "No records match “query”." |

### Search options

`TableToolbar`, `ListInspector` and `TableInspector` accept
`.search_placeholder("Name or group")`, `.search_maxlength(80)` and
`.search_debounce(std::time::Duration::from_millis(250))`. The placeholder
leaves the accessible `search_label` intact. The limit counts UTF-16 code
units, like HTML. Changes report immediately by default. During a delay the
field shows the latest edit while results reflect the application query.
Typing restarts the delay. Enter submits a pending change. Clearing cancels
it and returns focus to the field. Replacing the application query also
discards pending text.

### TableFrame

Use `molecules::TableFrame` when individual controls belong in Tab order.
`show` draws ordinary rows. `show_with_details` adds the application's
expanded rows. Both return the requested sort key. `TableHeading` is the
same type as `organisms::Column`. Its `row_label()` marks a native row
heading. For a responsive column, omit its heading and cell together.

```rust
# egui::__run_test_ui(|ui| {
use armature_egui::atoms;
use armature_egui::molecules::{TableFrame, TableHeading};
use armature_egui::organisms::cell_text;

let headings = [TableHeading::new("Name").row_label(), TableHeading::new("Notes")];
let mut open = [false, true];
let mut drafts = [String::new(), String::new()];
let names = ["Alder", "Birch"];
let mut toggle = None;
TableFrame::new("notes", "Field notes", &headings).show_with_details(
    ui, &[0, 1],
    |&key| Some(open[key]),
    |ui, &key, column, detail| {
        if column == 0 {
            return cell_text(ui, names[key]);
        }
        let button = detail?.disclosure(ui, &format!("Notes for {}", names[key]));
        if button.clicked() {
            toggle = Some(key);
        }
        Some(button)
    },
    |ui, &key| {
        ui.add(atoms::Input::new("note", &mut drafts[key]).accessible_name(names[key]));
    },
);
if let Some(key) = toggle {
    open[key] = !open[key];
}
# });
```

Keep open flags and drafts in the application across frames, keyed by
stable record ids. Return `None` from the expansion closure to omit both
the disclosure and detail. Check access before applying edits. The detail
closure runs only for open rows. It spans the columns, wraps within the
visible width and takes its place in the accessibility tree directly after
the record. See [the gallery](examples/gallery/tables.rs) for sorting,
links, responsive headings and separate save buttons.

### DataTable

`DataTable` is Armature's `data_table`. `DataTable::new(id_salt, caption,
columns)` takes the caption that names the table and a slice of `Column`s.
A column has a label and can be `numeric()` (aligned to the trailing edge),
`sort_key(key)` (its heading is a sort button named "Sort by Name") and
`row_label()` (the column that names each row; emphasised in a selectable
table). `show(ui, rows, selected, cell)` takes your row keys, already sorted
and paged, the selected key and a closure that draws one cell. Draw text with
`cell_text` and a muted second line with `cell_detail`, both at Armature's 1.5
line height. When a cell's only content is one control, return that control's
`Response` so the grid can focus it; otherwise return `None`. `show` returns
`DataTableIntent::Sort(key)` or `DataTableIntent::Selected(key)`; you own the
sort, the order and the selection.

Cells are 13 points with 12 points above and below and 16 at the sides; a row
is at least 44 points tall (34 with `Density::Compact`, which has 6 above and
below) and grows with its content. Headings are 11 points at weight 600, muted,
on the `canvas` surface. Every second row takes the `stripe` surface unless
`striped(false)`; a hovered or focused row takes `hover`, and a selected row
takes `selected` and a `cue-width` `accent` bar on its leading edge. The sort
icon is faint (0.6 opacity) on an unsorted column. With no rows the table shows
"No records to display." (`empty_label`) or what `empty` draws.

A table that sorts or selects is a grid. It is one Tab stop, and the keys
are in the [Keyboard](#keyboard) table. A table that does neither is a plain
table: its scroll region is a Tab stop named by the caption, and the arrow
keys scroll it. Controls in a plain table's cells are ordinary Tab stops.

AccessKit roles: the table is `Grid` (or `Table` when plain) with its row and
column counts; rows are `Row`, with `selected` in a selectable table; header
cells are `ColumnHeader`, named by the column label, with the sort direction
on the sorted column; body cells are `GridCell` (or `Cell`); every row and cell
has its row and column index.

### TableInspector

`TableInspector` is Armature's `table_inspector`, built from the same parts as
`ListInspector`: the panel, the toolbar's search and count, the no-results
empty state and the details region. Between them it draws a selectable
`DataTable` and, below it, `pagination`. `TableInspector::new(id_salt,
caption, columns, pagination)` takes the page state as a `Pagination`; the
toolbar's count is its total across every page. `show(ui, query, rows,
selected, cell, details)` returns a `TableInspectorIntent`: `QueryChanged`,
`ClearSearch`, `Sort`, `Selected`, `Page` or `PageSize`. It has the list
inspector's word builders, plus `density`, `sort` and `sort_label`.

Tab moves from the search to the grid (one stop) and on to the page-size
select, Previous and Next.

## Tokens

Colour roles keep Armature's token names without the `--armature-` prefix,
in snake case: `--armature-control-border` is `Palette::control_border`.
Measurements are constants in `foundations` with the same names in upper case
(`--armature-space-4` is `SPACE_4`), converted at 16 points per rem.

The default values are hand-transcribed from Armature's stylesheet,
`priv/static/armature.css`, at Armature's current `main`. A release-time export
from Armature is the intended future source, so the two cannot drift.

| Armature token | `Palette` field | Light | Dark |
| --- | --- | --- | --- |
| `--armature-ink` | `ink` | `#233b34` | `#e1eadf` |
| `--armature-muted` | `muted` | `#58695e` | `#bbccbc` |
| `--armature-accent` | `accent` | `#245e49` | `#a8d3b4` |
| `--armature-on-accent` | `on_accent` | `#fffefb` | `#172a23` |
| `--armature-paper` | `paper` | `#fffefb` | `#20382f` |
| `--armature-canvas` | `canvas` | `#f4f2e9` | `#172a23` |
| `--armature-line` | `line` | `#c5cfc2` | `#657a6b` |
| `--armature-control-border` | `control_border` | `#687c6c` | `#9aaf9f` |
| `--armature-input-border` | `input_border` | `#687c6c` | `#9aaf9f` |
| `--armature-focus` | `focus` | `#845600` | `#f1bf64` |
| `--armature-success-bg` | `success_bg` | `#e6efe2` | `#294a36` |
| `--armature-warning-bg` | `warning_bg` | `#fbefd6` | `#514329` |
| `--armature-error-bg` | `error_bg` | `#fae6e0` | `#55332f` |
| `--armature-success-emphasis` | `success_emphasis` | `#2d5a3b` | `#b5dcbf` |
| `--armature-warning-emphasis` | `warning_emphasis` | `#6b4f12` | `#f0d08f` |
| `--armature-error-emphasis` | `error_emphasis` | `#9c3b2f` | `#f4b3a7` |
| `--armature-stripe` | `stripe` | `#f7f8f2` | `#243d32` |
| `--armature-hover` | `hover` | `#edf2e7` | `#304f3e` |
| `--armature-selected` | `selected` | `#e2ecd9` | `#365c43` |
| `--armature-selected-cue` | `selected_cue` | `#245e49` | `#a8d3b4` |
| `--armature-image-backdrop` | `image_backdrop` | `#fafaf8` | `#1c3229` |
| `--armature-recessed` | `recessed` | `#ebe9df` | `#142620` |
| `--armature-shadow` | `shadow` | ink at 24% | recessed at 90% |

Armature computes `--armature-shadow` with `color-mix`. The palette stores the
same colour as a translucent `Color32`.

| Armature token | Constant | Value |
| --- | --- | --- |
| `--armature-space-1`, `-2`, `-3`, `-4`, `-6` | `SPACE_1`, `SPACE_2`, `SPACE_3`, `SPACE_4`, `SPACE_6` | 4, 8, 12, 16, 24 |
| `--armature-space-half`, `-control`, `-input`, `-detail` | `SPACE_HALF`, `SPACE_CONTROL`, `SPACE_INPUT`, `SPACE_DETAIL` | 2, 6, 7, 10 |
| `--armature-space-notice`, `-text`, `-panel`, `-panel-content` | `SPACE_NOTICE`, `SPACE_TEXT`, `SPACE_PANEL`, `SPACE_PANEL_CONTENT` | 11, 14, 20, 22 |
| `--armature-radius-small`, `-base`, `-panel`, `-pill` | `RADIUS_SMALL`, `RADIUS_BASE`, `RADIUS_PANEL`, `RADIUS_PILL` | 4, 5, 6, 999 |
| `--armature-border-width`, `-cue-width` | `BORDER_WIDTH`, `CUE_WIDTH` | 1, 3 |
| `--armature-focus-width`, `-focus-offset` | `FOCUS_WIDTH`, `FOCUS_OFFSET` | 3, 3 |
| `--armature-control-height`, `-compact` | `CONTROL_HEIGHT`, `CONTROL_HEIGHT_COMPACT` | 36, 32 |
| `--armature-target-size` | `TARGET_SIZE` | 24 |
| `--armature-table-row-height` | `ROW_HEIGHT` | 44 |
| `--armature-table-row-height-compact` | `ROW_HEIGHT_COMPACT` | 34 |
| `--armature-sort-opacity` | `SORT_OPACITY` | 0.6 |
| `--armature-inspector-width` | `INSPECTOR_WIDTH` | 290 |
| `--armature-layout-min-width` | `LAYOUT_MIN_WIDTH` | 192 |
| `--armature-search-width` | `SEARCH_WIDTH` | 240 |
| `--armature-text-micro`, `-small`, `-control`, `-base`, `-large` | `TEXT_MICRO`, `TEXT_SMALL`, `TEXT_CONTROL`, `TEXT_BASE`, `TEXT_LARGE` | 11, 12, 13, 14, 16 |
| `--armature-text-heading`, `-page-heading` | `TEXT_HEADING`, `TEXT_PAGE_HEADING` | 20, 30 |
| `--armature-line-height` | `LINE_HEIGHT` | 1.5 |
| `--armature-text-eyebrow`, `--armature-tracking-eyebrow` | `TEXT_EYEBROW`, `TRACKING_EYEBROW` | 10, 1.6 |

### Target sizes

Armature grows its controls and targets to 44px under `(pointer: coarse),
(max-width: 40rem)`. The components do the same: `foundations::target_size`
and `foundations::control_height` give 44 points (`TARGET_COARSE`) once egui
has received a touch event, or while the viewport is at most 640 points wide
(`NARROW_VIEWPORT`), and the constants' values otherwise. egui reports no
pointer type, so a touch screen counts as a coarse pointer once it has been
touched; a mouse on the same machine keeps the larger targets from then on.

### Typeface

`install` adds Barlow, Armature's typeface, at weight 400 to the front of
egui's proportional family, and at weight 600 as an emphasis family. Labels,
titles, headings, buttons and row labels use the emphasis weight;
`foundations::emphasis(ui, size)` gives you the same font for your own text.
Fonts your application set before `install` stay as fallbacks. The Barlow files
are in `assets/fonts/` under the SIL Open Font License 1.1
(`assets/fonts/OFL.txt`).

Armature's prose is the base size at a 1.5 line height, so 14-point words
wrap 21 points apart. egui has no line height for a whole `Ui`: a line
height belongs to each piece of text, and `ui.label` wraps at the font's own
height, 17 points at 14. The components set Armature's line height on their
own words. For yours, inside panels, dialogs, sheets and notices, use
`atoms::Paragraph`:

```rust
# egui::__run_test_ui(|ui| {
use armature_egui::atoms::Paragraph;

ui.add(Paragraph::new("Birch grows well in wet ground and takes hard winters."));
ui.add(Paragraph::new("Updated an hour ago.").muted());
# });
```

Armature sets numeric cells, fact values, counts, ranges and progress values
with `font-variant-numeric: tabular-nums`, so every digit is one width.
egui shapes no OpenType features, so `install` also adds "Barlow Tabular", a
copy of each weight whose digits are Barlow's tabular figures, and
`foundations::tabular(ui, font)` gives `font` with them. The components use
it where Armature does. `scripts/tabular-fonts.py` makes the copies from the
Barlow files.

The icon glyphs are Armature's, vendored unchanged from Lucide 1.58.0, in
`assets/icons/lucide.txt` under the ISC licence (`assets/icons/LICENSE.txt`).
The crate draws them as vectors with egui's painter.

Only the tokens the components use have constants. The navigation rail tokens
are not here yet, because no component uses them.

### Your own colours

Build a `Palette` with your brand colours and check it against Armature's
contrast contract before you install it:

```rust
use armature_egui::foundations::{Palette, Theme};

let light = Palette { accent: egui::Color32::from_rgb(0x1d, 0x4e, 0x89), ..Palette::LIGHT };
assert!(light.contrast_failures().is_empty());
let theme = Theme { light, ..Theme::default() };
```

`contrast_failures` checks the same pairs as Armature's token table: text at
4.5:1 and control boundaries, focus and selection cues at 3:1 on every content
surface, and the success and warning emphasis colours, which a notice's tone
icon is drawn in, at 3:1 on paper and canvas.

### Pagination

`pagination` takes a `Pagination`: the page, the page count, and the first,
last and total record numbers, with optional page sizes. It draws the range
("26–50 of 2,000") at the leading edge and the controls at the trailing edge:
a select labelled "Records per page", then Previous and Next. Previous is
disabled on the first page and Next on the last, in Armature's disabled
treatment. It returns `PaginationIntent::Page` or `PaginationIntent::PageSize`;
your application changes its page state. The range is a polite live region,
and the controls are a navigation group named "Table pages". Every word is a
parameter.

## Keyboard

Each component follows its WAI-ARIA Authoring Practices pattern. Focus moves
with Tab and Shift+Tab between Tab stops; a composite widget is one Tab stop
and moves the focus inside itself with the keys below. Outside a composite
widget the arrow keys do not move the focus, as in a browser:
`foundations::install` stops egui moving it to the nearest widget in an
arrow's direction.

| Component | Pattern | Tab stops | Keys |
| --- | --- | --- | --- |
| `atoms::button` | Button | One; none when disabled | Enter or Space activates. |
| `molecules::IconButton` | Button, or toggle button when pressed is set | One; none when disabled | Enter or Space activates. A toggle reports its pressed state. |
| `molecules::Identifier` | Button, for its copy button | None without copy; the copy button with it | Enter or Space copies the value; the focus stays on the button. |
| `molecules::Trace` | Disclosure, twice over, on an ordered list; not a composite widget | The trace's button; while it is open, each button of a step with details, in order; a step without details is none | Enter or Space shows or hides the steps, or a step's details; the focus stays on the button. |
| `layouts::ResizableSplit` | Separator (splitter), vertical | One: the separator, between the panes' contents; none when the panes stack | Left and Right move it one step and stop at the bounds; Home and End go to the bounds. No other key moves it. A drag moves it with the pointer and settles on a whole percentage on release, without moving the focus. |
| `molecules::Toolbar` | Toolbar with its orientation; a named group is a group | One: the control last focused, at first the first | Left and Right (Up and Down when vertical) move between enabled controls and wrap; Home and End go to the ends. A control added with `add_field` keeps its own keys. Tab and Shift+Tab leave the toolbar. |
| `molecules::Field` | Text input, or the input of its type | One | Typing edits; Tab leaves. A number field steps by one with Up and Down. |
| `molecules::SelectField` | Select-only combobox | One | As `atoms::Select`. |
| `organisms::ComboboxField` | Combobox, list autocomplete with manual selection | One: the input; the popup and the clear button are none | Typing, Backspace and Delete edit the words and open the popup with no option in visual focus. Down and Up open it on the first or last option, then move and wrap; Alt+Down opens it with none, Alt+Up closes it. Enter chooses the option in visual focus, or closes an open popup; on a closed popup it keeps the focus and `show_output` reports it as `submitted`. Escape closes the popup, then empties the input and clears the choice. Home, End, Left and Right move the text cursor and leave the options. Tab never chooses: leaving closes the popup, clears the choice of an empty input and otherwise shows the chosen words again. The focus stays in the input; the option in visual focus is its active descendant. |
| `organisms::TreeView` | Tree, single-select or multi-select | One: the focused node; else the selected node, the first selected in a multi-select tree, or the first node when that one is hidden | Down and Up move without wrapping; Home and End go to the first and last visible node. Right expands a collapsed parent, then moves to its first child; Left collapses an expanded parent, then moves to the parent. `*` expands the focused node's collapsed siblings. A printable character moves to the next node starting with it, one character at a time. Single-select: Enter or Space selects. Multi-select: Space or Enter selects or unselects; Shift+Down and Shift+Up move and select or unselect; Shift+Space selects from the node last selected or unselected; Ctrl+A selects every visible node or unselects them all. Selection never follows the focus. |
| `organisms::TreeGrid` | Treegrid, single-select | One: the row or cell focused last; else the selected row, or the first row when that one is hidden | On a row: Down and Up move without wrapping; Home and End go to the first and last row. Right expands a collapsed parent, then moves to the row's first cell; Left collapses an expanded parent, then moves to the parent row. In a cell: the arrows move one cell; Left in the first cell returns to the row; Home and End go to the first and last cell in the row; Ctrl+Home and Ctrl+End go to the first heading and the last cell. A cell with one control gives the focus to the control. Enter or Space selects the row; Enter on a sort heading sorts. Selection never follows the focus. A click on a chevron expands or collapses and keeps the focus where it was, but moves it to the parent when the parent hides it. |
| `organisms::Feed` | Feed of articles; not a composite widget | Each article, then the controls inside it, in page order | With the focus on an article or inside one, Page Down and Page Up move it to the next or previous article; on the last or first, when the application has more, they ask for more and move on when it arrives, and otherwise do nothing. Ctrl+End moves the focus to the first control after the feed, Ctrl+Home to the last one before it. A text input, select or multiple select inside an article keeps these keys. A click on an article focuses it. |
| `organisms::Conversation` | Log, a polite live region | One: the log; then the controls inside its messages, in order, then the jump control while it shows | Up and Down scroll a line; Page Down and Space scroll a page, Page Up and Shift+Space back a page; Home and End go to the oldest and newest message. The jump control's Enter or Space goes to the newest and moves the focus to the log. |
| `organisms::Attachments` | Group of a list of files; not a composite widget | Each file's link, then its remove button, in order; the group and the files are none | Enter on a link opens the file; Enter or Space on a remove button removes it. When a file leaves with the focus on one of its controls, the focus moves to the same control on the file in its place, or on the one before it when it was the last, else to that file's first control; with none left, to the group. |
| `organisms::Composer` | Multi-line text box and a button; no APG pattern | The text box, then Send; none for Send while it is disabled | Enter, Ctrl+Enter and Cmd+Enter send; Shift+Enter and Alt+Enter start a new line. Enter while an input method composes is the input method's. While the message is only spaces, or Send is disabled, Enter does nothing. A send from Send moves the focus to the box. |
| `organisms::DropZone` | Group with a button; no APG pattern | One: "Choose files"; the zone is none | Enter or Space reports `choose`, and the application opens the file chooser. Dropping is for a pointer only. |
| `organisms::ReorderableList` | List of items, each with a toggle button; Armature's own pattern, as the APG has none | Each move button, in the list's order, then the controls in each item | Space or Enter picks the item up or drops it. While it is picked up, Up and Down move it one place, Home and End to the top and the bottom, and Escape, Tab or a press elsewhere puts it back. |
| `atoms::MultiSelect`, `molecules::MultiSelectField` | Listbox, multi-select, recommended selection model | One; none when disabled | The focus enters on the first chosen option, else the first. Up and Down move without wrapping; Home and End go to the ends. Space chooses or unchooses the focused option. Shift+Up and Shift+Down move and choose or unchoose the option they land on. A click chooses or unchooses an option. |
| `molecules::CheckboxField` | Checkbox, dual-state | One: the row; none when disabled | Space checks or unchecks it; Enter does not. A click on the label checks or unchecks it. |
| `molecules::SliderField` | Slider, one thumb | One; none when disabled | Right and Up increase the value by a step, Left and Down decrease it; Page Up and Page Down move a tenth of the range, and at least a step; Home and End go to the minimum and maximum. Every key stops at the ends, and a key with a modifier does nothing. A press on the track moves the thumb there and takes the focus; a drag follows the pointer on the steps. A click on the label focuses the slider. |
| `molecules::RadioGroup` | Radio group, in the list or cards layout | One: the checked radio; with none checked, the first (Tab) or the last (Shift+Tab) | Down and Right check the next radio, Up and Left the previous, wrapping and skipping disabled ones; Space checks the focused radio. A click on a card checks it. |
| `molecules::theme_switch` | Radio group | One: the checked choice | Right or Down checks the next choice, Left or Up the previous, wrapping at the ends. Space checks the focused choice. |
| `molecules::ConfirmDialog` | Alert dialog, modal | Cancel and Confirm only, in that order; the page behind takes no focus | Opening focuses Cancel. Tab and Shift+Tab move between the two and wrap. Enter or Space activates the focused button. Escape cancels. On closing, the focus returns to the widget that opened the dialog, or to `return_focus` when that widget is gone. |
| `molecules::empty_state` | Its actions | One per action, in reading order | Each action's own keys. |
| `molecules::pagination` | Select-only combobox and buttons | The select, Previous and Next, in reading order | The select: closed, Down, Up, Enter or Space opens it at the chosen size, Home or End at the first or last. Open, Up and Down move without wrapping, Home and End go to the ends, Enter or Space chooses, Escape closes, Tab chooses and moves on. Focus stays on the select. |
| `organisms::ActionMenu` | Menu button | One: the trigger. Open, the focus is in the menu | On the trigger, Enter, Space or Down open the menu on the first item, Up on the last. In the menu, Down and Up move and wrap, Home and End go to the first and last item, and a character moves to the next item starting with it. Enter or Space activates the item, closes the menu and focuses the trigger; a disabled item does nothing. Escape closes and focuses the trigger; Tab and Shift+Tab close and move on from the trigger. |
| `organisms::Dialog` | Dialog, modal | The dialog's own controls; the page behind takes no focus | Opening focuses `initial_focus`, else the first control after the title bar, else Close. Tab and Shift+Tab wrap inside. Escape asks to close, as Close does. On closing, the focus returns to the opener, or to `return_focus` when it is gone. |
| `organisms::Sheet` | Dialog, modal unless `.modal(false)` | Modal: as `Dialog`. Non-modal: the sheet's controls in the page's order | Modal: as `Dialog`. Non-modal: opening leaves the focus where it is; Tab and Shift+Tab move in and out without wrapping; Escape asks to close while the focus is in the sheet; closing returns the focus to the opener only if it was in the sheet. |
| `organisms::Tabs` | Tab list with its orientation; tabs with a selected state; the selected tab controls its panel, a tab panel named by that tab | One Tab stop on the selected tab, then the panel | Left and Right (Up and Down when vertical) move the focus and wrap; Home and End go to the first and last tab; moving does not select. Enter or Space selects the focused tab, and the focus stays on it. Shift+Tab from the panel returns to the selected tab. |
| `organisms::SideNav` | Navigation landmark of links; the current page's link is marked current | One per link, after the home link when the title is one | Enter or a click follows a link; Space does not, as on the web. |
| `organisms::GroupedNav` (links) | Navigation landmark of links in groups; the current page's link is marked current | One per link | Enter or a click follows a link; Space does not. |
| `organisms::GroupedNav` (picker) | Select-only combobox with option groups, and a button | The select, then Go | The select's keys, except that Enter on the closed select submits instead of opening it. Choosing an option never navigates. Go, or Enter on the closed select, returns the chosen destination; the focus stays on the control that submitted. |
| `organisms::ToastGroup` | Alert and status live regions | One per dismiss button, where the application draws the group; a toast itself is none | Enter or Space on Dismiss dismisses the toast and returns the focus to where it was before it entered the stack. A toast never takes the focus. |
| `molecules::TableFrame` | Named table in a scroll region | Region then controls in reading order | Arrows scroll the focused region. Tab and Shift+Tab visit controls. Enter follows links. |
| `molecules::TableHeading` | Column header | Each sort button | Enter and Space request sorting and keep focus on the button. |
| `molecules::TableDetail` | Disclosure and spanning row | Disclosure then open form controls | Enter and Space toggle one row and keep focus on its button. Inputs retain their editing keys. |
| `molecules::TableToolbar` | Named search input and clear button | Search then Clear when present | Text editing keys, Enter submits pending text, Enter or Space clears on the button. |
| `organisms::DataTable` (sorts or selects) | Grid | One: the cell focused last, else a cell in the selected row (its row-label column), else the first data cell | Up and Down move by row, Left and Right by column, without wrapping. Home and End go to the first and last cell in the row; Ctrl+Home (Cmd+Home) to the first header cell and Ctrl+End to the last data cell. Enter or Space on a sort heading returns `Sort` and keeps the focus there. In a selectable table, moving to another body row with Up, Down, Ctrl+Home or Ctrl+End selects it; Left, Right, Home, End and the header row do not; Enter or Space selects. A cell whose only content is one control focuses the control, and the control's own keys act; a selectable row's label cell focuses its row button. |
| `organisms::DataTable` (plain) | Scrollable region | The region, then each control in the cells | The arrow keys scroll the focused region. |
| `templates::AppShell` | Skip link, then the rail, banner and main landmarks | The skip link first, shown only while it has the focus; then the rail's links, the top bar's actions, the heading's actions and the content | Enter on the skip link moves the focus to the page heading, which takes no other focus and is no Tab stop; Tab and Shift+Tab move on from it to the next or previous control. A click on the hidden skip link does nothing. |
| `templates::TableInspector` | Skip link, search field, grid, pagination, and the details region as a complementary landmark named by its heading | The skip link (shown only while focused), the search, its clear button, the grid as one stop, the page-size select, Previous, Next | Enter on the skip link moves the focus to the details region, as in `ListInspector`. Otherwise as for each part. A page button that becomes disabled while focused (Next onto the last page) keeps the focus, reported as disabled; once left, it is no Tab stop. |
| `templates::ListInspector` | Skip link, search field, single-select listbox, and the details region as a complementary landmark named by its heading | The skip link (shown only while focused), the search field, its clear button, then the list as one stop | Enter on the skip link moves the focus to the details region, and Tab goes on into the details; the region is otherwise no Tab stop. In the list, Up and Down move to the previous or next row without wrapping, Home and End to the first or last; the selection follows the focus. Enter or Space selects the focused row. |

A radio group has no Home or End keys in the pattern or in native radio
buttons, so `theme_switch` has none.

## Accessibility

Components expose their names, roles and states through AccessKit, which egui
builds when an integration such as `eframe` enables its `accesskit` feature.
Headings carry a level. Fields carry their label, description and invalid
state. Rows report whether they are selected. The theme switch is a radio group
named "Theme" whose radio buttons are named "System", "Light" and "Dark".
The side navigation is a navigation landmark, named "Main" by default, whose
current link is marked as the current page. Grouped navigation is the same
kind of landmark; its picker is a combobox labelled by the navigation's name
and described by its hint, whose options sit in groups named as the link
groups are. The top bar is a banner landmark named by its context. The app shell's main
region is a main landmark labelled by its page heading. The list inspector's
result count and selection status are AccessKit status nodes marked as polite,
atomic live regions. Every interactive component draws Armature's focus ring,
and selection never rests on colour alone.

## Known gaps

These differences from Armature come from egui, not from a change in the
contract:

- Platform accessibility: the AccessKit tree has every role, name and state
  the tests check, but macOS does not show all of it.
  Expanded, invalid and live-region states, element frames and table cells
  are missing or wrong there, and no screen reader has confirmed that live
  regions are announced. PARITY.md, "Accessibility on macOS", has the
  details. The empty state never announces itself, on either side.
- Scrolling: egui draws its own thin scroll bar inside the list, where a
  browser follows the platform's scroll bar style.
- Multiple select: Armature's `select` with `multiple` is the browser's
  own list box, whose keys and look follow the platform. `MultiSelect` is
  drawn in Armature's tokens and takes the WAI-ARIA list box's recommended
  keys, in which no key needs a modifier: Space chooses, and a click
  chooses or unchooses without Ctrl or Command.
- Input types: the type sets the role assistive technology reports, a
  password is hidden, and Up and Down step a number by its `step` within
  its `min` and `max`. A date or time is edited in parts, as a browser's:
  Tab moves between them, Up and Down change the focused part and wrap,
  and digits type into it, as the contract writes down Chrome's rules. The
  parts are always in the en-CA order (year, month, day) on a 24-hour
  clock; a browser follows the person's locale, and en-CA, as many others,
  has a 12-hour clock with an AM/PM part.
  Today's date, which an empty year steps to, is the local date, from the
  system clock and time zone through `jiff`, or the date
  `dates::set_today` gave. A value out of range is
  reported invalid to assistive technology, as a browser reports it, with
  no error border, as in Armature. Neither has a picker button: Armature
  hides the browser's.
- Icons: the application's own glyph (`icons::Glyph::Svg`) is SVG markup
  drawn the way the base set is drawn: stroked outlines from `path`,
  `circle`, `line` and `rect` in a 24 by 24 space. Armature's inline SVG is
  whatever the browser renders, fills and other elements included.
- Reduced motion: egui does not read the platform's reduced-motion setting.
  The spinner and indeterminate progress stand still when
  `foundations::reduced_motion` is true, which is when the application sets
  `egui::Style::animation_time` to zero.
- Line height: `ui.label` wraps at the font's height, 17 points at 14,
  where Armature's prose wraps at 21. egui sets a line height on each piece
  of text, not on a `Ui`. The components set Armature's on their own words;
  use `atoms::Paragraph` for yours.
- Identifier: egui's clipboard reports no outcome, so a copy through
  `ui.add` always says "Copied"; `Identifier::show_with_clipboard` takes a
  clipboard that can refuse. A failed copy cannot select the value's text,
  because egui has no way to set a label's selection from code.
- Drop zone: egui has no file chooser, so "Choose files" reports
  `DropZoneOutput::choose` and the application opens the platform's
  chooser, such as with the `rfd` crate. egui says only that files hover
  over the window, so the zone uses the pointer's last position to decide
  whether they are over it.
- Reorderable list: egui has no cancelled drag, so a drag the platform
  cancels drops the item where the button is released. Escape during a
  drag puts it back.
- Text rendering: egui rasterises Barlow itself, so glyph shapes and hinting
  differ slightly from a browser's.

## License

MIT. See [LICENSE](LICENSE).
