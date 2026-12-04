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

Run the gallery to see every component, including the searchable list with
details, in light and dark:

```bash
cargo run --example gallery
```

## Components

| Armature level | Armature name | armature-egui | Notes |
| --- | --- | --- | --- |
| Foundations | token contract | `foundations::{Palette, Theme, install, palette, emphasis}` | Colour roles, measurements and Barlow; see below. |
| Atoms | `button` | `atoms::button` | `ButtonVariant::{Primary, Secondary}`. |
| Atoms | `eyebrow` | `atoms::eyebrow` | Small upper-case muted context. |
| Molecules | `page_heading` | `molecules::page_heading` | Title (level 1 heading), eyebrow, description, actions. |
| Molecules | `field` | `molecules::Field` | Visible label, persistent hint, placeholder, error. |
| Molecules | `notice` | `molecules::notice` | `Tone::{Neutral, Success, Warning, Error}`. |
| Molecules | `theme_switch` | `molecules::theme_switch` | System, Light or Dark; uses `egui::ThemePreference`. |
| Molecules | `empty_state` | `molecules::empty_state` | Title, explanation, zero or more actions. |
| Molecules | `pagination` | `molecules::pagination` | Range status, page-size select, Previous and Next; returns a `PaginationIntent`. |
| Molecules | `list_row` | `molecules::ListRow` | Single-select listbox option, named by its label, with a muted second line. |
| Templates | `list_inspector` | `templates::ListInspector` | Search, rows, empty state and details. |

### Page heading

`page_heading` takes a `PageHeading` (a title, an optional eyebrow and an
optional description) and a closure that draws the page's actions at the
trailing edge. The title is a level 1 heading. Armature's Phoenix
`page_heading` has no description; the egui one keeps it because both
prototypes needed one.

### Empty state

`empty_state` has a required title, an explanation and a closure for zero or
more actions. The title is emphasised words, not a heading. Everything is
centred and wraps, inside Armature's empty-state padding (24 vertical, 16
horizontal) with 8 between parts. It has no surface or border of its own and
never announces itself. Several actions stack vertically, centred, where
Armature lays them in a wrapping row.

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
| `--armature-space-control`, `-input`, `-detail` | `SPACE_CONTROL`, `SPACE_INPUT`, `SPACE_DETAIL` | 6, 7, 10 |
| `--armature-space-notice`, `-text`, `-panel` | `SPACE_NOTICE`, `SPACE_TEXT`, `SPACE_PANEL` | 11, 14, 20 |
| `--armature-radius-base`, `-panel`, `-pill` | `RADIUS_BASE`, `RADIUS_PANEL`, `RADIUS_PILL` | 5, 6, 999 |
| `--armature-border-width`, `-cue-width` | `BORDER_WIDTH`, `CUE_WIDTH` | 1, 3 |
| `--armature-focus-width`, `-focus-offset` | `FOCUS_WIDTH`, `FOCUS_OFFSET` | 3, 3 |
| `--armature-control-height`, `-compact` | `CONTROL_HEIGHT`, `CONTROL_HEIGHT_COMPACT` | 36, 32 |
| `--armature-target-size` | `TARGET_SIZE` | 24 |
| `--armature-table-row-height` | `ROW_HEIGHT` | 44 |
| `--armature-inspector-width` | `INSPECTOR_WIDTH` | 290 |
| `--armature-layout-min-width` | `LAYOUT_MIN_WIDTH` | 192 |
| `--armature-search-width` | `SEARCH_WIDTH` | 240 |
| `--armature-text-micro`, `-small`, `-control`, `-base`, `-large` | `TEXT_MICRO`, `TEXT_SMALL`, `TEXT_CONTROL`, `TEXT_BASE`, `TEXT_LARGE` | 11, 12, 13, 14, 16 |
| `--armature-text-heading`, `-page-heading` | `TEXT_HEADING`, `TEXT_PAGE_HEADING` | 20, 30 |
| `--armature-line-height` | `LINE_HEIGHT` | 1.5 |
| `--armature-text-eyebrow`, `--armature-tracking-eyebrow` | `TEXT_EYEBROW`, `TRACKING_EYEBROW` | 10, 1.6 |

### Typeface

`install` adds Barlow, Armature's typeface, at weight 400 to the front of
egui's proportional family, and at weight 600 as an emphasis family. Labels,
titles, headings, buttons and row labels use the emphasis weight;
`foundations::emphasis(ui, size)` gives you the same font for your own text.
Fonts your application set before `install` stay as fallbacks. The Barlow files
are in `assets/fonts/` under the SIL Open Font License 1.1
(`assets/fonts/OFL.txt`).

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
surface.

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
and moves the focus inside itself with the keys below.

| Component | Pattern | Tab stops | Keys |
| --- | --- | --- | --- |
| `atoms::button` | Button | One; none when disabled | Enter or Space activates. |
| `molecules::Field` | Text input | One | Typing edits; Tab leaves. |
| `molecules::theme_switch` | Radio group | One: the checked choice | Right or Down checks the next choice, Left or Up the previous, wrapping at the ends. Space checks the focused choice. |
| `molecules::empty_state` | Its actions | One per action, in reading order | Each action's own keys. |
| `molecules::pagination` | Select-only combobox and buttons | The select, Previous and Next, in reading order | The select: closed, Down, Up, Enter or Space opens it at the chosen size, Home or End at the first or last. Open, Up and Down move without wrapping, Home and End go to the ends, Enter or Space chooses, Escape closes, Tab chooses and moves on. Focus stays on the select. |
| `templates::ListInspector` | Search field, single-select listbox | The search field, its clear button, then the list as one stop | In the list, Up and Down move to the previous or next row without wrapping, Home and End to the first or last; the selection follows the focus. Enter or Space selects the focused row. |

A radio group has no Home or End keys in the pattern or in native radio
buttons, so `theme_switch` has none.

## Accessibility

Components expose their names, roles and states through AccessKit, which egui
builds when an integration such as `eframe` enables its `accesskit` feature.
Headings carry a level. Fields carry their label, description and invalid
state. Rows report whether they are selected. Theme choices are radio buttons
named "Theme: System", "Theme: Light" and "Theme: Dark". The list inspector's
result count and selection status are AccessKit status nodes marked as polite,
atomic live regions. Every interactive component draws Armature's focus ring,
and selection never rests on colour alone.

## Known gaps

These differences from Armature come from egui, not from a change in the
contract:

- Skip link: Armature's inspector templates start with a "Skip to Record
  details" link. Skip links are a web page mechanism, so `ListInspector` has
  none, and its toolbar starts at the top of the panel.
- Live regions: the result count and selection status are marked as live
  regions, but whether a screen reader announces their changes depends on the
  AccessKit platform adapter. That has not been verified with a screen reader.
  `notice` has no `result` option yet, and the empty state never announces
  itself, on either side.
- Coarse pointers: Armature grows targets to 44px under a coarse pointer or a
  narrow viewport. egui does not report the pointer type, so targets stay at
  their fine-pointer size.
- Empty-state actions: several actions stack vertically, centred, where
  Armature lays them in a wrapping row.
- Scrolling: egui draws its own thin scroll bar inside the list, where a
  browser follows the platform's scroll bar style.
- Text rendering: egui rasterises Barlow itself, so glyph shapes and hinting
  differ slightly from a browser's.

## License

MIT. See [LICENSE](LICENSE).
