//! Length values for design tokens.
//!
//! A [`Length`] is a number with a unit, parsed from what a token file contains
//! and resolved only against an explicit [`Context`]. There is no ambient font
//! size and no implicit conversion: a length that resolves differently in two
//! places is a bug that hides.
//!
//! # Examples
//!
//! ```
//! use tokens_length::{Context, Length};
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let spacing = Length::parse("1.5rem")?;
//!     let width = Length::parse("50%")?;
//!     let context = Context::new(16.0, 20.0)?.with_basis(320.0)?;
//!
//!     assert_eq!(spacing.resolve(&context)?, 30.0);
//!     assert_eq!(width.resolve(&context)?, 160.0);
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
mod length;
mod parse;
mod unit;

pub use context::{Context, ContextError, ResolveError};
pub use length::Length;
pub use parse::ParseError;
pub use unit::Unit;
