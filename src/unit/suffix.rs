//! Suffix mapping for CSS length units.

use super::Unit;

impl Unit {
    /// Every unit with a written suffix, longest suffix first.
    pub(crate) const SUFFIXED: [Unit; 47] = [
        Unit::Svmin,
        Unit::Svmax,
        Unit::Lvmin,
        Unit::Lvmax,
        Unit::Dvmin,
        Unit::Dvmax,
        Unit::Cqmin,
        Unit::Cqmax,
        Unit::Rcap,
        Unit::Vmin,
        Unit::Vmax,
        Unit::Rem,
        Unit::Cap,
        Unit::Rlh,
        Unit::Svw,
        Unit::Svh,
        Unit::Svi,
        Unit::Svb,
        Unit::Lvw,
        Unit::Lvh,
        Unit::Lvi,
        Unit::Lvb,
        Unit::Dvw,
        Unit::Dvh,
        Unit::Dvi,
        Unit::Dvb,
        Unit::Cqw,
        Unit::Cqh,
        Unit::Cqi,
        Unit::Cqb,
        Unit::Px,
        Unit::Cm,
        Unit::Mm,
        Unit::In,
        Unit::Pt,
        Unit::Pc,
        Unit::Em,
        Unit::Ex,
        Unit::Ch,
        Unit::Lh,
        Unit::Vw,
        Unit::Vh,
        Unit::Vi,
        Unit::Vb,
        Unit::Fr,
        Unit::Q,
        Unit::Percent,
    ];

    /// The CSS suffix for this unit.
    ///
    /// `Percent` prints `%`; `Number` prints no suffix.
    pub fn suffix(self) -> &'static str {
        match self {
            Unit::Px => "px",
            Unit::Cm => "cm",
            Unit::Mm => "mm",
            Unit::In => "in",
            Unit::Pt => "pt",
            Unit::Pc => "pc",
            Unit::Q => "q",
            Unit::Em => "em",
            Unit::Rem => "rem",
            Unit::Ex => "ex",
            Unit::Ch => "ch",
            Unit::Cap => "cap",
            Unit::Rcap => "rcap",
            Unit::Lh => "lh",
            Unit::Rlh => "rlh",
            Unit::Vw => "vw",
            Unit::Vh => "vh",
            Unit::Vmin => "vmin",
            Unit::Vmax => "vmax",
            Unit::Vi => "vi",
            Unit::Vb => "vb",
            Unit::Svw => "svw",
            Unit::Svh => "svh",
            Unit::Svmin => "svmin",
            Unit::Svmax => "svmax",
            Unit::Svi => "svi",
            Unit::Svb => "svb",
            Unit::Lvw => "lvw",
            Unit::Lvh => "lvh",
            Unit::Lvmin => "lvmin",
            Unit::Lvmax => "lvmax",
            Unit::Lvi => "lvi",
            Unit::Lvb => "lvb",
            Unit::Dvw => "dvw",
            Unit::Dvh => "dvh",
            Unit::Dvmin => "dvmin",
            Unit::Dvmax => "dvmax",
            Unit::Dvi => "dvi",
            Unit::Dvb => "dvb",
            Unit::Cqw => "cqw",
            Unit::Cqh => "cqh",
            Unit::Cqi => "cqi",
            Unit::Cqb => "cqb",
            Unit::Cqmin => "cqmin",
            Unit::Cqmax => "cqmax",
            Unit::Fr => "fr",
            Unit::Percent => "%",
            Unit::Number => "",
        }
    }

    /// Parses an exact CSS suffix into a unit.
    ///
    /// Longer suffixes are checked before shorter ones, so `rem` is never read
    /// as `em`; an empty suffix is [`Unit::Number`]. Unknown suffixes return
    /// `None`.
    pub fn from_suffix(suffix: &str) -> Option<Unit> {
        if suffix.is_empty() {
            return Some(Unit::Number);
        }

        Unit::SUFFIXED
            .into_iter()
            .find(|unit| unit.suffix() == suffix)
    }
}
