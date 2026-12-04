# armature-egui agent guidance

**Agent**: rust-craftsperson

armature-egui is the egui companion to Armature, the Phoenix component library
at `../armature` (Hex package `armature`). Read Armature's `CHARTER.md`,
`guides/tokens.md` and `guides/components.md` before you change behaviour here.

## The shared contract

The standing principle: idiomatic in each language, visually and
behaviourally in parity. The two libraries share token role names, component
names, appearance and observable behaviour. They do not share code. Each keeps
its platform's natural API.

Armature's Phoenix components are the visual reference. Match what a person
sees and does: token values, spacing, the type scale and weights (Barlow 400
and 600), radii, borders, focus rings, selected states, default words,
keyboard behaviour and focus movement. Verify a visual change against the
Phoenix catalogue (`elixir examples/preview.exs` in an Armature checkout)
side by side, in light and dark, before you land it. Where egui truly cannot
match, list the gap in the README under "Known gaps". Do not drop a gap from
that list until you have verified that it closed.

Full keyboard behaviour is the norm, not the exception (Stacey, 2026-12-04).
Every interactive component gets the keyboard model its WAI-ARIA Authoring
Practices pattern defines, in Armature and here: its Tab stops, the keys that
move focus inside it, and the keys that act. Document the keys in the README's
Keyboard table, and test each key with egui_kittest. A composite widget is one
Tab stop and moves focus itself: cancel egui's own arrow-key focus move with
`keys::hold_focus`, and make the focus target focusable in the same frame you
move to it.

- Name a colour role after its Armature token, without the `--armature-`
  prefix, in snake case. Name a measurement constant the same way, in upper
  case.
- Name a component after its Armature component where one exists. When egui
  needs a component Armature does not have, say so in the README's component
  table and raise it with Stacey as a contract question.
- Match Armature's observable behaviour: accessible names, roles, states,
  focus movement, and which words appear. Where egui cannot match it, list the
  difference in the README under "Known gaps".
- Components take `&mut Ui`, accept closures for content, and return a
  `Response` or an intent value. The application owns data, selection and
  filtering. A component never stores application state.
- Every word a person reads is a parameter with an English default, so a
  translation controls it.

Default token values are hand-transcribed from Armature's
`priv/static/armature.css`. When Armature's values change, update
`src/foundations.rs` and the README token table in the same commit. A
release-time export from Armature is the intended future source.

## Parity

`PARITY.md` lists every component in Armature's registry and the state of
its egui counterpart. It is the release checklist. Update its row and its
counts in the commit that adds or changes a component.

## Layout

| Module | Armature level | Holds |
| --- | --- | --- |
| `foundations` | tokens | `Palette`, `Theme`, measurements, `install`, `palette`, `emphasis` |
| `atoms` | atoms | `button`, `eyebrow`, `label`, `Input`, `Select`, `link`, `icon`, `badge`, `Tone` |
| `icons` | (icon set) | `Icon`, the Lucide glyph data and its SVG outline reader |
| `molecules` | molecules | `page_heading`, `Field`, `notice`, `theme_switch`, `ListRow`, `empty_state`, `pagination`, `facts`, `record_header` |
| `keys` | (private) | The key presses composite widgets read |
| `organisms` | organisms | `panel`, `DataTable`, `Column`, `cell_text`, `cell_detail` |
| `templates` | templates | `ListInspector`, `TableInspector` |

## Tests

Test behaviour through the accessibility tree with egui_kittest, in
`tests/*.rs`: find controls by role and name, act on them as a person would,
and assert on names, states, focus and the intents returned. Pure logic (the
contrast check, choice stepping) has unit tests beside it. Doctests in the
README and rustdoc run with `cargo test`.

## Quality gates

Run every gate in `.hone-gates.json` before you commit:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo tarpaulin --fail-under 80
cargo deny check
```

Every public item has documentation (`missing_docs` is a lint and the gates
deny warnings). Do not add `#[allow]` without a comment that says why.

The Barlow font files in `assets/fonts/` are under the SIL Open Font License
1.1. Keep `OFL.txt` beside them and `assets` in the package's `include` list.

## Publishing

The crate is not yet published to crates.io. Its repository is
`github.com/svetzal/armature-egui`; push each commit to `origin/main` after
the gates pass. Stacey decides when to publish to crates.io. Do not run
`cargo publish` without her instruction; `cargo publish --dry-run` is fine.

## Branching

Trunk-based: commit directly to `main`.
