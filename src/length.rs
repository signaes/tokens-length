//! The value, its parser, and the context resolution needs.

use std::fmt;
use std::str::FromStr;

use crate::unit::Unit;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Length {
    value: f32,
    unit: Unit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    BadNumber(String),
    BadUnit(String),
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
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

/// What resolution needs: the font size `em` refers to, the root size `rem`
/// refers to, and the basis `%` measures against.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Context {
    pub font_size: f32,
    pub root_font_size: f32,
    pub basis: Option<f32>,
}

impl Context {
    /// A context with the two font sizes and no basis.
    pub fn new(font_size: f32, root_font_size: f32) -> Self {
        Context {
            font_size,
            root_font_size,
            basis: None,
        }
    }

    /// The same context, with a basis for percentages.
    pub fn with_basis(self, basis: f32) -> Self {
        Context {
            basis: Some(basis),
            ..self
        }
    }
}

impl Length {
    /// A length, rejecting values that can never be measured.
    pub fn new(value: f32, unit: Unit) -> Result<Self, ParseError> {
        if !value.is_finite() {
            return Err(ParseError::NonFinite(value.to_string()));
        }
        Ok(Length { value, unit })
    }

    pub fn px(value: f32) -> Result<Self, ParseError> {
        Length::new(value, Unit::Px)
    }

    pub fn value(self) -> f32 {
        self.value
    }

    pub fn unit(self) -> Unit {
        self.unit
    }

    pub fn is_zero(self) -> bool {
        self.value == 0.0
    }

    /// Pixels, against the sizes the context carries.
    ///
    /// A percentage without a basis is an error, never a silent `0`.
    pub fn resolve(self, context: &Context) -> Result<f32, ResolveError> {
        match self.unit {
            Unit::Px | Unit::Number => Ok(self.value),
            Unit::Em => Ok(self.value * context.font_size),
            Unit::Rem => Ok(self.value * context.root_font_size),
            Unit::Percent => context
                .basis
                .map(|basis| self.value / 100.0 * basis)
                .ok_or(ResolveError::MissingBasis),
        }
    }

    pub fn parse(input: &str) -> Result<Length, ParseError> {
        let text = input.trim();
        if text.is_empty() {
            return Err(ParseError::Empty);
        }
        // Match the longest known suffix first, so `1rem` never reads as `1r` +
        // `em`, and an exponent (`1e3px`) stays part of the number.
        for suffix in ["rem", "px", "em", "%"] {
            if let Some(number) = text.strip_suffix(suffix) {
                let value: f32 = number
                    .parse()
                    .map_err(|_| ParseError::BadNumber(number.to_string()))?;
                let unit = Unit::from_suffix(suffix).expect("known suffix");
                return Length::new(value, unit);
            }
        }
        // A trailing non-numeric run is an unknown unit, and saying so is more
        // useful than "not a number".
        let boundary = text
            .rfind(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
            .map(|index| index + 1)
            .unwrap_or(0);
        if let Some(unit) = text.get(boundary..).filter(|unit| !unit.is_empty()) {
            return Err(ParseError::BadUnit(unit.to_string()));
        }
        let value: f32 = text
            .parse()
            .map_err(|_| ParseError::BadNumber(text.to_string()))?;
        Length::new(value, Unit::Number)
    }
}

impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut number = format!("{}", self.value);
        if number.contains('.') {
            number = number
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string();
        }
        write!(f, "{number}{}", self.unit.suffix())
    }
}

impl FromStr for Length {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Length::parse(s)
    }
}

#[cfg(test)]
mod tests;
