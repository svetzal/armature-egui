# Parity with Armature

This file is the release checklist for parity. It lists every component in
Armature's registry (`Armature.UI.Registry`) with the state of its egui
counterpart. Update it in the same commit as the component.

Armature reference: the `main` branch of the Armature repository. The shared
behaviour, keys and words are in `UX-CONTRACT.md`.

## States

- **Built**: the egui component has Armature's roles, keys and appearance.
- **Built, gaps**: it exists, and the gaps column says what is different.
- **Missing**: there is no egui counterpart yet.
- **Web only**: it does a job egui does another way; the reason column says
  which way. It does not block a release.

Usage counts are component calls in Bedrock, Roost and the system template.
They set the build order of the missing components.

## Atoms

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `eyebrow` | `atoms::eyebrow` | Built | |
| `button` | `atoms::button`, `atoms::Button` | Built | |
| `link` | `atoms::link` | Built | |
| `icon` | `atoms::icon`, `icons::Icon` | Built, gaps | Base set only: no consumer inline SVG. |
| `input` | `atoms::Input` | Built, gaps | Text and password only: no number, date or email types. A checkbox is `molecules::CheckboxField`. |
| `select` | `atoms::Select` | Built, gaps | One choice only: no `multiple` list box. |
| `textarea` | `atoms::Input::multiline` | Built | |
| `menu_item` | `atoms::MenuItem` | Built | |
| `tab` | `atoms::Tab` | Built | |
| `label` | `atoms::label` | Built | `visually_hidden` is `accessible_name` on the control. |
| `status` | `atoms::status` | Built | |

## Layouts

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `stack` | `layouts::stack` | Built | |
| `cluster` | `layouts::cluster` | Built | |
| `grid` | `layouts::grid` | Built | |
| `split` | `layouts::split` | Built | |

## Molecules

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `page_heading` | `molecules::page_heading` | Built | |
| `theme_switch` | `molecules::theme_switch` | Built | |
| `field` | `molecules::Field` | Built, gaps | Text input only; `CheckboxField` is the checkbox type. No select, textarea or other input types. |
| `notice` | `molecules::notice`, `molecules::result_notice` | Built | `result_notice` is the notice with `result` set. |
| `confirm_dialog` | `molecules::ConfirmDialog` | Built | |
| `empty_state` | `molecules::empty_state` | Built | Actions are added through `EmptyStateActions::add`, so the row can place and wrap them. |
| `list_row` | `molecules::ListRow` | Built | |
| `facts` | `molecules::facts` | Built, gaps | No tabular figures. |
| `table_toolbar` | | Built, gaps | Private: drawn only inside the inspector templates. Its `actions` slot is the templates' `actions`. |
| `icon_button` | `molecules::IconButton` | Built, gaps | Base-set glyphs only: no consumer inline SVG. |
| `toolbar` | `molecules::Toolbar` | Built | Controls are added through `ToolbarGroup::add`, and `add_field` for one that keeps its own keys, so the toolbar knows them. |
| `pagination` | `molecules::pagination` | Built, gaps | Tabular figures are not available. |
| `record_header` | `molecules::record_header` | Built | |

## Organisms

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `side_nav` | `organisms::SideNav` | Built | `footnote` takes words and `footnote_ui` draws the footnote slot. The narrow rail and the row layout are drawn only inside `templates::AppShell`, which measures the shell as Armature's container query does. |
| `top_bar` | `organisms::top_bar` | Built | |
| `grouped_nav` | `organisms::GroupedNav` | Built | The picker shows inside a `layouts::nav_layout` narrower than 760 points, as inside Armature's `armature-nav-layout` container. |
| `panel` | `organisms::panel` | Built | |
| `action_menu` | `organisms::ActionMenu` | Built | |
| `data_table` | `organisms::DataTable` | Built, gaps | Row-label cell takes the focus instead of a button; headings do not stay in view; no tabular figures. |
| `inspector` | | Built, gaps | Private: drawn only inside the inspector templates. |

## Templates

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `app_shell` | `templates::AppShell` | Built | The top actions, heading actions and content slots are one closure told which `ShellPart` to draw, an API shape the contract leaves to each side. The footnote slot is `SideNav::footnote_ui`. `focus_heading` is the counterpart of `heading_rest`: the application asks for it in the frame after the rail changes the page. |
| `table_inspector` | `templates::TableInspector` | Built | The toolbar's `actions` slot is `actions`. |
| `list_inspector` | `templates::ListInspector` | Built | |

## New in both libraries

