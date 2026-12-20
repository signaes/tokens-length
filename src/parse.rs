//! Parsing a token string into a length.

use std::fmt;
use std::str::FromStr;

use crate::length::Length;
use crate::unit::Unit;

/// Why a token string could not become a [`Length`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The input was empty after trimming whitespace.
    Empty,
    /// The numeric part could not be parsed.
    BadNumber(String),
    /// The suffix is not a known unit.
    BadUnit(String),
    /// The numeric part is NaN or infinite.
    NonFinite(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty length"),
            ParseError::BadNumber(token) => write!(f, "`{token}` is not a number"),
            ParseError::BadUnit(unit) => write!(f, "`{unit}` is not a known unit"),
            ParseError::NonFinite(token) => write!(f, "`{token}` is not finite"),
        }
    }
}

impl std::error::Error for ParseError {}

impl Length {
    /// Parses a token string into a length.
    ///
    /// Whitespace around the token is ignored. A token without a suffix is a
    /// [`Unit::Number`]. Suffixes are matched longest-first, so `1rem` is
    /// `rem`, not `em`.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] when the input is empty, the number is invalid or
    /// non-finite, or the suffix is not a known unit.
    ///
    /// # Examples
    ///
    /// ```
    /// use tokens_length::{Length, Unit};
    ///
    /// let length = Length::parse("1.5rem")?;
    /// assert_eq!((length.value(), length.unit()), (1.5, Unit::Rem));
    ///
    /// assert_eq!(Length::parse("12xyz"), Err(tokens_length::ParseError::BadUnit("xyz".into())));
    /// # Ok::<(), tokens_length::ParseError>(())
    /// ```
    pub fn parse(input: &str) -> Result<Length, ParseError> {
        let text = input.trim();

        if text.is_empty() {
            return Err(ParseError::Empty);
        }

        // Match the longest known suffix first, so `1rem` never reads as `1r` +
        // `em`, and an exponent (`1e3px`) stays part of the number.
        for unit in Unit::SUFFIXED {
            let suffix = unit.suffix();

            if let Some(number) = text.strip_suffix(suffix) {
                let value = parse_number(number)?;
                return Length::new(value, unit);
            }
        }

        // A trailing non-numeric run is an unknown unit, and saying so is more
        // useful than "not a number".
        if let Some(unit) = trailing_unit(text) {
            return Err(ParseError::BadUnit(unit.to_string()));
        }

        let value = parse_number(text)?;
        Length::new(value, Unit::Number)
    }
}

fn parse_number(token: &str) -> Result<f32, ParseError> {
    token
        .parse()
        .map_err(|_| ParseError::BadNumber(token.to_string()))
}

fn trailing_unit(text: &str) -> Option<&str> {
    let boundary = text
        .rfind(is_number_character)
        .map(|index| index + 1)
        .unwrap_or(0);

    text.get(boundary..).filter(|unit| !unit.is_empty())
}

fn is_number_character(c: char) -> bool {
    c.is_ascii_digit() || matches!(c, '.' | '-' | '+')
}

impl FromStr for Length {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Length::parse(s)
    }
}

#[cfg(test)]
mod tests;
