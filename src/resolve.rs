//! Explicit resolution of lengths against a context.

use crate::context::Context;
use crate::error::ResolveError;
use crate::length::Length;
use crate::unit::Unit;

const PX_PER_IN: f32 = 96.0;
const PX_PER_CM: f32 = PX_PER_IN / 2.54;
const PX_PER_MM: f32 = PX_PER_IN / 25.4;
const PX_PER_Q: f32 = PX_PER_IN / 101.6;
const PX_PER_PT: f32 = PX_PER_IN / 72.0;
const PX_PER_PC: f32 = 16.0;

impl Length {
    /// Resolves the length against the sizes and basis in `context`.
    ///
    /// Absolute units resolve deterministically to pixels; `em`, `rem`, `%`
    /// and unitless numbers use the context. Font-metric units (`ex`, `ch`,
    /// `cap`, `rcap`, `lh`, `rlh`), viewport units, container units and `fr`
    /// return a [`ResolveError`] naming the missing context or unit instead of
    /// guessing.
    ///
    /// # Errors
    ///
    /// Returns [`ResolveError::MissingBasis`] for `%` without a basis,
    /// [`ResolveError::MissingFontMetric`] for font-metric units,
    /// [`ResolveError::MissingViewport`] for viewport units,
    /// [`ResolveError::MissingContainer`] for container units, and
    /// [`ResolveError::NotResolvable`] for `fr`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tokens_length::{Context, Length};
    ///
    /// let context = Context::new(16.0, 20.0)?.with_basis(320.0)?;
    /// assert_eq!(Length::parse("1in")?.resolve(&context)?, 96.0);
    /// assert_eq!(Length::parse("2em")?.resolve(&context)?, 32.0);
    /// assert_eq!(Length::parse("50%")?.resolve(&context)?, 160.0);
    /// assert!(Length::parse("2ex")?.resolve(&context).is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn resolve(self, context: &Context) -> Result<f32, ResolveError> {
        let value = self.value();
        let unit = self.unit();

        match unit {
            Unit::Px | Unit::Number => Ok(value),
            Unit::In => Ok(value * PX_PER_IN),
            Unit::Cm => Ok(value * PX_PER_CM),
            Unit::Mm => Ok(value * PX_PER_MM),
            Unit::Pt => Ok(value * PX_PER_PT),
            Unit::Pc => Ok(value * PX_PER_PC),
            Unit::Q => Ok(value * PX_PER_Q),
            Unit::Em => Ok(value * context.font_size()),
            Unit::Rem => Ok(value * context.root_font_size()),
            Unit::Percent => context
                .basis()
                .map(|basis| value / 100.0 * basis)
                .ok_or(ResolveError::MissingBasis),
            Unit::Ex | Unit::Ch | Unit::Cap | Unit::Rcap | Unit::Lh | Unit::Rlh => {
                Err(ResolveError::MissingFontMetric(unit))
            }
            Unit::Vw
            | Unit::Vh
            | Unit::Vmin
            | Unit::Vmax
            | Unit::Vi
            | Unit::Vb
            | Unit::Svw
            | Unit::Svh
            | Unit::Svmin
            | Unit::Svmax
            | Unit::Svi
            | Unit::Svb
            | Unit::Lvw
            | Unit::Lvh
            | Unit::Lvmin
            | Unit::Lvmax
            | Unit::Lvi
            | Unit::Lvb
            | Unit::Dvw
            | Unit::Dvh
            | Unit::Dvmin
            | Unit::Dvmax
            | Unit::Dvi
            | Unit::Dvb => Err(ResolveError::MissingViewport(unit)),
            Unit::Cqw | Unit::Cqh | Unit::Cqi | Unit::Cqb | Unit::Cqmin | Unit::Cqmax => {
                Err(ResolveError::MissingContainer(unit))
            }
            Unit::Fr => Err(ResolveError::NotResolvable(unit)),
        }
    }
}

#[cfg(test)]
mod tests;
