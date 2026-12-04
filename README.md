# armature-egui

Accessible [egui](https://github.com/emilk/egui) components that share the
[Armature](https://hex.pm/packages/armature) design system's token roles,
component names and observable behaviour.

Armature is a Phoenix component library. This crate is its egui companion. It
shares Armature's contract, not its code. Each component keeps egui's natural
API: it takes `&mut Ui`, accepts closures for content, and returns a
`Response` or a value that says what the person asked for. Your application
owns its data, its selection and its filtering.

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
use armature_egui::molecules::{self, Field, ThemeSwitchLabels};

fn setup(ctx: &egui::Context) {
    foundations::install(ctx, Theme::default());
}

fn draw(ui: &mut egui::Ui, name: &mut String, theme: &mut egui::ThemePreference) {
    molecules::heading(ui, "Settings", Some("Choose how the application looks."));
    if let Some(choice) = molecules::theme_switch(ui, *theme, &ThemeSwitchLabels::default()) {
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
| Foundations | token contract | `foundations::{Palette, Theme, install, palette}` | Colour roles and measurements; see below. |
| Atoms | `button` | `atoms::button` | `ButtonVariant::{Primary, Secondary}`. |
| Molecules | `page_heading` | `molecules::heading` | Title and description. A level 1 heading. |
| Molecules | `field` | `molecules::Field` | Visible label, persistent hint, placeholder, error. |
| Molecules | `notice` | `molecules::notice` | `Tone::{Neutral, Success, Warning, Error}`. |
| Molecules | `theme_switch` | `molecules::theme_switch` | System, Light or Dark; uses `egui::ThemePreference`. |
| Molecules | `empty_state` | `molecules::empty_state` | Heading, explanation, optional action. |
| Molecules | (row label of `data_table`) | `molecules::ListRow` | Selectable row, named by its label. |
| Templates | (`table_inspector` for lists) | `templates::ListInspector` | Search, rows, empty state and details. |

### Field

`Field` merges two prototypes. The label is visible and names the control.
The hint stays visible beneath the control. The error appears beneath the hint,
draws the control's boundary in the error colour, and reports the control as
invalid. The hint and the error describe the control for assistive technology.
A placeholder is separate example text inside the empty control; it never
replaces the hint. The field fills the width its layout gives it, so constrain
it with `Ui::set_max_width` or a column. Its id comes from the salt you give
it, so focus and cursor survive redraws.

### ListInspector

`ListInspector` is a searchable list beside the details of the selected
record. Each frame you pass the query, the records that match it and the
selected key. `show` returns a `ListInspectorIntent`:

- `QueryChanged(text)`: store the text and filter again.
- `Selected(key)`: store the selection.
- `ClearSearch`: clear the query. The search field has the focus again.

When the query matches nothing, the list shows an empty state with a "Clear
search" action. With no query and no records it explains that there are no
records, without an action. Every word is configurable for translation.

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
| `--armature-space-2`, `-3`, `-4`, `-6` | `SPACE_2`, `SPACE_3`, `SPACE_4`, `SPACE_6` | 8, 12, 16, 24 |
| `--armature-space-control`, `-input`, `-detail` | `SPACE_CONTROL`, `SPACE_INPUT`, `SPACE_DETAIL` | 6, 7, 10 |
| `--armature-space-notice`, `-text`, `-panel` | `SPACE_NOTICE`, `SPACE_TEXT`, `SPACE_PANEL` | 11, 14, 20 |
| `--armature-radius-base`, `-pill` | `RADIUS_BASE`, `RADIUS_PILL` | 5, 999 |
| `--armature-border-width`, `-cue-width` | `BORDER_WIDTH`, `CUE_WIDTH` | 1, 3 |
| `--armature-focus-width`, `-focus-offset` | `FOCUS_WIDTH`, `FOCUS_OFFSET` | 3, 3 |
| `--armature-control-height`, `-compact` | `CONTROL_HEIGHT`, `CONTROL_HEIGHT_COMPACT` | 36, 32 |
| `--armature-target-size` | `TARGET_SIZE` | 24 |
| `--armature-table-row-height` | `ROW_HEIGHT` | 44 |
| `--armature-inspector-width` | `INSPECTOR_WIDTH` | 290 |
| `--armature-layout-min-width` | `LAYOUT_MIN_WIDTH` | 192 |
| `--armature-text-small`, `-control`, `-base` | `TEXT_SMALL`, `TEXT_CONTROL`, `TEXT_BASE` | 12, 13, 14 |
| `--armature-text-large`, `-heading` | `TEXT_LARGE`, `TEXT_HEADING` | 16, 20 |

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

## Accessibility

Components expose their names, roles and states through AccessKit, which egui
builds when an integration such as `eframe` enables its `accesskit` feature.
Headings carry a level. Fields carry their label, description and invalid
state. Rows report whether they are selected. Theme choices are radio buttons
named "Theme: System", "Theme: Light" and "Theme: Dark". Every interactive
component draws Armature's focus ring, and selection never rests on colour
alone.

## Differences from Armature

These come from egui, not from a change in the contract:

- Fonts: the crate uses egui's fonts. Armature's Barlow and its 600 weight are
  not bundled, so headings and labels are not emphasised by weight.
- Live regions: Armature's result notices and result counts announce
  themselves. egui exposes no live-region API yet, so `notice` has no
  `result` option.
- Coarse pointers: Armature grows targets to 44px under a coarse pointer or a
  narrow viewport. egui does not report the pointer type, so targets stay at
  their fine-pointer size.

## License

MIT. See [LICENSE](LICENSE).
