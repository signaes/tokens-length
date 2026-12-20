use super::*;

fn parsed(input: &str) -> Length {
    match Length::parse(input) {
        Ok(length) => length,
        Err(err) => panic!("{input}: {err}"),
    }
}

fn parse_error(input: &str) -> ParseError {
    match Length::parse(input) {
        Err(err) => err,
        Ok(length) => panic!("expected error for {input}, got {length}"),
    }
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
        ("+5", 5.0, Unit::Number),
        (".5", 0.5, Unit::Number),
        ("5.", 5.0, Unit::Number),
        ("1e3px", 1000.0, Unit::Px),
        ("1E3", 1000.0, Unit::Number),
        ("1e-3rem", 1e-3, Unit::Rem),
    ];
    for (input, value, unit) in cases {
        let length = parsed(input);
        assert_eq!((length.value(), length.unit()), (*value, *unit), "{input}");
    }
}

#[test]
fn parses_and_formats_every_css_length_unit() {
    for unit in Unit::SUFFIXED {
        let input = format!("1.5{}", unit.suffix());
        let length = parsed(&input);
        assert_eq!(length.unit(), unit, "{input}");
        assert_eq!(length.to_string(), input);
        assert_eq!(parsed(&length.to_string()), length, "{input}");
    }

    let number = parsed("1.5");
    assert_eq!(number.unit(), Unit::Number);
    assert_eq!(number.to_string(), "1.5");
}

#[test]
fn rem_is_not_read_as_em() {
    assert_eq!(parsed("1rem").unit(), Unit::Rem);
    assert_eq!(parsed("1em").unit(), Unit::Em);
}

#[test]
fn bad_input_is_an_error() {
    let cases: &[(&str, ParseError)] = &[
        ("", ParseError::Empty),
        ("   ", ParseError::Empty),
        ("px", ParseError::BadNumber("".into())),
        ("-px", ParseError::BadNumber("-".into())),
        ("12pz", ParseError::BadUnit("pz".into())),
        ("abc", ParseError::BadUnit("abc".into())),
        ("1e", ParseError::BadUnit("e".into())),
        ("+", ParseError::BadNumber("+".into())),
        ("1.2.3px", ParseError::BadNumber("1.2.3".into())),
        ("12 px", ParseError::BadNumber("12 ".into())),
        ("1rempx", ParseError::BadNumber("1rem".into())),
        ("1e999px", ParseError::NonFinite("inf".into())),
        ("1e999", ParseError::NonFinite("inf".into())),
        ("NaNpx", ParseError::NonFinite("NaN".into())),
        ("é", ParseError::BadUnit("é".into())),
        ("12é", ParseError::BadUnit("é".into())),
        ("12µpx", ParseError::BadNumber("12µ".into())),
        ("😀", ParseError::BadUnit("😀".into())),
    ];
    for (input, want) in cases {
        assert_eq!(parse_error(input), *want, "{input}");
    }

    let direct: &[(f32, Unit, ParseError)] = &[
        (f32::NAN, Unit::Px, ParseError::NonFinite("NaN".into())),
        (f32::INFINITY, Unit::Px, ParseError::NonFinite("inf".into())),
        (
            f32::NEG_INFINITY,
            Unit::Px,
            ParseError::NonFinite("-inf".into()),
        ),
    ];
    for (value, unit, want) in direct {
        assert_eq!(Length::new(*value, *unit), Err(want.clone()));
    }
}

#[test]
fn parse_error_display_names_the_problem() {
    let cases: &[(ParseError, &str)] = &[
        (ParseError::Empty, "empty length"),
        (ParseError::BadNumber("abc".into()), "`abc` is not a number"),
        (ParseError::BadUnit("pt".into()), "`pt` is not a known unit"),
        (ParseError::NonFinite("inf".into()), "`inf` is not finite"),
    ];
    for (error, want) in cases {
        assert_eq!(error.to_string(), *want);
    }
}

#[test]
fn from_str_agrees_with_parse() {
    let length: Length = match "8px".parse() {
        Ok(length) => length,
        Err(err) => panic!("{err}"),
    };
    assert_eq!(length, parsed("8px"));
}
