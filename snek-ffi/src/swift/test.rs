use super::*;

#[test]
fn refuses_unsupported_fields_by_name() {
    let library = crate::read(std::path::Path::new("../rattle/lent"), crate::Caller::C).unwrap();
    let error = files(&library).unwrap_err();
    assert!(
        error.contains("Scale") && error.contains("factor") && error.contains("F32"),
        "{error}"
    );
}

#[test]
fn refuses_to_return_a_view_of_swift_memory_as_a_foreign_borrow() {
    let mut library =
        crate::read(std::path::Path::new("../rattle/slab"), crate::Caller::C).unwrap();
    let function = &mut library.api.functions[0];
    function.ok = function.params[0].ty.clone();
    function.loans = vec![Some(Arg::Param(0))];
    let name = function.name().to_owned();
    let error = files(&library).unwrap_err();
    assert!(
        error.contains(&name) && error.contains("borrow returned from a Swift Span"),
        "{error}"
    );
}
