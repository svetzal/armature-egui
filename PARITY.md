# Parity with Armature

This file is the release checklist for parity. It lists every component in
Armature's registry (`Armature.UI.Registry`), and the components Armature is
adding, with the state of its egui counterpart. Update it in the same commit
as the component.

Armature reference: the `main` branch of the Armature repository.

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
| `button` | `atoms::button` | Built | |
| `link` | `atoms::link` | Built | |
| `icon` | `atoms::icon`, `icons::Icon` | Built, gaps | Base set only: no consumer inline SVG. `button` cannot hold an icon. |
| `input` | `atoms::Input` | Built, gaps | Text and password only: no number, date, email or checkbox types. |
| `select` | `atoms::Select` | Built, gaps | One choice only: no `multiple` list box. |
| `textarea` | `atoms::Input::multiline` | Built | |
| `label` | `atoms::label` | Built | `visually_hidden` is `accessible_name` on the control. |
| `status` | `atoms::badge` | Built | Named `badge` here, as Armature's coming `badge` atom. |

## Layouts

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `stack` | | Missing | |
| `cluster` | | Missing | |
| `grid` | | Missing | |
| `split` | | Missing | |

## Molecules

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `page_heading` | `molecules::page_heading` | Built | |
| `theme_switch` | `molecules::theme_switch` | Built | |
| `field` | `molecules::Field` | Built, gaps | Text input only: no select, textarea, checkbox or input types. |
| `notice` | `molecules::notice` | Built, gaps | No `result` option. |
| `empty_state` | `molecules::empty_state` | Built, gaps | Several actions stack vertically instead of a wrapping row. |
| `list_row` | `molecules::ListRow` | Built | |
| `facts` | `molecules::facts` | Built, gaps | No tabular figures. |
| `table_toolbar` | | Built, gaps | Private: drawn only inside the inspector templates, with no `actions` slot. |
| `icon_button` | | Missing | |
| `toolbar` | | Missing | |
| `pagination` | `molecules::pagination` | Built, gaps | Tabular figures are not available. |
| `record_header` | `molecules::record_header` | Built, gaps | No inline inset of its own, as in Armature's inspector. |

## Organisms

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `side_nav` | | Missing | |
| `top_bar` | | Missing | |
| `grouped_nav` | | Missing | Includes the Go button: it navigates on submit, never on change. |
| `panel` | `organisms::panel` | Built | |
| `data_table` | `organisms::DataTable` | Built, gaps | Row-label cell takes the focus instead of a button; headings do not stay in view; no tabular figures. |
| `inspector` | | Built, gaps | Private: drawn only inside the inspector templates. |

## Templates

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `app_shell` | | Missing | |
| `table_inspector` | `templates::TableInspector` | Built, gaps | No skip link; no toolbar `actions` slot. |
| `list_inspector` | `templates::ListInspector` | Built, gaps | No skip link. |

## Coming in Armature

| Armature | armature-egui | State | Gaps or reason |
| --- | --- | --- | --- |
| `badge` | `atoms::badge` | Built | Built from the `status` atom; compare again when Armature's `badge` lands. |
| action menu | | Missing | WAI-ARIA Menu Button. |
| confirmation dialog | | Missing | WAI-ARIA Alert Dialog. |

## Counts

| State | Count |
| --- | --- |
| Built | 11 |
| Built, gaps | 14 |
| Missing | 12 |
| Web only | 0 |

`status` and `badge` are one egui component, counted in both rows.
