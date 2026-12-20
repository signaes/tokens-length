//! What resolution needs: the sizes and basis a length refers to.

use std::fmt;

/// Why a length could not be resolved against a context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    /// A percentage was resolved against a context without a basis.
    MissingBasis,
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::MissingBasis => {
                write!(f, "a percentage needs a basis to resolve against")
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

/// What resolution needs: the font size `em` refers to, the root size `rem`
/// refers to, and the basis `%` measures against.
///
/// Zero and negative finite values are accepted; the caller decides whether
/// they are meaningful. Non-finite values are rejected at construction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Context {
    font_size: f32,
    root_font_size: f32,
    basis: Option<f32>,
}

impl Context {
    /// A context with the two font sizes and no basis.
    ///
    /// # Errors
    ///
    /// Returns [`ContextError`] when either font size is NaN or infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tokens_length::Context;
    ///
    /// let context = Context::new(16.0, 20.0)?;
    /// assert_eq!(context.font_size(), 16.0);
    /// assert_eq!(context.root_font_size(), 20.0);
    /// assert_eq!(context.basis(), None);
    /// # Ok::<(), tokens_length::ContextError>(())
    /// ```
    pub fn new(font_size: f32, root_font_size: f32) -> Result<Self, ContextError> {
        if !font_size.is_finite() {
            return Err(ContextError::NonFiniteFontSize(font_size.to_string()));
        }

        if !root_font_size.is_finite() {
            return Err(ContextError::NonFiniteRootFontSize(
                root_font_size.to_string(),
            ));
        }

        Ok(Context {
            font_size,
            root_font_size,
            basis: None,
        })
    }

    /// The same context, with a basis for percentages.
    ///
    /// # Errors
    ///
    /// Returns [`ContextError`] when the basis is NaN or infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tokens_length::Context;
    ///
    /// let context = Context::new(16.0, 20.0)?.with_basis(320.0)?;
    /// assert_eq!(context.basis(), Some(320.0));
    /// # Ok::<(), tokens_length::ContextError>(())
    /// ```
    pub fn with_basis(self, basis: f32) -> Result<Self, ContextError> {
        if !basis.is_finite() {
            return Err(ContextError::NonFiniteBasis(basis.to_string()));
        }

        Ok(Context {
            basis: Some(basis),
            ..self
        })
    }

    /// The font size `em` resolves against.
    pub fn font_size(self) -> f32 {
        self.font_size
    }

    /// The root font size `rem` resolves against.
    pub fn root_font_size(self) -> f32 {
        self.root_font_size
    }

    /// The basis `%` resolves against, when one was supplied.
    pub fn basis(self) -> Option<f32> {
        self.basis
    }
}

#[cfg(test)]
mod tests;
