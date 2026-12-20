//! The CSS length units this crate knows.

use std::fmt;

/// A CSS length unit this crate knows.
///
/// The enum is `#[non_exhaustive]`: match it with a wildcard so future CSS
/// units can be added without breaking callers.
///
/// `Percent` corresponds to mrk-css `LengthUnit::Percentage` / `Length::pct`;
/// `In` corresponds to mrk-css `Length::inches`. `Fr` is accepted as a grid
/// flex unit and is not a resolvable length.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    /// Pixels, `px`.
    Px,
    /// Centimeters, `cm` (1cm = 96/2.54px).
    Cm,
    /// Millimeters, `mm` (1mm = 96/25.4px).
    Mm,
    /// Inches, `in` (1in = 96px).
    In,
    /// Points, `pt` (1pt = 96/72px).
    Pt,
    /// Picas, `pc` (1pc = 16px).
    Pc,
    /// Quarter-millimeters, `q` (1q = 96/101.6px).
    Q,
    /// Element font size, `em`.
    Em,
    /// Root font size, `rem`.
    Rem,
    /// X-height of the font, `ex`.
    Ex,
    /// Advance width of the `0` glyph, `ch`.
    Ch,
    /// Cap height of the font, `cap`.
    Cap,
    /// Root cap height, `rcap`.
    Rcap,
    /// Line height of the element, `lh`.
    Lh,
    /// Root line height, `rlh`.
    Rlh,
    /// 1% of viewport width, `vw`.
    Vw,
    /// 1% of viewport height, `vh`.
    Vh,
    /// 1% of the smaller viewport dimension, `vmin`.
    Vmin,
    /// 1% of the larger viewport dimension, `vmax`.
    Vmax,
    /// 1% of viewport inline size, `vi`.
    Vi,
    /// 1% of viewport block size, `vb`.
    Vb,
    /// 1% of small viewport width, `svw`.
    Svw,
    /// 1% of small viewport height, `svh`.
    Svh,
    /// 1% of the smaller small-viewport dimension, `svmin`.
    Svmin,
    /// 1% of the larger small-viewport dimension, `svmax`.
    Svmax,
    /// 1% of small viewport inline size, `svi`.
    Svi,
    /// 1% of small viewport block size, `svb`.
    Svb,
    /// 1% of large viewport width, `lvw`.
    Lvw,
    /// 1% of large viewport height, `lvh`.
    Lvh,
    /// 1% of the smaller large-viewport dimension, `lvmin`.
    Lvmin,
    /// 1% of the larger large-viewport dimension, `lvmax`.
    Lvmax,
    /// 1% of large viewport inline size, `lvi`.
    Lvi,
    /// 1% of large viewport block size, `lvb`.
    Lvb,
    /// 1% of dynamic viewport width, `dvw`.
    Dvw,
    /// 1% of dynamic viewport height, `dvh`.
    Dvh,
    /// 1% of the smaller dynamic-viewport dimension, `dvmin`.
    Dvmin,
    /// 1% of the larger dynamic-viewport dimension, `dvmax`.
    Dvmax,
    /// 1% of dynamic viewport inline size, `dvi`.
    Dvi,
    /// 1% of dynamic viewport block size, `dvb`.
    Dvb,
    /// 1% of the nearest container's width, `cqw`.
    Cqw,
    /// 1% of the nearest container's height, `cqh`.
    Cqh,
    /// 1% of the nearest container's inline size, `cqi`.
    Cqi,
    /// 1% of the nearest container's block size, `cqb`.
    Cqb,
    /// 1% of the smaller container dimension, `cqmin`.
    Cqmin,
    /// 1% of the larger container dimension, `cqmax`.
    Cqmax,
    /// Grid flex unit, `fr`; accepted as a value but not resolvable.
    Fr,
    /// Percentage, `%`.
    Percent,
    /// Unitless number; no suffix.
    Number,
}

mod suffix;

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.suffix())
    }
}

#[cfg(test)]
mod tests;
