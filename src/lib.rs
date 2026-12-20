//! Length values for CSS and design tokens.
//!
//! A [`Length`] is a number with a CSS length unit, parsed from what a token
//! file or CSS value contains and resolved only against an explicit
//! [`Context`]. There is no ambient font size, viewport, container or implicit
//! conversion: a length that resolves differently in two places is a bug that
//! hides.
//!
//! Absolute units resolve deterministically to pixels; `em`, `rem`, `%` and
//! unitless numbers use the explicit context. Units needing font metrics,
//! viewport or container dimensions return a typed [`ResolveError`] instead of
//! guessing.
//!
//! # Examples
//!
//! ```
//! use tokens_length::{Context, Length};
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let spacing = Length::parse("1.5rem")?;
//!     let width = Length::parse("50%")?;
//!     let inches = Length::parse("1in")?;
//!     let context = Context::new(16.0, 20.0)?.with_basis(320.0)?;
//!
//!     assert_eq!(spacing.resolve(&context)?, 30.0);
//!     assert_eq!(width.resolve(&context)?, 160.0);
//!     assert_eq!(inches.resolve(&context)?, 96.0);
//!     assert_eq!(spacing.to_string(), "1.5rem");
//!
//!     Ok(())
//! }
//! ```

#![forbid(unsafe_code)]
#![deny(clippy::expect_used)]
#![deny(clippy::unwrap_used)]
#![deny(missing_docs)]

mod context;
mod error;
mod length;
mod parse;
mod resolve;
mod unit;

pub use context::Context;
pub use error::{ContextError, ResolveError};
pub use length::Length;
pub use parse::ParseError;
pub use unit::Unit;
