use super::*;
use crate::mono::{Request, lower};
use rattle_ir::types::Types;

#[test]
fn recursive_storage_has_no_pointer_classification() {
    let program =
        rattle_ir::parse::parse("type c::Cycle { term t0 = c::Cycle variant(t0) }").unwrap();
    let mut types = Types::new(&program);
    let id = types.intern(Type::Named("c::Cycle".into(), vec![]));
    let unit = lower(types, Default::default(), &Request::default());
    let mut storage = Storage::default();
    assert!(
        storage
            .has_pointer(&unit, id)
            .unwrap_err()
            .contains("recursive storage")
    );
}
