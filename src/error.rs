//! Typed errors for context construction and resolution.

use std::fmt;

use crate::unit::Unit;

/// Why a length could not be resolved against a context.
///
/// Resolution is explicit: absolute units and `em`/`rem`/`%`/number resolve
/// against [`crate::Context`]; units needing font metrics, viewport or
/// container dimensions, or grid flex context return a variant naming the
/// missing context or unit instead of guessing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    /// A percentage was resolved against a context without a basis.
    MissingBasis,
    /// A font-relative unit needs a font metric the context does not carry.
    MissingFontMetric(Unit),
    /// A viewport-relative unit needs viewport dimensions.
    MissingViewport(Unit),
    /// A container-relative unit needs container dimensions.
    MissingContainer(Unit),
    /// The unit is accepted as a value but is not a resolvable length.
    NotResolvable(Unit),
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::MissingBasis => {
                write!(f, "a percentage needs a basis to resolve against")
            }
            ResolveError::MissingFontMetric(unit) => {
                write!(f, "`{unit}` needs a font metric the context does not carry")
            }
            ResolveError::MissingViewport(unit) => {
                write!(
                    f,
                    "`{unit}` needs viewport dimensions the context does not carry"
                )
            }
            ResolveError::MissingContainer(unit) => {
                write!(
                    f,
                    "`{unit}` needs container dimensions the context does not carry"
                )
            }
            ResolveError::NotResolvable(unit) => {
                write!(f, "`{unit}` is not a resolvable length")
            }
        }
    }
}

impl std::error::Error for ResolveError {}

/// A context value that cannot be used for resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextError {
    /// The font size is not finite.
    NonFiniteFontSize(String),
    /// The root font size is not finite.
    NonFiniteRootFontSize(String),
    /// The percentage basis is not finite.
    NonFiniteBasis(String),
}

impl fmt::Display for ContextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContextError::NonFiniteFontSize(value) => {
                write!(f, "font size `{value}` is not finite")
            }
            ContextError::NonFiniteRootFontSize(value) => {
                write!(f, "root font size `{value}` is not finite")
            }
            ContextError::NonFiniteBasis(value) => {
                write!(f, "percentage basis `{value}` is not finite")
            }
        }
    }
}

impl std::error::Error for ContextError {}

#[cfg(test)]
mod tests;
