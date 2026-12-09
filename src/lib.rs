//! Length values for design tokens.
//!
//! A [`Length`] is a number with a unit, parsed from what a token file contains
//! and resolved only against an explicit [`Context`]. There is no ambient font
//! size and no implicit conversion: a length that resolves differently in two
//! places is a bug that hides.

#![forbid(unsafe_code)]

mod length;
mod unit;

pub use length::{Context, Length, ParseError, ResolveError};
pub use unit::Unit;
