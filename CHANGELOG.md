# Changelog

All notable changes to armature-egui will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Armature's light and dark palettes as a typed `Palette`, with Armature's
  token role names, its spacing, shape, control and type measurements, and a
  `contrast_failures` check against Armature's contrast contract.
  `foundations::install` gives each of egui's appearances an Armature style.

- The `button` and `eyebrow` atoms, and the `page_heading`, `Field`,
  `notice`, `theme_switch`, `ListRow` and `empty_state` molecules, extracted
  from the cmx-gui and intent-graph prototypes and aligned with Armature's
  Phoenix components. `page_heading` has a title exposed as a level 1
  heading, an optional eyebrow and description, and actions. `empty_state`
  has a title in emphasised words (not a heading), an explanation and any
  number of actions, centred, with no surface of its own. `Field` keeps a visible label, a persistent hint, a
  placeholder and a visible error, and reports itself invalid.

- The `ListInspector` template: a labelled search field, selectable rows, a
  details region, plain empty words when there are no records, and an empty
  state when a search finds nothing. The empty state names the query, and its
  "Clear search" action returns the focus to the search field. It returns intents; the application owns the
  records, query, filtering and selection.

- A gallery example and egui_kittest tests across the accessibility tree.
