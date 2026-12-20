# tokens-length

Length values for design tokens: `px`, `em`, `rem`, `%`, and unitless numbers,
parsed from token strings and resolved only against an explicit context.

The crate is a pure value library: no I/O, no ambient font size, and no implicit
unit conversion. A length that resolves differently in two places is a bug that
hides, so resolution always takes the sizes it needs.

Status: `0.1.x`. The value type, parser, formatter, and explicit-context
resolution are implemented; the public API may still change before 1.0.

## Usage

```rust
use tokens_length::{Context, Length};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spacing = Length::parse("1.5rem")?;
    let width = Length::parse("50%")?;
    let context = Context::new(16.0, 20.0)?.with_basis(320.0)?;

    assert_eq!(spacing.resolve(&context)?, 30.0);
    assert_eq!(width.resolve(&context)?, 160.0);
    assert_eq!(spacing.to_string(), "1.5rem");

    Ok(())
}
```

`Length::parse` trims surrounding whitespace. A token without a suffix is a
unitless `Unit::Number`; `Length::from_str` calls the same parser. Values are
stored as `f32`; NaN and infinite values are rejected at construction.

## Supported units

| Unit | Token example | Resolution |
|---|---|---|
| `Unit::Px` | `12px` | unchanged |
| `Unit::Em` | `1.5em` | `value * context.font_size()` |
| `Unit::Rem` | `1.5rem` | `value * context.root_font_size()` |
| `Unit::Percent` | `50%` | `value / 100.0 * basis`; requires `context.basis()` |
| `Unit::Number` | `0`, `1.5` | unchanged |

Numbers follow Rust's `f32` syntax, including signs, decimal points, and
exponents such as `1e3px`. Suffixes are matched longest-first so `1rem` is
`rem`, not `em`. Unknown units (for example `12pt`) are parse errors.

## Resolution and errors

`Context::new(font_size, root_font_size)` validates the two sizes, and
`Context::with_basis(basis)` adds the basis used by percentages. Zero and
negative finite values are accepted; the caller decides whether they are
meaningful. Non-finite context values return `ContextError`.

- `ParseError`: `Empty`, `BadNumber(String)`, `BadUnit(String)`, `NonFinite(String)`
- `ResolveError::MissingBasis`: a percentage was resolved without a basis
- `ContextError`: `NonFiniteFontSize`, `NonFiniteRootFontSize`, `NonFiniteBasis`

`Display` formats a length as its shortest numeric form plus suffix, and
`parse -> format -> parse` round-trips. Equality compares value and unit, not
formatting.

## API

- `Length`: value type; `new`, `px`, `parse`, `value`, `unit`, `is_zero`, `resolve`
- `Unit`: `Px`, `Em`, `Rem`, `Percent`, `Number`
- `Context`: explicit sizes and optional basis for resolution
- `ParseError`, `ResolveError`, `ContextError`: typed errors

## Development

`./check.sh` is the single gate: formatting check, clippy with warnings denied,
tests, and 100% line/function coverage via `cargo llvm-cov`.

```sh
./check.sh
cargo doc --no-deps
```

`tokens-*` crates hold the values a design system is made of. `design-*` crates
hold documents built from them.
