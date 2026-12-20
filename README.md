# tokens-length

CSS length values for design tokens and CSS values: parse, format, and resolve
every CSS length unit against an explicit context.

The crate is a pure single-length value library: no I/O, no `calc()` or
stylesheet grammar, no ambient font size, viewport, container, or global state.
Resolution never guesses: absolute units resolve deterministically, context
units use the sizes you pass, and units needing missing metrics return a typed
error.

Status: `0.2.x`. The public API may still change before 1.0.

## Usage

```rust
use tokens_length::{Context, Length, ResolveError, Unit};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spacing = Length::parse("1.5rem")?;
    let width = Length::parse("50%")?;
    let inches = Length::parse("1in")?;
    let context = Context::new(16.0, 20.0)?.with_basis(320.0)?;

    assert_eq!(spacing.resolve(&context)?, 30.0);
    assert_eq!(width.resolve(&context)?, 160.0);
    assert_eq!(inches.resolve(&context)?, 96.0);
    assert_eq!(spacing.to_string(), "1.5rem");

    assert_eq!(Unit::from_suffix("rem"), Some(Unit::Rem));
    assert_eq!(Length::parse("2ex")?.resolve(&context), Err(ResolveError::MissingFontMetric(Unit::Ex)));

    Ok(())
}
```

`Length::parse` trims surrounding whitespace. A token without a suffix is a
unitless `Unit::Number`; `Length::from_str` calls the same parser. Values are
stored as `f32`; NaN and infinite values are rejected at construction.

## Supported units

| Category | Unit variants | Suffixes |
| --- | --- | --- |
| Absolute | `Px`, `Cm`, `Mm`, `In`, `Pt`, `Pc`, `Q` | `px`, `cm`, `mm`, `in`, `pt`, `pc`, `q` |
| Font-relative | `Em`, `Rem`, `Ex`, `Ch`, `Cap`, `Rcap`, `Lh`, `Rlh` | `em`, `rem`, `ex`, `ch`, `cap`, `rcap`, `lh`, `rlh` |
| Viewport | `Vw`, `Vh`, `Vmin`, `Vmax`, `Vi`, `Vb` | `vw`, `vh`, `vmin`, `vmax`, `vi`, `vb` |
| Small viewport | `Svw`, `Svh`, `Svmin`, `Svmax`, `Svi`, `Svb` | `svw`, `svh`, `svmin`, `svmax`, `svi`, `svb` |
| Large viewport | `Lvw`, `Lvh`, `Lvmin`, `Lvmax`, `Lvi`, `Lvb` | `lvw`, `lvh`, `lvmin`, `lvmax`, `lvi`, `lvb` |
| Dynamic viewport | `Dvw`, `Dvh`, `Dvmin`, `Dvmax`, `Dvi`, `Dvb` | `dvw`, `dvh`, `dvmin`, `dvmax`, `dvi`, `dvb` |
| Container | `Cqw`, `Cqh`, `Cqi`, `Cqb`, `Cqmin`, `Cqmax` | `cqw`, `cqh`, `cqi`, `cqb`, `cqmin`, `cqmax` |
| Grid flex | `Fr` | `fr` (accepted as a grid flex unit; not a resolvable length) |
| Other | `Percent`, `Number` | `%`, no suffix |

`Unit` is `#[non_exhaustive]`: match it with a wildcard so future CSS units do
not break callers. `Unit::suffix()` returns the written suffix, and
`Unit::from_suffix()` parses an exact suffix with longer suffixes checked first
so `rem` is never read as `em`; an empty suffix maps to `Unit::Number`.

Numbers follow Rust's `f32` syntax, including signs, decimal points, and
exponents such as `1e3px`. Unknown units, malformed numbers, and non-finite
values are typed errors, never panics.

## Resolution and errors

`Context::new(font_size, root_font_size)` validates the two sizes, and
`Context::with_basis(basis)` adds the basis used by percentages. Zero and
negative finite values are accepted; the caller decides whether they are
meaningful. Non-finite context values return `ContextError`.

Absolute units resolve deterministically to pixels without extra context:

| Unit | Pixels per unit |
| --- | --- |
| `Px` | `1` |
| `In` | `96` |
| `Cm` | `96 / 2.54` |
| `Mm` | `96 / 25.4` |
| `Q` | `96 / 101.6` |
| `Pt` | `96 / 72` |
| `Pc` | `16` |

`Em` uses `context.font_size()`, `Rem` uses `context.root_font_size()`,
`Percent` requires `context.basis()`, and `Number` resolves to its value.

`Context` is intentionally not extended with font metrics, viewport, or
container dimensions. Units that need them return a typed `ResolveError`
naming the missing context and unit instead of silently falling back to pixels
or zero:

- `ResolveError::MissingBasis`: a percentage was resolved without a basis
- `ResolveError::MissingFontMetric(Unit)`: `ex`, `ch`, `cap`, `rcap`, `lh`, `rlh`
- `ResolveError::MissingViewport(Unit)`: `vw` through `dvb`
- `ResolveError::MissingContainer(Unit)`: `cqw` through `cqmax`
- `ResolveError::NotResolvable(Unit)`: `Fr` is a grid flex unit, not a length

Other typed errors:

- `ParseError`: `Empty`, `BadNumber(String)`, `BadUnit(String)`, `NonFinite(String)`
- `ContextError`: `NonFiniteFontSize`, `NonFiniteRootFontSize`, `NonFiniteBasis`

`Display` formats a length as its shortest numeric form plus suffix, and
`parse -> format -> parse` round-trips for every accepted unit. Equality
compares value and unit, not formatting.

## mrk-css migration notes

- `Unit::Percent` corresponds to mrk-css `LengthUnit::Percentage` /
  `Length::pct`.
- `Unit::In` corresponds to mrk-css `Length::inches`.
- `Unit::Fr` is accepted as a grid flex unit; resolving it returns
  `ResolveError::NotResolvable(Unit::Fr)`.
- Use `Length::new(value, unit)` for fallible construction of every unit;
  non-finite values are rejected.
- `Unit::from_suffix` can replace the duplicate suffix-to-unit mappings in
  `mrk-css` calc and property parsing.
- `Context` was not extended; metric-dependent units report typed
  `ResolveError` variants.

## API

- `Length`: value type; `new`, `px`, `parse`, `value`, `unit`, `is_zero`, `resolve`
- `Unit`: all CSS length unit variants; `suffix`, `from_suffix`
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
