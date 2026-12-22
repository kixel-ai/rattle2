//! That each construct with no translation is refused, by name.

/// Puts a statement in a function with a few locals, and translates it.
fn translate(statement: &str) -> Result<String, String> {
    let mir = format!(
        "fn f(_0: usize, _1: non_null) -> usize {{ term t0 = Pair::P let _2: u32 let _3: bool let _4: t0 {statement} return _0 }}
         type Pair::P {{ variant(u8, u32) }}"
    );
    mir2c::translate(&mir, &["f".to_string()])
}

#[track_caller]
fn refuses(statement: &str, message: &str) {
    let error = translate(statement).expect_err(statement);
    assert!(error.contains(message), "{statement}: {error}");
}

#[test]
fn constructs_without_a_rule() {
    assert!(translate("_2 = load *(_1: t0).0.1").is_ok());

    refuses("_2 = neg u32 _2", "no translation for `neg`");
    refuses(
        "_2 = add.checked u32 _2, _2",
        "no translation for `add.checked`",
    );
    refuses(
        "_2 = load *(_1: u32).unaligned",
        "no translation for `unaligned`",
    );
    refuses("_2 = load *(_1: i32)", "no translation for `i32`");
    refuses("_2 = extract _4.1.0", "no translation for `an enum`");
    refuses(
        "_2 = call method Clone::clone(_2)",
        "no translation for `call method`",
    );
    refuses(
        "_2 = call indirect _1(_2)",
        "no translation for `call indirect`",
    );
    refuses("other SystemCall(1)", "no translation for `SystemCall`");
    refuses(
        "_2 = rem.wrapping u32 _2, _2",
        "no translation for `rem.wrapping`",
    );
    refuses("_2 = load *(_1: u32)[_0]", "isn't an array");
    refuses(
        "_2 = intrinsic black_box.u32(_2)",
        "no translation for `intrinsic black_box`",
    );
    refuses("unreachable", "no translation for `unreachable`");
}

#[test]
fn text_that_no_compiler_would_print() {
    refuses("_2 = _0", "_2 is Int(32), and not Usize");
    refuses("_2 = 4294967296:u32", "doesn't fit");
    refuses("_9 = _0", "there is no local _9");
    refuses("_2 = extract _4.0.7", "has no field 7");
    refuses("_0 = call g(_0)", "the function g isn't in the input");
    refuses("exit 0", "leaves the function");
    let error = mir2c::translate("fn f(_0: usize", &[]).expect_err("half a function");
    assert!(error.contains("the text ends early"), "{error}");
}

#[test]
fn enums_and_layouts_without_a_rule() {
    let with = |item: &str| {
        let mir = format!(
            "fn f(_0: usize) -> usize {{ term t0 = T::T return _0 }} type T::T {{ {item} }}"
        );
        mir2c::translate(&mir, &["f".to_string()]).expect_err(item)
    };
    assert!(with("variant(u8) variant(u8)").contains("an enum"));
    assert!(with("variant(u8) align 16").contains("`align`"));
    assert!(with("variant(u8, u8) order [0, 0]").contains("each field once"));
    assert!(with("term t0 = [t0; 4] variant(t0)").contains("there is no term t0"));
}

#[test]
fn two_items_with_one_name_in_c() {
    let mir =
        "fn f(_0: usize) -> usize { term t0 = u8 term t1 = T::T<t0> term t2 = T::T__u8 return _0 }
               type T::T<t0> { variant(t0) } type T::T__u8 { variant(u64) }";
    let error = mir2c::translate(mir, &["f".to_string()]).expect_err("a clash");
    assert!(error.contains("T_T__u8"), "{error}");
}
