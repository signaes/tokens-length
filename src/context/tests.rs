use super::*;
use crate::ContextError;

fn context(font_size: f32, root_font_size: f32) -> Context {
    Context::new(font_size, root_font_size).unwrap_or_else(|err| panic!("{err}"))
}

#[test]
fn context_keeps_the_sizes_and_optional_basis_it_is_given() {
    let plain = context(16.0, 20.0);
    assert_eq!(plain.font_size(), 16.0);
    assert_eq!(plain.root_font_size(), 20.0);
    assert_eq!(plain.basis(), None);

    let based = plain
        .with_basis(400.0)
        .unwrap_or_else(|err| panic!("{err}"));
    assert_eq!(based.font_size(), 16.0);
    assert_eq!(based.root_font_size(), 20.0);
    assert_eq!(based.basis(), Some(400.0));
}

#[test]
fn finite_zero_and_negative_sizes_are_accepted() {
    let zero = context(0.0, 0.0);
    assert_eq!((zero.font_size(), zero.root_font_size()), (0.0, 0.0));

    let negative = context(-16.0, -20.0);
    assert_eq!(
        (negative.font_size(), negative.root_font_size()),
        (-16.0, -20.0)
    );
}

#[test]
fn non_finite_context_values_are_rejected() {
    let cases: &[(f32, f32, ContextError)] = &[
        (
            f32::NAN,
            20.0,
            ContextError::NonFiniteFontSize("NaN".into()),
        ),
        (
            16.0,
            f32::INFINITY,
            ContextError::NonFiniteRootFontSize("inf".into()),
        ),
    ];
    for (font_size, root_font_size, want) in cases {
        assert_eq!(Context::new(*font_size, *root_font_size), Err(want.clone()));
    }

    let plain = context(16.0, 20.0);
    assert_eq!(
        plain.with_basis(f32::NEG_INFINITY),
        Err(ContextError::NonFiniteBasis("-inf".into()))
    );
}
