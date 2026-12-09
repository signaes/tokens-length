# Agent instructions for `tokens-length`

Length values for design tokens. A `Length` is a number with a unit — `px`, `em`,
`rem`, `%`, and a unitless number — parsed from the strings a design system
contains, and resolved only when a context is supplied.

Resolution is explicit by design: an `em` needs a font size, a `rem` a root size,
a `%` a basis. There is no ambient context and no implicit default, because a
length that resolves differently in two places is a bug that hides.

## What belongs here, and what does not

Belongs: the value type, its parsers, its formatting, comparison, and the
resolution rules that are part of the value's meaning.

Does not belong: rendering, layout, the CSS cascade, file reading, network, or a
CLI. If a feature needs any of those, it belongs in the crate that consumes this
one.

## Rules specific to this crate

- A `Length` never resolves without a context; `resolve(ctx)` takes the basis it
  needs and returns an error when that basis is missing.
- No implicit unit conversion. `0` is a number, not a length; document the choice
  in the type, do not paper over it.
- Percentages resolve against an explicit basis, never against "the parent".
- `NaN` and infinite values are rejected at construction.

## Commands

- `cargo test` — the whole suite. Table-driven, next to the code it exercises.
- `cargo fmt` — before every commit.
- `cargo clippy --all-targets` — treat warnings as work, not noise.
- `cargo doc --no-deps` — the public API is the product; read it back.

## Layout

```
src/lib.rs              thin facade: the public types and re-exports only
src/<sub>.rs            one idea per file (one type, one parser, one rule)
src/<module>/tests.rs   tests for that module, one directory down
```

No I/O, no CLI, no global state. A value crate is a pure library: parsing in,
values out, and nothing else in the dependency graph.

## Size

Aim for **under ~100 lines per file**. When a module outgrows it, split by idea
and keep `lib.rs` as a facade that re-exports. Do not split a coherent type
across files to hit the number, and do not create a file per type: small sets of
related types belong together.

## Code

- Expressive, direct, idiomatic Rust. Clear domain names, short cohesive
  functions, shallow structure. No wrapper types that exist to look architectural.
- Comments explain a non-obvious *why* — a CSS rule, a rounding trap, a measured
  fact. Never narrate what the next line does.
- Identifiers, flags and comments are English; messages meant for a person may be
  Portuguese.
- Model meaning in types: enums instead of booleans or sentinel strings, a newtype
  where a bare `f64`/`String` would let two things mix.
- Errors are values: `Result` with a typed error, no `panic!` on input a caller
  can produce, no `unwrap` in a path that can fail.

## Tests

- Behavior over implementation: assert what the parser or conversion guarantees.
- Table-driven where the input space is a matrix; one named case per rule.
- Round-trip is the strongest test a value type has: parse → format → parse must
  be the identity, and equality must not depend on formatting.
- No network. Fixtures live in the test module or `tests/fixtures/`.

## Release policy

- Private repo on Forgejo (`Quiescente/<crate>`) is the source of truth.
- Published to crates.io only once the API is boring; a public GitHub mirror
  follows the release, never leads it.
- `0.1.x` while the shape is still moving; semver after 1.0. A published name
  cannot be renamed, so the name is settled before the first publish.

## Working with the agent

- Read the module you are about to change, and its neighbors, before adding code.
- Update types first, then let compiler errors drive the change.
- Never report a result you did not observe: a green test or a printed value is
  evidence, an adjective is not.
