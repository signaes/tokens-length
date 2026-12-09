use super::*;

fn parsed(input: &str) -> Length {
    Length::parse(input).unwrap_or_else(|err| panic!("{input}: {err}"))
}

#[test]
fn parses_every_unit_a_token_file_uses() {
    let cases: &[(&str, f32, Unit)] = &[
        ("12px", 12.0, Unit::Px),
        ("0", 0.0, Unit::Number),
        ("1.5rem", 1.5, Unit::Rem),
        ("1.2em", 1.2, Unit::Em),
        ("50%", 50.0, Unit::Percent),
        ("-8px", -8.0, Unit::Px),
        ("0.5", 0.5, Unit::Number),
        (" 24px ", 24.0, Unit::Px),
    ];
    for (input, value, unit) in cases {
        let length = parsed(input);
        assert_eq!((length.value(), length.unit()), (*value, *unit), "{input}");
    }
}

#[test]
fn rem_is_not_read_as_em() {
    assert_eq!(parsed("1rem").unit(), Unit::Rem);
    assert_eq!(parsed("1em").unit(), Unit::Em);
}

#[test]
fn resolution_uses_the_context_it_is_given() {
    let context = Context::new(16.0, 20.0).with_basis(400.0);
    let cases: &[(&str, f32)] = &[
        ("12px", 12.0),
        ("2em", 32.0),
        ("2rem", 40.0),
        ("50%", 200.0),
        ("3", 3.0),
    ];
    for (input, want) in cases {
        assert_eq!(parsed(input).resolve(&context).unwrap(), *want, "{input}");
    }
}

#[test]
fn a_percentage_without_a_basis_is_an_error() {
    let context = Context::new(16.0, 20.0);
    assert_eq!(
        parsed("50%").resolve(&context),
        Err(ResolveError::MissingBasis)
    );
}

#[test]
fn formatting_round_trips() {
    for input in ["12px", "1.5rem", "50%", "-8px", "0"] {
        let length = parsed(input);
        assert_eq!(parsed(&length.to_string()), length, "{input}");
    }
    assert_eq!(parsed("1.50rem").to_string(), "1.5rem");
    assert_eq!(parsed("0.5").to_string(), "0.5");
}

#[test]
fn bad_input_is_an_error() {
    let cases: &[(&str, ParseError)] = &[
        ("", ParseError::Empty),
        ("px", ParseError::BadNumber("".into())),
        ("12pt", ParseError::BadUnit("pt".into())),
        ("abc", ParseError::BadUnit("abc".into())),
        ("12pt", ParseError::BadUnit("pt".into())),
    ];
    for (input, want) in cases {
        assert_eq!(&Length::parse(input).unwrap_err(), want, "{input}");
    }
    assert!(matches!(
        Length::new(f32::NAN, Unit::Px),
        Err(ParseError::NonFinite(_))
    ));
    assert!(matches!(
        Length::new(f32::INFINITY, Unit::Px),
        Err(ParseError::NonFinite(_))
    ));
}

#[test]
fn from_str_agrees_with_parse() {
    let length: Length = "8px".parse().expect("parses");
    assert_eq!(length, parsed("8px"));
}
