# Changelog

All notable changes to armature-egui will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Armature's light and dark palettes as a typed `Palette`, with Armature's
  token role names, its spacing, shape, control and type measurements, and a
  `contrast_failures` check against Armature's contrast contract.
  `foundations::install` gives each of egui's appearances an Armature style
  and installs Barlow at weights 400 and 600 (SIL Open Font License 1.1);
  `foundations::emphasis` gives the 600 weight for your own text.

- The `button` and `eyebrow` atoms, and the `page_heading`, `Field`,
  `notice`, `theme_switch`, `ListRow` and `empty_state` molecules, extracted
  from the cmx-gui and intent-graph prototypes and aligned with Armature's
  Phoenix components. `page_heading` has a title exposed as a level 1
  heading, an optional eyebrow and description, and actions. `empty_state`
  has a title in emphasised words (not a heading), an explanation and any
  number of actions, centred, with no surface of its own. `Field` keeps a
  visible label, a persistent hint, a placeholder and a visible error, and
  reports itself invalid. `ListRow` matches Armature's `list_row`: a single-select
  listbox option, at least 44 points tall with its divider and growing with
  wrapped text (61 with a second line), a 13-point emphasised label, an
  11-point muted second line, an accent bar when selected, and a focus ring
  inside the row that covers the bar.

- The `ListInspector` template, in visual and behavioural parity with
  Armature's `list_inspector`: a paper panel; a toolbar with an icon search
  named "Search records", an inline clear button and a grouped result count;
  a named list box of `ListRow` options that is one Tab stop, with Up, Down,
  Home and End moving the focus and the selection; a "Record details" region beside or below the
  list; plain empty words when there are no records; and an empty state when a
  search finds nothing. Both clear actions return the focus to the search. The
  result count and the selection status ("No record selected.") are polite
  live regions. It returns intents; the application owns the records, query,
  filtering and selection.

- The `pagination` molecule, matching Armature's `pagination`: a polite
  range status ("26–50 of 2,000"), a "Records per page" select, and Previous
  and Next buttons, in a navigation group named "Table pages". It returns a
  `PaginationIntent`. Its select follows the WAI-ARIA select-only combobox
  pattern, with the focus kept on the select while its options are open.

- Full keyboard behaviour as the norm: each interactive component follows its
  WAI-ARIA Authoring Practices pattern, documented in the README's Keyboard
  table and tested key by key. `theme_switch` is one Tab stop, on the checked
  choice, and all four arrow keys move it, wrapping at the ends. A button in a
  disabled `Ui` takes Armature's disabled treatment (canvas surface, muted
  words, dashed boundary) and is not a Tab stop.

- A gallery example and egui_kittest tests across the accessibility tree.
