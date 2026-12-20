use super::*;
use crate::unit::Unit;

#[test]
fn resolve_error_display_explains_each_missing_context() {
    let cases: &[(ResolveError, &str)] = &[
        (
            ResolveError::MissingBasis,
            "a percentage needs a basis to resolve against",
        ),
        (
            ResolveError::MissingFontMetric(Unit::Ex),
            "`ex` needs a font metric the context does not carry",
        ),
        (
            ResolveError::MissingViewport(Unit::Vw),
            "`vw` needs viewport dimensions the context does not carry",
        ),
        (
            ResolveError::MissingContainer(Unit::Cqw),
            "`cqw` needs container dimensions the context does not carry",
        ),
        (
            ResolveError::NotResolvable(Unit::Fr),
            "`fr` is not a resolvable length",
        ),
    ];
    for (error, want) in cases {
        assert_eq!(error.to_string(), *want);
    }
}

#[test]
fn context_error_display_names_the_field_and_value() {
    let cases: &[(ContextError, &str)] = &[
        (
            ContextError::NonFiniteFontSize("NaN".into()),
            "font size `NaN` is not finite",
        ),
        (
            ContextError::NonFiniteRootFontSize("inf".into()),
            "root font size `inf` is not finite",
        ),
        (
            ContextError::NonFiniteBasis("-inf".into()),
            "percentage basis `-inf` is not finite",
        ),
    ];
    for (error, want) in cases {
        assert_eq!(error.to_string(), *want);
    }
}
