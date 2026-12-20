use super::*;

const UNITS: &[(Unit, &str)] = &[
    (Unit::Px, "px"),
    (Unit::Cm, "cm"),
    (Unit::Mm, "mm"),
    (Unit::In, "in"),
    (Unit::Pt, "pt"),
    (Unit::Pc, "pc"),
    (Unit::Q, "q"),
    (Unit::Em, "em"),
    (Unit::Rem, "rem"),
    (Unit::Ex, "ex"),
    (Unit::Ch, "ch"),
    (Unit::Cap, "cap"),
    (Unit::Rcap, "rcap"),
    (Unit::Lh, "lh"),
    (Unit::Rlh, "rlh"),
    (Unit::Vw, "vw"),
    (Unit::Vh, "vh"),
    (Unit::Vmin, "vmin"),
    (Unit::Vmax, "vmax"),
    (Unit::Vi, "vi"),
    (Unit::Vb, "vb"),
    (Unit::Svw, "svw"),
    (Unit::Svh, "svh"),
    (Unit::Svmin, "svmin"),
    (Unit::Svmax, "svmax"),
    (Unit::Svi, "svi"),
    (Unit::Svb, "svb"),
    (Unit::Lvw, "lvw"),
    (Unit::Lvh, "lvh"),
    (Unit::Lvmin, "lvmin"),
    (Unit::Lvmax, "lvmax"),
    (Unit::Lvi, "lvi"),
    (Unit::Lvb, "lvb"),
    (Unit::Dvw, "dvw"),
    (Unit::Dvh, "dvh"),
    (Unit::Dvmin, "dvmin"),
    (Unit::Dvmax, "dvmax"),
    (Unit::Dvi, "dvi"),
    (Unit::Dvb, "dvb"),
    (Unit::Cqw, "cqw"),
    (Unit::Cqh, "cqh"),
    (Unit::Cqi, "cqi"),
    (Unit::Cqb, "cqb"),
    (Unit::Cqmin, "cqmin"),
    (Unit::Cqmax, "cqmax"),
    (Unit::Fr, "fr"),
    (Unit::Percent, "%"),
    (Unit::Number, ""),
];

#[test]
fn suffix_matches_each_unit() {
    for (unit, want) in UNITS {
        assert_eq!(unit.suffix(), *want, "{unit:?}");
    }
}

#[test]
fn display_prints_the_suffix() {
    for (unit, want) in UNITS {
        assert_eq!(unit.to_string(), *want, "{unit:?}");
    }
}

#[test]
fn from_suffix_parses_every_unit_and_rejects_unknowns() {
    for (unit, suffix) in UNITS {
        assert_eq!(Unit::from_suffix(suffix), Some(*unit), "{unit:?}");
    }

    assert_eq!(Unit::from_suffix("rem"), Some(Unit::Rem));
    assert_eq!(Unit::from_suffix("em"), Some(Unit::Em));
    assert_eq!(Unit::from_suffix("svmin"), Some(Unit::Svmin));
    assert_eq!(Unit::from_suffix("vmin"), Some(Unit::Vmin));
    assert_eq!(Unit::from_suffix("1rem"), None);
    assert_eq!(Unit::from_suffix("PX"), None);
    assert_eq!(Unit::from_suffix("nope"), None);
}
