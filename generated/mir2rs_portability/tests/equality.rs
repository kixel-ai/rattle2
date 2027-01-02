//! Call the generated implementations with the same inputs as Rattle's interpreter.

use mir2rs_portability::{Label, Query, Scope, TimeRange, label, level, query};

#[test]
fn compares_opaque_fields_and_their_owner() {
    fn total<T: Eq>() {}
    total::<TimeRange>();
    total::<Scope>();
    total::<Label<'_>>();
    total::<Query>();
    let a = query(1, None, "ab".into(), 0);
    assert_eq!(a, query(1, None, "ab".into(), 0));
    assert_ne!(a, query(1, Some(0), "ab".into(), 0));
    assert_ne!(a, query(1, None, "ab".into(), 1));
    assert_ne!(a, query(1, None, "ac".into(), 0));
    assert_ne!(level(f64::NAN), level(f64::NAN));
    assert_eq!(level(-0.0), level(0.0));
}

#[test]
fn equality_cases() {
    const CASES: &str = include_str!("../../../rattle/mir2rs_portability/mir/cases.txt");
    record::replay(CASES, "equality_cases", |input| {
        let x = input[0];
        let end = (x != 0).then_some(u64::from(x));
        let a = query(1, end, "ab".into(), x);
        let b = query(1, Some(1), "ab".into(), 1);
        let c = query(2, end, "ac".into(), x);
        let real = level(if x == 0 { -0.0 } else { f64::NAN });
        u64::from(a.range == b.range)
            | u64::from(a.range == c.range) << 1
            | u64::from(a.scope == b.scope) << 2
            | u64::from(a.scope == c.scope) << 3
            | u64::from(a.scope.eq(&a.scope)) << 4
            | u64::from(real == level(0.0)) << 5
            | u64::from(real.eq(&real)) << 6
            | u64::from(label(input) == label(&[1])) << 7
    });
}
