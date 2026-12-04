# armature-egui agent guidance

**Agent**: rust-craftsperson

armature-egui is the egui companion to Armature, the Phoenix component library
at `../armature` (Hex package `armature`). Read Armature's `CHARTER.md`,
`guides/tokens.md` and `guides/components.md` before you change behaviour here.

## The shared contract

The two libraries share token role names, component names and observable
behaviour. They do not share code. Each keeps its platform's natural API.

- Name a colour role after its Armature token, without the `--armature-`
  prefix, in snake case. Name a measurement constant the same way, in upper
  case.
- Name a component after its Armature component where one exists. When egui
  needs a component Armature does not have, say so in the README's component
  table and raise it with Stacey as a contract question.
- Match Armature's observable behaviour: accessible names, roles, states,
  focus movement, and which words appear. Where egui cannot match it, list the
  difference in the README under "Differences from Armature".
- Components take `&mut Ui`, accept closures for content, and return a
  `Response` or an intent value. The application owns data, selection and
  filtering. A component never stores application state.
- Every word a person reads is a parameter with an English default, so a
  translation controls it.

Default token values are hand-transcribed from Armature's
`priv/static/armature.css`. When Armature's values change, update
`src/foundations.rs` and the README token table in the same commit. A
release-time export from Armature is the intended future source.

## Layout

| Module | Armature level | Holds |
| --- | --- | --- |
| `foundations` | tokens | `Palette`, `Theme`, measurements, `install`, `palette` |
| `atoms` | atoms | `button`, `eyebrow` |
| `molecules` | molecules | `page_heading`, `Field`, `notice`, `theme_switch`, `ListRow`, `empty_state` |
| `templates` | templates | `ListInspector` |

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

## Publishing

The crate is not yet published and has no remote. Stacey decides when to
publish to crates.io and when to create the GitHub repository. Do not run
`cargo publish` without her instruction; `cargo publish --dry-run` is fine.

## Branching

Trunk-based: commit directly to `main`.
