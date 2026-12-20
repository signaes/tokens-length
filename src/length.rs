//! The value, its resolution against a context, and its formatting.

use std::fmt;

use crate::context::{Context, ResolveError};
use crate::unit::Unit;

/// A finite number with a design-token unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length {
    value: f32,
    unit: Unit,
}

impl Length {
    /// A length, rejecting values that can never be measured.
    ///
    /// # Errors
    ///
    /// Returns [`crate::ParseError::NonFinite`] when `value` is NaN or
    /// infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tokens_length::{Length, Unit};
    ///
    /// let length = Length::new(1.5, Unit::Rem)?;
    /// assert_eq!(length.value(), 1.5);
    /// assert_eq!(length.unit(), Unit::Rem);
    ///
    /// assert!(Length::new(f32::NAN, Unit::Px).is_err());
    /// # Ok::<(), tokens_length::ParseError>(())
    /// ```
    pub fn new(value: f32, unit: Unit) -> Result<Self, crate::parse::ParseError> {
        if !value.is_finite() {
            return Err(crate::parse::ParseError::NonFinite(value.to_string()));
        }

        Ok(Length { value, unit })
    }

    /// A pixel length, rejecting non-finite values.
    ///
    /// # Errors
    ///
    /// Returns [`crate::ParseError::NonFinite`] when `value` is NaN or
    /// infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tokens_length::Length;
    ///
    /// let length = Length::px(12.0)?;
    /// assert_eq!(length.to_string(), "12px");
    /// # Ok::<(), tokens_length::ParseError>(())
    /// ```
    pub fn px(value: f32) -> Result<Self, crate::parse::ParseError> {
        Length::new(value, Unit::Px)
    }

    /// The numeric part of the length.
    pub fn value(self) -> f32 {
        self.value
    }

    /// The unit of the length.
    pub fn unit(self) -> Unit {
        self.unit
    }

    /// Whether the numeric part is zero.
    pub fn is_zero(self) -> bool {
        self.value == 0.0
    }

    /// Resolves the length against the sizes and basis in `context`.
    ///
    /// # Errors
    ///
    /// A percentage without a basis returns [`ResolveError::MissingBasis`],
    /// never a silent `0`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tokens_length::{Context, Length};
    ///
    /// let context = Context::new(16.0, 20.0)?.with_basis(320.0)?;
    /// assert_eq!(Length::parse("2em")?.resolve(&context)?, 32.0);
    /// assert_eq!(Length::parse("50%")?.resolve(&context)?, 160.0);
    ///
    /// let no_basis = Context::new(16.0, 20.0)?;
    /// assert!(Length::parse("50%")?.resolve(&no_basis).is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn resolve(self, context: &Context) -> Result<f32, ResolveError> {
        match self.unit {
            Unit::Px | Unit::Number => Ok(self.value),
            Unit::Em => Ok(self.value * context.font_size()),
            Unit::Rem => Ok(self.value * context.root_font_size()),
            Unit::Percent => context
                .basis()
                .map(|basis| self.value / 100.0 * basis)
                .ok_or(ResolveError::MissingBasis),
        }
    }
}

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", format_number(self.value), self.unit.suffix())
    }
}

fn format_number(value: f32) -> String {
    let number = format!("{value}");

    if !number.contains('.') {
        return number;
    }

    number
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

#[cfg(test)]
mod tests;