Stacey chose these components for both libraries. Armature writes each one's
section of `UX-CONTRACT.md` as it builds it; the egui version follows that
section, in this order. Each row moves to its tier's table once Armature's
registry lists it.

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `field` type `checkbox` | `molecules::CheckboxField` | Built | Contract: "Checkbox field". The application owns the `bool`; there is no form submission, so no "true" or "false" values. |
| `toast_group` | `organisms::ToastGroup` | Built | The Phoenix flash becomes one application-owned message per kind; `show` returns the kind to clear. Its 8 seconds count egui's input time. |
| `dialog` | `organisms::Dialog` | Built | The actions slot is `show_with_actions`. |
| `sheet` | `organisms::Sheet` | Built | `.modal(false)` for the non-modal sheet. |
| `tabs` | `organisms::Tabs` | Built | The panel takes the selected index; the caller selects on `chosen`. |
| `field` type `switch` | `molecules::SwitchField` | Built | Contract: "Switch field". The application owns the `bool` and applies it on `changed`; there is no form submission, so no "true" or "false" values. |
| `radio_group` | `molecules::RadioGroup`, `molecules::RadioOption` | Built | The application owns the checked index, `None` for none. The circle is drawn in Armature's colours where a browser draws its own native radio, so the unchecked circle in the dark appearance is Armature's paper, not the browser's grey. |
| `progress` | `atoms::Progress` | Built | Reduced motion follows `foundations::reduced_motion`, because egui does not read the platform's setting (see the README's known gaps). The value words have proportional figures, as all text here does. |
| `spinner`, `button` `busy` | `atoms::Spinner`, `atoms::Button::busy` | Built | The application sets `busy`; nothing makes a button busy by itself, as the contract says of LiveView. Reduced motion as for `progress`. |
| `disclosure` | `atoms::disclosure` | Built | The caller gives the content's `Id`, which the button controls while expanded. |
| `collapsible` | `molecules::collapsible` | Built | An accordion is collapsibles in a `Ui` with no vertical item spacing, where Armature's block layout stacks them flush. |

## Counts

| State | Count |
| --- | --- |
| Built | 39 |
| Built, gaps | 10 |
| Missing | 0 |
| Web only | 0 |

## Accessibility on macOS

The kittest tests read AccessKit's tree inside the process. This section
records what the macOS accessibility API showed for the same tree, read from
outside the process. Update it when you repeat the check.

Method: the gallery (`cargo run --example gallery`, a debug build of eframe
0.38 with AccessKit) on macOS 27.2, read through System Events with
JavaScript for Automation: every element's role, subrole, title, value,
enabled state and help, and every attribute of chosen elements. Checked on
2026-12-04. The screen locked partway through, so the pass is partial.

What macOS shows as Armature intends:

- Roles and names. The theme switch and both radio groups are
  `AXRadioGroup`s named by their legends, with `AXRadioButton`s named by
  their labels and checked as the application set them. Switches are
  `AXCheckBox` with the `AXSwitch` subrole. The checkbox, text field, text
  area and select (`AXPopUpButton` with the chosen words as its value) are
  named by their visible labels. Links, buttons and headings have their
  words. Panels are `AXLandmarkRegion`s, the inspector details an
  `AXLandmarkComplementary` named by its heading, and pagination an
  `AXLandmarkNavigation`.
- Descriptions. A hint and an error reach `AXHelp`: the name field has "The
  name people use for it. Enter a name.", and the Delivery group its hint.
- Disabled states. The locked switch, Collect in store, Finish export and
  Previous have `AXEnabled` false.
- Progress. Each bar is an `AXProgressIndicator` named by its label, with
  `AXMinValue` 0, `AXMaxValue`, and the value words as `AXValue`.
- Status. The result count, the pagination range and both spinners are
  groups with the `AXApplicationStatus` subrole.

What macOS does not show, cause not yet found:

- Expanded state: the collapsible buttons and the select have no
  `AXExpanded` attribute, so a screen reader cannot say expanded or
  collapsed. The AccessKit tree has the state, as the kittest tests show.
- Invalid state: the name field with its error and the Contact radios have
  no `AXInvalid` attribute. The error words do reach `AXHelp`.
- Live regions: the status groups carry no `AXARIALive` attribute. Whether
  VoiceOver announces their changes is untested (see below).
- Frames: `AXFrame` places the name field at y = -1519 while the window is at
  y = 127 on a display 1117 points tall, and the radio groups' frames are
  empty. VoiceOver would draw its cursor in the wrong place.
- Tables: the `AXTable`'s `AXRow`s report no cells; the cells appear
  outside the table, under the window. VoiceOver's table navigation is likely
  to fail.
- List rows: the list inspector's rows are `AXStaticText` with `AXSelected`,
  not options.
- Activation: `AXPress` sent through System Events to Advance and Export
  records changed nothing. It is not known whether egui dropped the action or
  System Events did not deliver it.
- Load: while a spinner or indeterminate progress turns, the gallery repaints
  every frame (60 to 75 percent of a core in the debug build) and the
  accessibility queries slowed until they timed out.

Not checked, and left for a person with VoiceOver:

- Announcements: the result count, `result_notice`, toasts, and a radio
  checked by an arrow key.
- Activation with VO+Space on buttons, switches, radios and the
  collapsibles, and whether the focus follows the VoiceOver cursor.
- What VoiceOver says for a busy button, a disabled switch, a collapsible's
  state and an invalid field.
- Table navigation in `TableInspector`, and dialogs and sheets, which this
  pass did not open.
