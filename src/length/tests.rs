use super::*;

fn parsed(input: &str) -> Length {
    match Length::parse(input) {
        Ok(length) => length,
        Err(err) => panic!("{input}: {err}"),
    }
}

fn length(value: f32, unit: Unit) -> Length {
    match Length::new(value, unit) {
        Ok(length) => length,
        Err(err) => panic!("{value} {unit:?}: {err}"),
    }
}

#[test]
fn constructors_and_accessors_preserve_value_and_unit() {
    let from_px = match Length::px(12.0) {
        Ok(length) => length,
        Err(err) => panic!("{err}"),
    };
    assert_eq!((from_px.value(), from_px.unit()), (12.0, Unit::Px));

    assert_eq!(
        Length::px(f32::NAN),
        Err(crate::ParseError::NonFinite("NaN".into()))
    );

    let length = length(1.5, Unit::Rem);
    assert_eq!((length.value(), length.unit()), (1.5, Unit::Rem));
    assert!(!length.is_zero());
    assert!(parsed("0").is_zero());
    assert!(parsed("-0").is_zero());
}

#[test]
fn formatting_round_trips_for_every_unit_and_extreme_values() {
    let cases = [
        parsed("12px"),
        parsed("1.5rem"),
        parsed("50%"),
        parsed("-8px"),
        parsed("1.2em"),
        parsed("1in"),
        parsed("2fr"),
        parsed("1cqw"),
        parsed("0"),
        parsed("0.5"),
        length(f32::MAX, Unit::Px),
        length(f32::MIN_POSITIVE, Unit::Rem),
        length(-0.0, Unit::Number),
    ];
    for length in cases {
        let text = length.to_string();
        assert_eq!(parsed(&text), length, "{text}");
    }
}

#[test]
fn formatting_uses_short_forms_and_equality_ignores_formatting() {
    assert_eq!(parsed("1.50rem").to_string(), "1.5rem");
    assert_eq!(parsed("1.0px").to_string(), "1px");
    assert_eq!(parsed("0.5").to_string(), "0.5");
    assert_eq!(parsed("1.50rem"), parsed("1.5rem"));
}
