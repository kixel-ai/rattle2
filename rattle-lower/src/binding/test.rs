use super::*;

fn checked(binding: Binding) -> CheckedBinding {
    CheckedBinding { binding }
}

#[test]
fn joining_bindings_preserves_the_entire_abi() {
    let one = Binding {
        imports: [("a::call".into(), CALLED.into())].into(),
        ..Default::default()
    };
    let mut two = Binding {
        jni: true,
        exports: [("b::run".into(), "run".into())].into(),
        imports: [("b::call".into(), CALLED.into())].into(),
        opaque: ["b::Opaque".into()].into(),
        handles: ["b::Handle".into()].into(),
        pointers: ["b::Pointer".into()].into(),
        borrows: ["b::Borrow".into()].into(),
        values: [("b::Value".into(), "[u32; 2]".into())].into(),
    };
    let merged = checked(one.clone()).join(checked(two.clone())).unwrap();
    two.imports.extend(one.imports);
    assert_eq!(*merged, two);
    for invalid in [
        Binding {
            imports: [("b::run".into(), "other".into())].into(),
            ..Default::default()
        },
        Binding {
            imports: [("a::other".into(), "run".into())].into(),
            ..Default::default()
        },
        Binding {
            handles: ["b::Opaque".into()].into(),
            ..Default::default()
        },
        Binding {
            values: [("b::Value".into(), "[u32; 1]".into())].into(),
            ..Default::default()
        },
        Binding {
            exports: [("c::run".into(), "c_run".into())].into(),
            ..Default::default()
        },
    ] {
        assert!(merged.clone().join(checked(invalid)).is_err());
    }
}
