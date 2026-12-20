use super::*;

#[test]
fn suffix_matches_each_unit() {
    let cases: &[(Unit, &str)] = &[
        (Unit::Px, "px"),
        (Unit::Em, "em"),
        (Unit::Rem, "rem"),
        (Unit::Percent, "%"),
        (Unit::Number, ""),
    ];
    for (unit, want) in cases {
        assert_eq!(unit.suffix(), *want, "{unit:?}");
    }
}

#[test]
fn display_prints_the_suffix() {
    let cases: &[(Unit, &str)] = &[
        (Unit::Px, "px"),
        (Unit::Em, "em"),
        (Unit::Rem, "rem"),
        (Unit::Percent, "%"),
        (Unit::Number, ""),
    ];
    for (unit, want) in cases {
        assert_eq!(unit.to_string(), *want, "{unit:?}");
    }
}
