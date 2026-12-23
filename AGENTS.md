# armature-egui agent guidance

**Agent**: rust-craftsperson

<!-- armature-shared:begin (identical in armature and armature-egui; edit both) -->
## Armature: one design system, two libraries

`armature` (Phoenix, Hex) and `armature-egui` (egui, crates.io) implement one
design system. Stacey's intent (2026-12-03 and 2026-12-04):

- **Idiomatic code, identical experience.** Each library's API is natural to
  its platform. What a person sees and does is the same in both: appearance,
  keyboard behaviour, interaction behaviour, semantics and default words.
- **Full keyboard behaviour is the norm, not the exception.** Every
  interactive component implements the keyboard model of its WAI-ARIA APG
  pattern. Each library tests every key: Playwright for Armature and
  egui_kittest for armature-egui.
- **The same components in both.** A component that exists in only one
  library is a parity gap until the other has it, or until `UX-CONTRACT.md`
  says why it is platform-only.
- **Borrow from shadcn/ui.** Its catalogue is the inspiration for which
  components to add, composed through Armature's levels. Its code and styling
  are not.
- **Releases happen when Stacey calls them.** Neither library publishes or
  bumps its version for release on an agent's initiative. Each library's
  AGENTS.md describes its release steps.

`UX-CONTRACT.md` holds the shared contract: what must match, what may differ,
where the truth lives, how to change the UX, and the contract for each
component. It is replicated byte for byte in both repositories, like this
block. To change the UX:

1. Edit `UX-CONTRACT.md` (and this block) in this repository.
2. Copy both, unchanged, to the sibling repository in the same session.
3. Implement the change in both libraries, or record it as pending in
   armature-egui's `PARITY.md`.
4. Compare both libraries side by side, in light and dark.

The `ux-contract` gate (`scripts/check-ux-contract`) fails when this block or
`UX-CONTRACT.md` differs from the sibling repository's `main`. These two shared
texts are the only things you copy into the sibling repository. Do not change
the sibling's code from this repository. When the gate fails because the
sibling changed the contract, copy its version here, or report the conflict
when the two copies disagree in substance.
<!-- armature-shared:end -->

## This repository

armature-egui is the egui companion to Armature, the Phoenix component library
at `../armature` (Hex package `armature`). Read Armature's `CHARTER.md`,
`guides/tokens.md` and `guides/components.md`, and `UX-CONTRACT.md` here,
before you change behaviour.

### egui specifics of the shared contract

The shared block above and `UX-CONTRACT.md` say what must match. This section
says how armature-egui does it.

- **Keyboard.** Document each component's keys in the README's Keyboard table
  and test each key with egui_kittest. A composite widget is one Tab stop and
  moves focus itself: cancel egui's own arrow-key focus move with
  `keys::hold_focus`, and make the focus target focusable in the same frame
  you move to it.
- **Tokens.** Default token values are hand-transcribed from Armature's
  `priv/static/armature.css`. When Armature's values change, update
  `src/foundations.rs` and the README token table in the same commit. A
  release-time export from Armature is the intended future source.
- **Names.** Name a colour role after its Armature token, without the
  `--armature-` prefix, in snake case. Name a measurement constant the same
  way, in upper case. Name a component after its Armature component. When
  egui needs a component Armature does not have, raise it as a contract
  question.
- **API shape.** Components take `&mut Ui`, accept closures for content, and
  return a `Response` or an intent value. The application owns data,
  selection and filtering. A component never stores application state. Every
  word a person reads is a parameter with an English default.
- **Visual checks.** Compare a visual change with the Phoenix catalogue
  (`elixir examples/preview.exs` in an Armature checkout) side by side, in
  light and dark, before you land it. Where egui truly cannot match, list the
  gap in the README under "Known gaps" and in `PARITY.md`. Do not drop a gap
  until you have verified that it closed.

## Parity

`PARITY.md` lists every component in Armature's registry and the state of
its egui counterpart. It is the release checklist. Update its row and its
counts in the commit that adds or changes a component.

## Layout

| Module | Armature level | Holds |
| --- | --- | --- |
| `foundations` | tokens | `Palette`, `Theme`, measurements, `install`, `palette`, `emphasis` |
| `atoms` | atoms | `button`, `eyebrow`, `label`, `Input`, `Select`, `link`, `icon`, `status`, `Timestamp`, `Tone` |
| `icons` | (icon set) | `Icon`, the Lucide glyph data and its SVG outline reader |
| `molecules` | molecules | `page_heading`, `Field`, `notice`, `theme_switch`, `ListRow`, `empty_state`, `pagination`, `facts`, `record_header`, `Identifier`, `StepList`, `Trace` |
| `keys` | (private) | The key presses composite widgets read |
| `organisms` | organisms | `panel`, `DataTable`, `Column`, `cell_text`, `cell_detail`, `DropZone`, `ReorderableList` |
| `templates` | templates | `ListInspector`, `TableInspector` |

Each component has its own submodule, such as `src/molecules/slider.rs`, and
so does each helper that several components share. A level's parent file
(`atoms.rs`, `molecules.rs`, `organisms.rs`) holds only module docs, `mod`
lines and re-exports.

## Tests

Test behaviour through the accessibility tree with egui_kittest, in
`tests/*.rs`: find controls by role and name, act on them as a person would,
and assert on names, states, focus and the intents returned. Pure logic (the
contrast check, choice stepping) has unit tests beside it. Doctests in the
README and rustdoc run with `cargo test`.
Tests that read the system clock, or need another real tool, carry
`#[ignore = "integration: ..."]`; run them on purpose with `cargo test
--all-features -- --ignored`, which is not a gate.

## Quality gates

Run every gate in `.hone-gates.json` before you commit:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo tarpaulin --fail-under 80
cargo deny check
scripts/check-ux-contract
```

Every public item has documentation (`missing_docs` is a lint and the gates
deny warnings). Do not add `#[allow]` without a comment that says why.

The Barlow font files in `assets/fonts/` are under the SIL Open Font License
1.1. Keep `OFL.txt` beside them and `assets` in the package's `include` list.

## Releasing

Releases happen when Stacey calls them. The repository is
`github.com/svetzal/armature-egui`; push each commit to `origin/main` after
the gates pass. A release publishes the crate to crates.io from GitHub
Actions, never from a workstation:

1. Run every gate in `.hone-gates.json` on the tip of `main`.
2. In `CHANGELOG.md`, move the `[Unreleased]` entries into a new
   `## [X.Y.Z] - YYYY-MM-DD` section, leave an empty `[Unreleased]` above
   it, and update the compare links at the foot.
3. Set `version` in `Cargo.toml` to `X.Y.Z` and run `cargo publish
   --dry-run`. Commit the changelog, `Cargo.toml` and `Cargo.lock` together
   as the version bump, and push it.
4. Tag that commit `vX.Y.Z` and push the tag.
5. Run `gh release create vX.Y.Z --title vX.Y.Z --notes-file <file>`, where
   the file holds the version's changelog section.

Publishing the GitHub release starts the `publish-crate` job in `ci.yml`.
It runs after the quality gate, checks that the tag matches the version,
and runs `cargo publish` with the `CARGO_REGISTRY_TOKEN` repository secret
from the environment. A crate version cannot be replaced once published;
fix a bad release with a new patch version.

## Branching

Trunk-based: commit directly to `main`.
