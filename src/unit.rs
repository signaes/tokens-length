//! The units a design token actually uses.

use std::fmt;

/// A CSS length unit this crate knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    Px,
    Em,
    Rem,
    Percent,
    /// A unitless number: `0`, `1.5`, a line-height multiplier.
    Number,
}

impl Unit {
    /// The suffix as written in a token file.
    pub fn suffix(self) -> &'static str {
        match self {
            Unit::Px => "px",
            Unit::Em => "em",
            Unit::Rem => "rem",
            Unit::Percent => "%",
            Unit::Number => "",
        }
    }

    /// The unit a suffix names, longest suffix first so `rem` wins over `em`.
    pub fn from_suffix(suffix: &str) -> Option<Unit> {
        match suffix {
            "px" => Some(Unit::Px),
            "rem" => Some(Unit::Rem),
            "em" => Some(Unit::Em),
            "%" => Some(Unit::Percent),
            "" => Some(Unit::Number),
            _ => None,
        }
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.suffix())
    }
}
