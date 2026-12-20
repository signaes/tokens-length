//! The units a design token actually uses.

use std::fmt;

/// A CSS length unit this crate knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    /// Pixels, written `px`.
    Px,
    /// A multiple of the context's font size, written `em`.
    Em,
    /// A multiple of the context's root font size, written `rem`.
    Rem,
    /// A percentage of the context's explicit basis, written `%`.
    Percent,
    /// A unitless number: `0`, `1.5`, a line-height multiplier.
    Number,
}

impl Unit {
    /// Units with a written suffix, longest suffix first so `rem` wins over `em`.
    pub(crate) const SUFFIXED: [Unit; 4] = [Unit::Rem, Unit::Px, Unit::Em, Unit::Percent];

    /// The suffix as written in a token file.
    pub(crate) fn suffix(self) -> &'static str {
        match self {
            Unit::Px => "px",
            Unit::Em => "em",
            Unit::Rem => "rem",
            Unit::Percent => "%",
            Unit::Number => "",
        }
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.suffix())
    }
}

#[cfg(test)]
mod tests;
