use super::*;

fn context(font_size: f32, root_font_size: f32, basis: Option<f32>) -> Context {
    let context = match Context::new(font_size, root_font_size) {
        Ok(context) => context,
        Err(err) => panic!("{font_size} {root_font_size}: {err}"),
    };

    match basis {
        Some(basis) => match context.with_basis(basis) {
            Ok(context) => context,
            Err(err) => panic!("{basis}: {err}"),
        },
        None => context,
    }
}

fn length(value: f32, unit: Unit) -> Length {
    match Length::new(value, unit) {
        Ok(length) => length,
        Err(err) => panic!("{value} {unit:?}: {err}"),
    }
}

fn resolved(length: Length, context: &Context) -> f32 {
    match length.resolve(context) {
        Ok(value) => value,
        Err(err) => panic!("{length}: {err}"),
    }
}

#[test]
fn resolves_absolute_and_context_relative_units() {
    let context = context(16.0, 20.0, Some(400.0));
    let cases: &[(Unit, f32)] = &[
        (Unit::Px, 2.0),
        (Unit::Number, 2.0),
        (Unit::In, 2.0 * PX_PER_IN),
        (Unit::Cm, 2.0 * PX_PER_CM),
        (Unit::Mm, 2.0 * PX_PER_MM),
        (Unit::Pt, 2.0 * PX_PER_PT),
        (Unit::Pc, 2.0 * PX_PER_PC),
        (Unit::Q, 2.0 * PX_PER_Q),
        (Unit::Em, 32.0),
        (Unit::Rem, 40.0),
        (Unit::Percent, 8.0),
    ];
    for (unit, want) in cases {
        assert_eq!(resolved(length(2.0, *unit), &context), *want, "{unit:?}");
    }
}

#[test]
fn a_percentage_without_a_basis_is_an_error() {
    let context = context(16.0, 20.0, None);
    assert_eq!(
        length(50.0, Unit::Percent).resolve(&context),
        Err(ResolveError::MissingBasis)
    );
}

#[test]
fn metric_dependent_units_name_the_missing_context() {
    let context = context(16.0, 20.0, Some(400.0));
    let cases: &[(Unit, ResolveError)] = &[
        (Unit::Ex, ResolveError::MissingFontMetric(Unit::Ex)),
        (Unit::Ch, ResolveError::MissingFontMetric(Unit::Ch)),
        (Unit::Cap, ResolveError::MissingFontMetric(Unit::Cap)),
        (Unit::Rcap, ResolveError::MissingFontMetric(Unit::Rcap)),
        (Unit::Lh, ResolveError::MissingFontMetric(Unit::Lh)),
        (Unit::Rlh, ResolveError::MissingFontMetric(Unit::Rlh)),
        (Unit::Vw, ResolveError::MissingViewport(Unit::Vw)),
        (Unit::Vh, ResolveError::MissingViewport(Unit::Vh)),
        (Unit::Vmin, ResolveError::MissingViewport(Unit::Vmin)),
        (Unit::Vmax, ResolveError::MissingViewport(Unit::Vmax)),
        (Unit::Vi, ResolveError::MissingViewport(Unit::Vi)),
        (Unit::Vb, ResolveError::MissingViewport(Unit::Vb)),
        (Unit::Svw, ResolveError::MissingViewport(Unit::Svw)),
        (Unit::Svh, ResolveError::MissingViewport(Unit::Svh)),
        (Unit::Svmin, ResolveError::MissingViewport(Unit::Svmin)),
        (Unit::Svmax, ResolveError::MissingViewport(Unit::Svmax)),
        (Unit::Svi, ResolveError::MissingViewport(Unit::Svi)),
        (Unit::Svb, ResolveError::MissingViewport(Unit::Svb)),
        (Unit::Lvw, ResolveError::MissingViewport(Unit::Lvw)),
        (Unit::Lvh, ResolveError::MissingViewport(Unit::Lvh)),
        (Unit::Lvmin, ResolveError::MissingViewport(Unit::Lvmin)),
        (Unit::Lvmax, ResolveError::MissingViewport(Unit::Lvmax)),
        (Unit::Lvi, ResolveError::MissingViewport(Unit::Lvi)),
        (Unit::Lvb, ResolveError::MissingViewport(Unit::Lvb)),
        (Unit::Dvw, ResolveError::MissingViewport(Unit::Dvw)),
        (Unit::Dvh, ResolveError::MissingViewport(Unit::Dvh)),
        (Unit::Dvmin, ResolveError::MissingViewport(Unit::Dvmin)),
        (Unit::Dvmax, ResolveError::MissingViewport(Unit::Dvmax)),
        (Unit::Dvi, ResolveError::MissingViewport(Unit::Dvi)),
        (Unit::Dvb, ResolveError::MissingViewport(Unit::Dvb)),
        (Unit::Cqw, ResolveError::MissingContainer(Unit::Cqw)),
        (Unit::Cqh, ResolveError::MissingContainer(Unit::Cqh)),
        (Unit::Cqi, ResolveError::MissingContainer(Unit::Cqi)),
        (Unit::Cqb, ResolveError::MissingContainer(Unit::Cqb)),
        (Unit::Cqmin, ResolveError::MissingContainer(Unit::Cqmin)),
        (Unit::Cqmax, ResolveError::MissingContainer(Unit::Cqmax)),
        (Unit::Fr, ResolveError::NotResolvable(Unit::Fr)),
    ];
    for (unit, want) in cases {
        assert_eq!(
            length(2.0, *unit).resolve(&context),
            Err(want.clone()),
            "{unit:?}"
        );
    }
}
