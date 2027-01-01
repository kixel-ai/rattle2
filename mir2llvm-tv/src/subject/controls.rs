use super::*;
use crate::module::Outcome;
use mir2llvm::CheckedBinding;
use std::collections::BTreeMap;

fn root() -> std::path::PathBuf {
    Path::new("..").to_path_buf()
}

fn c_module() -> (Subject, String) {
    let subject = Subject::of_crate(
        &root().join("rattle/c_abi_models"),
        rattle_ir::proof::package(&root().join("rattle/c_abi_models")).unwrap(),
        mir2llvm::NativeTarget::LinuxX64.into(),
        &[],
    )
    .unwrap();
    let module = subject.translate(&subject.exports).unwrap();
    (subject, module)
}

fn synthetic_c(
    source: &str,
    mir: &str,
    binding: Binding,
) -> (Program, Interface, CheckedBinding, String) {
    let Package { program, interface } = rattle_fixtures::package("t", source, mir).unwrap();
    let axioms = binding
        .axioms(&interface)
        .unwrap()
        .lines()
        .flat_map(|line| {
            if line.starts_with("axiom ") {
                vec![line, "    // Why: synthetic TV boundary control"].into_iter()
            } else {
                vec![line].into_iter()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let binding = binding.verify_text(&axioms, &program, &interface).unwrap();
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Request::default()
    };
    let module = mir2llvm::translate(
        UnprovedProgram::new(&program).assume_proven_for_testing(),
        &request,
        Subject::options(mir2llvm::NativeTarget::LinuxX64.into(), Build::Plain).unwrap(),
    )
    .unwrap()
    .text;
    (program, interface, binding, module)
}

fn synthetic_clean(
    program: &Program,
    interface: &Interface,
    binding: &CheckedBinding,
    module: &str,
) {
    let reports = walk_c(program, module, interface, binding).unwrap();
    let (verdicts, _) = crate::verdict::settle(&[reports], 20, None).unwrap();
    assert!(
        verdicts[0].iter().all(|it| it.findings.is_empty()),
        "valid synthetic boundary failed: {:?}",
        verdicts[0]
    );
}

fn mutate_export(module: &str, name: &str, from: &str, to: &str) -> String {
    let at = module
        .find(&format!("@{name}("))
        .unwrap_or_else(|| panic!("no export {name}"));
    let start = module[..at].rfind("\ndefine ").unwrap();
    let end = start + module[start..].find("\n}").unwrap();
    let own = &module[start..end];
    assert!(own.contains(from), "{name} has no {from}");
    format!(
        "{}{}{}",
        &module[..start],
        own.replacen(from, to, 1),
        &module[end..]
    )
}

fn c_fails(subject: &Subject, module: &str, path: &str, reason: &str) {
    let reports = walk_c(
        &subject.program,
        module,
        subject.interface.as_ref().unwrap(),
        subject.binding.as_ref().unwrap(),
    )
    .unwrap();
    let (verdicts, _) = crate::verdict::settle(&[reports], 20, None).unwrap();
    assert!(
        verdicts[0].iter().any(|it| it.path.contains(path)
            && it
                .findings
                .iter()
                .any(|finding| finding.why.contains(reason))),
        "{path} did not fail for {reason}: {:?}",
        verdicts[0]
            .iter()
            .filter(|it| it.path.contains(path))
            .flat_map(|it| &it.findings)
            .map(|finding| &finding.why)
            .collect::<Vec<_>>()
    );
}

fn c_fails_reason(subject: &Subject, module: &str, reason: &str) {
    let reports = walk_c(
        &subject.program,
        module,
        subject.interface.as_ref().unwrap(),
        subject.binding.as_ref().unwrap(),
    )
    .unwrap();
    let (verdicts, _) = crate::verdict::settle(&[reports], 20, None).unwrap();
    assert!(
        verdicts[0].iter().any(|it| it
            .findings
            .iter()
            .any(|finding| finding.why.contains(reason))),
        "no C export failed for {reason}"
    );
}

#[test]
fn catches_null_slice_without_nonzero_guard() {
    let (subject, module) = c_module();
    let wrong = module.replacen("icmp ne i64 %a1, 0", "icmp ne i64 %a1, 1", 1);
    c_fails(
        &subject,
        &wrong,
        "c_abi::nth",
        "null and nonzero-length guard",
    );
}

#[test]
fn catches_omitted_slice_length_cap() {
    let (subject, module) = c_module();
    let wrong = module.replacen(
        "icmp ugt i64 %a1, 2305843009213693951",
        "icmp ugt i64 %a1, 2305843009213693952",
        1,
    );
    c_fails(
        &subject,
        &wrong,
        "c_abi::nth",
        "null and nonzero-length guard",
    );
}

#[test]
fn catches_omitted_reference_alignment_check() {
    let (subject, module) = c_module();
    let start = module.find("define i32 @c_abi_peeked").unwrap();
    let end = start + module[start..].find("\n}\n").unwrap();
    let own = &module[start..end];
    let wrong = format!(
        "{}{}{}",
        &module[..start],
        own.replacen("and i64 %v11, 3", "and i64 %v11, 0", 1),
        &module[end..]
    );
    c_fails(
        &subject,
        &wrong,
        "c_abi::peeked",
        "bypassed before the call",
    );
}

#[test]
fn catches_omitted_result_reference_parameter_check() {
    let source = r#"
public_fn t::f {
parameter it "Result<&u32, Err>"
result "u32"
}
public_type t::Err {
field "set" "()" private
}
"#;
    let mir = r#"
fn t::f(_0: t2) -> u32 {
term t0 = non_null term t1 = t::Err term t2 = core::result::Result<t0, t1>
return 0:u32
}
type core::result::Result<t0, t1> { variant(t0) variant(t1) }
type t::Err { variant() }
"#;
    let binding = Binding {
        exports: BTreeMap::from([("t::f".into(), "f".into())]),
        ..Binding::default()
    };
    let (program, interface, binding, module) = synthetic_c(source, mir, binding);
    synthetic_clean(&program, &interface, &binding, &module);
    let wrong = mutate_export(&module, "f", ", 3", ", 0");
    let reports = walk_c(&program, &wrong, &interface, &binding).unwrap();
    let (verdicts, _) = crate::verdict::settle(&[reports], 20, None).unwrap();
    assert!(
        verdicts[0]
            .iter()
            .any(|it| { it.path.contains("t::f") && !it.findings.is_empty() }),
        "Result reference alignment mutation was accepted: {:?}",
        verdicts[0]
    );
}

#[test]
fn catches_omitted_mutable_slice_post_call_scan() {
    let source = r#"
public_import t::m {
unsafe
parameter it "&'static mut [bool]"
result "()"
}
public_fn t::f {
parameter it "&'static mut [bool]"
result "u32"
}
"#;
    let mir = r#"
fn "t::extern-m"(_0: t1) -> unit {
term t0 = bool term t1 = core::slice::MutSlice<t0>
let _1: unit
_1 = call "t::extern-m"(_0)
return _1
}
fn t::f(_0: t1) -> u32 {
term t0 = bool term t1 = core::slice::MutSlice<t0>
let _1: unit
_1 = call "t::extern-m"(_0)
return 0:u32
}
type core::slice::MutSlice<t0> { variant(non_null, usize) }
"#;
    let binding = Binding {
        exports: BTreeMap::from([("t::f".into(), "f".into())]),
        imports: BTreeMap::from([("t::m".into(), "m".into())]),
        ..Binding::default()
    };
    let (program, interface, binding, module) = synthetic_c(source, mir, binding);
    synthetic_clean(&program, &interface, &binding, &module);
    let wrong = mutate_export(&module, "f", "icmp ugt i8", "icmp eq i8");
    let reports = walk_c(&program, &wrong, &interface, &binding).unwrap();
    let (verdicts, _) = crate::verdict::settle(&[reports], 20, None).unwrap();
    assert!(
        verdicts[0].iter().any(|it| {
            it.path.contains("t::f")
                && it
                    .findings
                    .iter()
                    .any(|finding| finding.why.contains("after an invalid"))
        }),
        "mutable post-call scan mutation was accepted: {:?}",
        verdicts[0]
    );
}

#[test]
fn catches_omitted_reference_import_return_check() {
    let source = r#"
public_import t::m {
unsafe
result "Result<&u32, Err>"
}

public_fn t::f {
result "u32"
}
public_type t::Err {
field "set" "()" private
}
"#;
    let mir = r#"
fn "t::extern-m"() -> t2 {
term t0 = non_null term t1 = t::Err term t2 = core::result::Result<t0, t1>
let _0: t2
_0 = call "t::extern-m"()
return _0
}
fn t::f() -> u32 {
term t0 = non_null term t1 = t::Err term t2 = core::result::Result<t0, t1>
let _0: t2
_0 = call "t::extern-m"()
return 0:u32
}
type core::result::Result<t0, t1> { variant(t0) variant(t1) }
type t::Err { variant() }
"#;
    let binding = Binding {
        exports: BTreeMap::from([("t::f".into(), "f".into())]),
        imports: BTreeMap::from([("t::m".into(), "m".into())]),
        ..Binding::default()
    };
    let (program, interface, binding, module) = synthetic_c(source, mir, binding);
    synthetic_clean(&program, &interface, &binding, &module);
    let wrong = module.replacen("icmp ne i64 %v12, 0", "icmp ne i64 %v12, 1", 1);
    let reports = walk_c(&program, &wrong, &interface, &binding).unwrap();
    let (verdicts, _) = crate::verdict::settle(&[reports], 20, None).unwrap();
    assert!(
        verdicts[0]
            .iter()
            .any(|it| { it.path.contains("t::extern-m") && !it.findings.is_empty() }),
        "reference import return mutation was accepted: {:?}",
        verdicts[0]
    );
}

#[test]
fn accepts_checked_aligned_reference_import_return_with_bool() {
    let source = r#"
public_import t::m {
unsafe
result "Result<&Pair, Err>"
}
public_fn t::f {
result "u32"
}
public_type t::Pair {
repr "C"
field "flag" "bool" public
}
public_type t::Err {
field "set" "()" private
}
"#;
    let mir = r#"
fn "t::extern-m"() -> t3 {
term t0 = non_null term t1 = t::Pair term t2 = t::Err term t3 = core::result::Result<t0, t2>
let _0: t3
_0 = call "t::extern-m"()
return _0
}
fn t::f() -> u32 {
term t0 = non_null term t1 = t::Pair term t2 = t::Err term t3 = core::result::Result<t0, t2>
let _0: t3
_0 = call "t::extern-m"()
return 0:u32
}
type core::result::Result<t0, t1> { variant(t0) variant(t1) }
type t::Pair { term t0 = bool variant(t0) }
type t::Err { variant() }
"#;
    let binding = Binding {
        exports: BTreeMap::from([("t::f".into(), "f".into())]),
        imports: BTreeMap::from([("t::m".into(), "m".into())]),
        ..Binding::default()
    };
    let (program, interface, binding, module) = synthetic_c(source, mir, binding);
    synthetic_clean(&program, &interface, &binding, &module);
    let wrong = module.replacen("icmp ugt i8 %v17, 1", "icmp ugt i8 %v17, 2", 1);
    let reports = walk_c(&program, &wrong, &interface, &binding).unwrap();
    let (verdicts, _) = crate::verdict::settle(&[reports], 20, None).unwrap();
    assert!(
        verdicts[0]
            .iter()
            .any(|it| { it.path.contains("t::extern-m") && !it.findings.is_empty() }),
        "reference return element validation mutation was accepted: {:?}",
        verdicts[0]
    );
}

#[test]
fn catches_memory_access_without_pointer_provenance() {
    let (subject, module) = c_module();
    let wrong = module.replacen(
        "  %v6 = getelementptr i8, ptr %a0, i64 %v5",
        "  %v6 = inttoptr i64 %v5 to ptr",
        1,
    );
    c_fails_reason(&subject, &wrong, "provenance");
}

#[test]
fn catches_flipped_scalar_extension() {
    let (subject, module) = c_module();
    let wrong = module.replacen("i8 signext %a1", "i8 zeroext %a1", 1);
    c_fails(&subject, &wrong, "c_abi::picked", "wrong scalar extension");
}

#[test]
fn catches_dropped_scalar_extension() {
    let (subject, module) = c_module();
    let wrong = module.replacen("i8 signext %a1", "i8 %a1", 1);
    c_fails(&subject, &wrong, "c_abi::picked", "wrong scalar extension");
}

#[test]
fn catches_flipped_zero_extension() {
    let (subject, module) = c_module();
    let at = module
        .find("zeroext %a")
        .expect("C module has no zeroext export parameter");
    let wrong = format!(
        "{}{}{}",
        &module[..at],
        module[at..].replacen("zeroext", "signext", 1),
        ""
    );
    c_fails_reason(&subject, &wrong, "wrong scalar extension");
}

#[test]
fn catches_dropped_zero_extension() {
    let (subject, module) = c_module();
    let at = module
        .find("zeroext %a")
        .expect("C module has no zeroext export parameter");
    let wrong = format!(
        "{}{}{}",
        &module[..at],
        module[at..].replacen("zeroext", "", 1),
        ""
    );
    c_fails_reason(&subject, &wrong, "wrong scalar extension");
}

#[test]
fn catches_mispacked_sret() {
    let (subject, module) = c_module();
    let wrong = module.replacen(
        "define void @c_abi_moved(ptr sret([24 x i8])",
        "define void @c_abi_moved(ptr sret([0 x i8])",
        1,
    );
    c_fails(&subject, &wrong, "c_abi::moved", "sret size");
}

#[test]
fn catches_mispacked_aggregate_offset() {
    let (subject, module) = c_module();
    let wrong = module.replacen(
        "getelementptr i8, ptr %a1, i64 16",
        "getelementptr i8, ptr %a1, i64 8",
        1,
    );
    c_fails(&subject, &wrong, "c_abi::moved", "enum check bypassed");
}

fn web_subject() -> Subject {
    Subject::of_web_crate(
        &root().join("rattle/moq_auth"),
        rattle_ir::proof::package(&root().join("rattle/moq_auth")).unwrap(),
        &[],
        &[],
    )
    .unwrap()
}

fn wire_web_subject() -> Subject {
    Subject::of_web_crate(
        &root().join("rattle/moq_wire"),
        rattle_ir::proof::package(&root().join("rattle/moq_wire")).unwrap(),
        &[],
        &[],
    )
    .unwrap()
}

fn optional_web_subject() -> Subject {
    let folder = root().join("rattle/boundary");
    let package = rattle_ir::proof::package(&folder).unwrap();
    let exports = ["boundary::owned::joined".to_string()];
    let mut subject = Subject::of_web_crate(&folder, package, &[], &exports).unwrap();
    subject.plain.clear();
    subject
}

fn web_parts(subject: &Subject) -> mir2llvm::web::Web {
    let source = subject.web.as_ref().unwrap();
    let options = Wasm32Options::default();
    mir2llvm::web::emit(source, &options, &subject.plain).unwrap()
}

#[test]
fn catches_wrong_web_description_size() {
    let subject = web_subject();
    let mut web = web_parts(&subject);
    let index = web
        .description
        .layouts
        .iter()
        .position(|it| it.size > 0)
        .unwrap();
    web.description.layouts[index].size += 1;
    let error = description::validate(&subject, &web.description).unwrap_err();
    assert!(error.contains("differs from MIR"), "{error}");
}

#[test]
fn catches_wrong_optional_handle_metadata() {
    let subject = optional_web_subject();
    let right = web_parts(&subject);
    description::validate(&subject, &right.description).unwrap();
    let parameter = right.description.functions[0]
        .parameters
        .iter()
        .position(|it| it.optional)
        .unwrap();
    for changed in [false, true] {
        let mut web = web_parts(&subject);
        if changed {
            web.description.functions[0].parameters[parameter].is_changed = true;
        } else {
            web.description.functions[0].parameters[parameter].optional = false;
        }
        let error = description::validate(&subject, &web.description).unwrap_err();
        assert!(error.contains("mutability"), "{error}");
    }
}

#[test]
fn catches_optional_handle_shell_dereference() {
    let subject = optional_web_subject();
    let web = web_parts(&subject);
    let mut wrong = web.module.text.clone();
    let start = wrong.find("\"web boundary::owned::joined\"").unwrap();
    let end = wrong[start..].find("\n}\n").unwrap() + start;
    let call_start = wrong[start..end].find("call fastcc").unwrap() + start;
    let call = wrong[call_start..end].find("ptr %a1").unwrap() + call_start;
    wrong.replace_range(call..call + "ptr %a1".len(), "ptr %a0");
    let reports = walk_web(&subject, &wrong, &web.description).unwrap();
    assert!(
        reports.iter().any(|it| {
            it.path.contains("owned::joined")
                && matches!(&it.outcome, Outcome::Failed(reason, _) if reason.contains("field offset"))
        }),
        "nullable shell operand mutation was not rejected: {reports:?}"
    );
}

#[test]
fn catches_wrong_web_word_stride() {
    let subject = wire_web_subject();
    let mut web = web_parts(&subject);
    let usize = web
        .description
        .names
        .iter()
        .position(|it| it == "usize")
        .expect("web description has no usize type");
    assert_eq!(web.description.layouts[usize].size, 4);
    // A wasm32 usize has a four-byte memory stride.  Eight bytes is the
    // native 64-bit stride and must be rejected by the independent check.
    web.description.layouts[usize].size = 8;
    let error = description::validate(&subject, &web.description).unwrap_err();
    assert!(error.contains("layout"), "{error}");
}

#[test]
fn catches_wrong_web_member_reference() {
    let subject = web_subject();
    let mut web = web_parts(&subject);
    let mut changed = false;
    for own in &mut web.description.types {
        let variants = match own {
            mir2llvm::web::Is::Struct(it) => std::slice::from_mut(it),
            mir2llvm::web::Is::Enum(it) => it.as_mut_slice(),
            _ => continue,
        };
        for variant in variants {
            if let Some(member) = variant.members.first_mut() {
                member.of = member.of.saturating_add(1);
                changed = true;
                break;
            }
        }
        if changed {
            break;
        }
    }
    assert!(changed, "web description has no member to mutate");
    let error = description::validate(&subject, &web.description).unwrap_err();
    assert!(error.contains("references"), "{error}");
}

#[test]
fn catches_wrong_web_function_reference() {
    let subject = web_subject();
    let mut web = web_parts(&subject);
    description::validate(&subject, &web.description).unwrap();
    let function = web
        .description
        .functions
        .iter_mut()
        .find(|it| !it.parameters.is_empty())
        .expect("web description has no function parameter");
    function.parameters[0].of = function.parameters[0].of.saturating_add(1);
    let error = description::validate(&subject, &web.description).unwrap_err();
    assert!(error.contains("function"), "{error}");
}

#[test]
fn catches_wrong_web_field_offset_and_tag() {
    let subject = web_subject();
    let mut web = web_parts(&subject);
    let mut changed = false;
    for own in &mut web.description.types {
        let variants = match own {
            mir2llvm::web::Is::Struct(it) => std::slice::from_mut(it),
            mir2llvm::web::Is::Enum(it) => it.as_mut_slice(),
            _ => continue,
        };
        for variant in variants {
            if let Some(member) = variant.members.first_mut() {
                member.at += 1;
                changed = true;
                break;
            }
            if let Some(tag) = variant.tag.as_mut() {
                *tag += 1;
                changed = true;
                break;
            }
        }
        if changed {
            break;
        }
    }
    assert!(changed, "web description has no field or tag to mutate");
    let error = description::validate(&subject, &web.description).unwrap_err();
    assert!(
        error.contains("offsets") || error.contains("tag"),
        "{error}"
    );
}

#[test]
fn catches_wrong_web_wrapper_call() {
    let subject = web_subject();
    let web = web_parts(&subject);
    let mut wrong = web.module.text.clone();
    let shell = wrong
        .find("define ")
        .and_then(|at| {
            let at = wrong[at..].find("\"web ").map(|offset| at + offset)?;
            wrong[at..].find("call fastcc").map(|offset| at + offset)
        })
        .unwrap();
    wrong.replace_range(shell..shell + "call fastcc".len(), "call");
    let reports = walk_web(&subject, &wrong, &web.description).unwrap();
    assert!(
            reports.iter().any(
                |it| matches!(&it.outcome, Outcome::Failed(why, _) if why.contains("calling convention"))
            ),
            "wrong calling convention was accepted"
        );
}

#[test]
fn checks_both_slice_arms_and_every_call_operand() {
    let (subject, module) = c_module();
    for changed in [
        "ptr inttoptr (i64 8 to ptr), ptr %a0",
        "ptr %a0, ptr inttoptr (i64 4 to ptr)",
        "ptr inttoptr (i64 4 to ptr), ptr %a3",
    ] {
        let wrong = module.replace("ptr inttoptr (i64 4 to ptr), ptr %a0", changed);
        c_fails(&subject, &wrong, "c_abi::nth", "source byte");
    }
    let wrong = module.replace("ptr %a6, i64 8", "ptr %a6, i64 0");
    c_fails(&subject, &wrong, "c_abi::crowded", "source byte");
    let wrong = module.replace(
        "call fastcc void @f2.moved(ptr %result",
        "%wrong = getelementptr i8, ptr %result, i64 8\n  call fastcc void @f2.moved(ptr %wrong",
    );
    c_fails(&subject, &wrong, "c_abi::moved", "another output buffer");
}

#[test]
fn rejects_other_effects_and_a_consistently_wrong_import() {
    let (subject, module) = c_module();
    let wrong = module.replace(
        "call fastcc i32 @f3.nth",
        "call i32 @memcmp(ptr %a0, ptr %a0, i64 1)\n  %other = call fastcc i32 @f3.nth",
    );
    c_fails(
        &subject,
        &wrong,
        "c_abi::nth",
        "unsupported boundary instruction",
    );
    let wrong = module.replace("@c_abi_is_odd(i8 signext", "@c_abi_is_odd(i8 zeroext");
    c_fails_reason(&subject, &wrong, "wrong scalar extension");
    let wrong = module.replace("call i32 @c_abi_first", "call i32 @c_abi_is_odd");
    let error = walk_c(
        &subject.program,
        &wrong,
        subject.interface.as_ref().unwrap(),
        subject.binding.as_ref().unwrap(),
    )
    .unwrap_err();
    assert!(error.contains("declaration of @c_abi_is_odd"), "{error}");
}

#[test]
fn catches_wrong_lent_pointer_and_borrow_length() {
    let subject = Subject::of_crate(
        &root().join("rattle/slab_c"),
        rattle_ir::proof::package(&root().join("rattle/slab_c")).unwrap(),
        mir2llvm::NativeTarget::LinuxX64.into(),
        &[],
    )
    .unwrap();
    let module = subject.translate(&subject.exports).unwrap();
    let mutate = |name: &str, from: &str, to: &str| {
        let at = module.find(&format!("@{name}(")).unwrap();
        let wrong = format!("{}{}", &module[..at], module[at..].replacen(from, to, 1));
        assert_ne!(wrong, module);
        wrong
    };
    let wrong = mutate("slab_Bytes_as_mut", "store ptr %a0,", "store ptr %a1,");
    c_fails(&subject, &wrong, "slab_Bytes_as_mut", "indirect or lent");
    let wrong = mutate(
        "slab_Bytes_eq",
        "icmp ne i64 %v15, 0",
        "icmp ne i64 %v15, 1",
    );
    c_fails(
        &subject,
        &wrong,
        "slab_Bytes_eq",
        "borrow or enum check bypassed",
    );
    // C's room for a chunk that isn't there gets no length, unless there is no room.
    let wrong = mutate("slab_Cache_chunk", ", i64 0, i64 ", ", i64 1, i64 ");
    c_fails(
        &subject,
        &wrong,
        "slab_Cache_chunk",
        "absent borrow in C's room",
    );
    // The room itself has to be aligned, or null, before the call.
    let wrong = mutate("slab_Cache_chunk", "and i64 %v26, 7", "and i64 %v26, 3");
    c_fails(
        &subject,
        &wrong,
        "slab_Cache_chunk",
        "bypassed before the call",
    );
    let wrong = mutate(
        "slab_Cache_chunk",
        "%v35 = icmp eq ptr %a4, null",
        "%v35 = icmp ne ptr %a4, null",
    );
    c_fails(
        &subject,
        &wrong,
        "slab_Cache_chunk",
        "without a check for null",
    );
}

#[test]
fn checks_web_memory_links_and_drop_owner() {
    let subject = web_subject();
    let mut web = web_parts(&subject);
    let desc = &mut web.description;
    description::validate(&subject, desc).unwrap();
    let previous = desc.memories[0].of;
    desc.memories[0].of = (previous + 1) % desc.types.len();
    assert!(description::validate(&subject, desc).is_err());
    desc.memories[0].of = previous;
    let owning = desc
        .layouts
        .iter_mut()
        .find(|layout| layout.drop.is_some())
        .unwrap();
    owning.drop = None;
    assert!(
        description::validate(&subject, desc)
            .unwrap_err()
            .contains("drop")
    );
}

#[test]
fn checks_web_variant_discriminant() {
    let subject = web_subject();
    let mut web = web_parts(&subject);
    let tag = web
        .description
        .types
        .iter_mut()
        .find_map(|kind| match kind {
            mir2llvm::web::Is::Enum(arms) => arms.iter_mut().find_map(|arm| arm.tag.as_mut()),
            _ => None,
        })
        .unwrap();
    *tag += 1;
    assert!(
        description::validate(&subject, &web.description)
            .unwrap_err()
            .contains("tag")
    );
}

fn glue(name: &str) -> (Subject, String) {
    let folder = root().join("rattle").join(name);
    let package = rattle_ir::proof::package(&folder).unwrap();
    let subject = Subject::of_crate(
        &folder,
        package,
        mir2llvm::NativeTarget::LinuxX64.into(),
        &[],
    )
    .unwrap();
    let module = subject.translate(&subject.exports).unwrap();
    (subject, module)
}

/// Changes one thing in the function whose name ends like this.
fn changed(module: &str, name: &str, from: &str, to: &str) -> String {
    let start = module
        .match_indices("\ndefine ")
        .map(|it| it.0)
        .find(|&at| {
            let line = module[at + 1..].lines().next().unwrap_or_default();
            line.contains(&format!("{name}("))
        })
        .unwrap_or_else(|| panic!("no function {name}"));
    let end = start + module[start..].find("\n}").unwrap();
    let own = &module[start..end];
    assert!(own.contains(from), "{name} has no {from}: {own}");
    format!(
        "{}{}{}",
        &module[..start],
        own.replacen(from, to, 1),
        &module[end..]
    )
}

/// The glue of `lent_c` calls C's functions by an address, and C may write an error where a reference leads.
#[test]
fn catches_wrong_c_callbacks() {
    let (subject, module) = glue("lent_c");
    let name = "extern_lent_handed_then_call";
    for (from, to, why) in [
        // Another function, a context and an output that changed places, and a boolean without its extension.
        ("i8 %a0(ptr %a1,", "i8 %a1(ptr %a0,", "boundary"),
        ("(ptr %a1, ptr %a2,", "(ptr %a2, ptr %a1,", "source byte"),
        ("call zeroext i8", "call i8", "signature differs"),
        ("ptr %a4) nounwind", "ptr %a3) nounwind", "source byte"),
        // The tag that C left has to be one that there is.
        ("i32 7, label", "i32 8, label", "enum tag"),
        ("load i32, ptr %a4", "load i32, ptr %a3", "enum tag"),
        // It reads the tag before C writes it.
        (
            "%v1 = call",
            "%early = load i32, ptr %a4, align 4\n  %v1 = call",
            "undefined",
        ),
    ] {
        let wrong = changed(&module, name, from, to);
        c_fails(&subject, &wrong, "lent_handed_then_call", why);
    }
}

/// A callback's attributes are only for `Module::import`. Without a binding's `*` the reader refuses them.
#[test]
fn a_callback_needs_a_binding_that_has_one() {
    let (subject, module) = glue("lent_c");
    // A checked binding can't change, so this is a copy that nobody checked.
    let mut binding = Binding::clone(subject.binding.as_ref().unwrap());
    binding.imports.retain(|_, it| it != llvm::CALLED);
    let interface = subject.interface.as_ref().unwrap();
    let error = walk_c(&subject.program, &module, interface, &binding).unwrap_err();
    // The first call by an address in the module returns nothing, and passes a `bool`.
    assert!(error.contains("unexpected call attribute"), "{error}");
}

#[test]
fn boundary_ranges_wrap_at_the_register_width() {
    let (subject, module) = glue("lent_c");
    let name = "@lent_Vec_Mark_push";
    // The checked bool is 0 or 1. A range starting at 255 must wrap to
    // include those two values, while the exclusive end 1 excludes true.
    let valid = changed(&module, name, "!range !1", "!range !{i8 255, i8 2}");
    synthetic_clean(
        &subject.program,
        subject.interface.as_ref().unwrap(),
        subject.binding.as_ref().unwrap(),
        &valid,
    );
    let wrong = changed(&module, name, "!range !1", "!range !{i8 255, i8 1}");
    c_fails(&subject, &wrong, &name[1..], "`!range`");
}

/// `lent::cases::Mark` is a `u32`, a `bool` and three bytes of padding, in one register of C's.
#[test]
fn only_padding_may_be_undefined() {
    let (subject, module) = glue("lent_c");
    let (made, pushed) = ("@lent_Mark_new", "@lent_Vec_Mark_push");
    for (name, from, to, why) in [
        // The flag is in the padding, or nowhere.
        (made, "ptr %v5, i64 4", "ptr %v5, i64 5", "register part"),
        (
            made,
            "\n  store i8 %v7, ptr %v6, align 1",
            "",
            "register part",
        ),
        (
            made,
            "\n  store i32 %v3, ptr %v5, align 4",
            "",
            "register part",
        ),
        // It comes from the padding, of which nobody said that it is 0 or 1.
        (pushed, "ptr %v4, i64 4", "ptr %v4, i64 5", "`!range`"),
        // No load of nothing.
        (
            pushed,
            "\n  store i64 %a1, ptr %v4, align 8",
            "",
            "undefined",
        ),
    ] {
        let wrong = changed(&module, name, from, to);
        c_fails(&subject, &wrong, &name[1..], why);
    }
}

/// Each branch doubles the ways through a wrapper, which nobody may wait minutes for. It is open, and never passes.
#[test]
fn refuses_a_wrapper_with_too_many_ways() {
    let (subject, module) = c_module();
    let call = "  %v8 = call fastcc i32 @f5.picked(";
    assert!(module.contains(call), "the wrapper changed");
    let mut branches = String::new();
    for n in 1..=13 {
        branches += &format!(
            "  br i1 %v5, label %one{n}, label %other{n}\none{n}:\n  br label %both{n}\n\
             other{n}:\n  br label %both{n}\nboth{n}:\n"
        );
    }
    let wrong = module.replacen(call, &(branches + call), 1);
    let interface = subject.interface.as_ref().unwrap();
    let reports = walk_c(
        &subject.program,
        &wrong,
        interface,
        subject.binding.as_ref().unwrap(),
    )
    .unwrap();
    let mut refused = reports.iter().filter(|it| {
        matches!(&it.outcome, Outcome::Refused(why, _) if why.contains("too many ways through"))
    });
    let one = refused.next().expect("nobody refused it");
    assert!(one.path.contains("c_abi::picked") && refused.next().is_none());
}

/// Exports with fixed-size arrays in public fields and by value, and one with private fields.
fn array_web_subject() -> Subject {
    let folder = root().join("rattle/boundary");
    let exports = [
        "values::scaled",
        "values::impl-Message::new",
        "values::impl-Code::gap",
    ]
    .map(|it| format!("boundary::{it}"));
    let untranslated = ["boundary::aliases::asked".to_string()];
    let package = rattle_ir::proof::package(&folder).unwrap();
    let mut subject = Subject::of_web_crate(&folder, package, &untranslated, &exports).unwrap();
    // Only the wrappers of JavaScript's have a description.
    subject.plain.clear();
    subject
}

#[test]
fn catches_a_wrong_web_array() {
    use mir2llvm::web::Is;
    let subject = array_web_subject();
    let right = web_parts(&subject);
    description::validate(&subject, &right.description).unwrap();
    let named = |name: &str| {
        let all = &right.description.names;
        all.iter().position(|it| it == name).unwrap()
    };
    let (parts, key, code) = (
        named("[u16; 3]"),
        named("[u8; 4]"),
        named("boundary::values::Code"),
    );
    let (short, byte) = (named("u16"), named("u8"));
    let fails = |change: &dyn Fn(&mut Description), reason: &str| {
        let mut web = web_parts(&subject);
        change(&mut web.description);
        let error = description::validate(&subject, &web.description).unwrap_err();
        assert!(error.contains(reason), "{error} instead of {reason}");
    };
    let array = |at: usize, of: usize, len: u64| {
        move |it: &mut Description| it.types[at] = Is::Array(mir2llvm::web::Array { of, len })
    };
    fails(&array(parts, short, 4), "another kind");
    fails(&array(key, byte, 3), "another kind");
    // As many bytes, but of other elements.
    fails(&array(parts, byte, 6), "another kind");
    // Another element of as many, which is one that its own signature has.
    fails(&array(parts, byte, 3), "references");
    fails(&array(key, short, 4), "references");
    fails(&|it| it.layouts[parts].size += 2, "differs from MIR");
    fails(&|it| it.types[parts] = Is::Hidden, "another kind");
    // A type with private fields says nothing of them, and one without any hides nothing.
    assert!(matches!(right.description.types[code], Is::Hidden));
    let empty = |name: &str| mir2llvm::web::Variant {
        name: name.into(),
        members: Vec::new(),
        tag: None,
    };
    fails(
        &|it| it.types[code] = Is::Struct(empty("")),
        "private fields",
    );
    let scale = named("boundary::values::Scale");
    fails(&|it| it.types[scale] = Is::Hidden, "another kind");
}

/// CPython gives `t0_chosen` a slice of objects, and the wrapper looks for null in each before the call.
#[test]
fn catches_a_wrong_scan_of_a_slice() {
    let (subject, module) = glue("waits_py");
    let name = "@waits_py_functions_t0_chosen";
    for (from, to, why) in [
        // It starts after the first element, or has another stride.
        ("store i64 0, ptr", "store i64 1, ptr", "first element"),
        ("= mul i64 %v26, 8", "= mul i64 %v26, 16", "another stride"),
        // It skips each second element, or never goes on.
        ("= add i64 %v26, 1", "= add i64 %v26, 2", "skips an element"),
        ("= add i64 %v26, 1", "= add i64 %v26, 0", "skips an element"),
        // It leaves after the first, or runs past the last.
        (
            "br i1 %v34, label %done23, label %scan23",
            "br i1 %v34, label %scan23, label %done23",
            "before the last element",
        ),
        (
            "%v34 = icmp eq i64 %v33, %a2",
            "%v34 = icmp eq i64 %v33, 7",
            "after the last element",
        ),
        // It takes null as an element, or stops at each that isn't.
        (
            "%v30 = icmp eq ptr %v29, null",
            "%v30 = icmp ne ptr %v29, null",
            "after an invalid element",
        ),
        (
            "%v30 = icmp eq ptr %v29, null",
            "%v30 = icmp ne ptr %v29, null",
            "abort on a valid",
        ),
        // It looks at no element, or at those of a slice that may not be there.
        (
            "br i1 %v25, label %done23, label %scan23",
            "br i1 %v25, label %scan23, label %done23",
            "that C may not have there",
        ),
        (
            "%v25 = icmp eq i64 %a2, 0",
            "%v25 = icmp eq i64 %a2, 1",
            "bypassed before the call",
        ),
        // It loops over C's own address, which may be null.
        (
            "getelementptr i8, ptr %v22, i64 %v27",
            "getelementptr i8, ptr %a1, i64 %v27",
            "none of C's slices",
        ),
    ] {
        let wrong = changed(&module, name, from, to);
        c_fails(&subject, &wrong, "waits_py::functions::t0_chosen", why);
    }
}

#[test]
fn rejects_jni_operations_in_plain_c() {
    let (subject, module) = c_module();
    for (extra, reason) in [
        ("inttoptr i64 8 to ptr", "unsupported boundary cast"),
        ("trunc i64 42 to i32", "unsupported boundary cast"),
        ("trunc i64 0 to i1", "unsupported boundary cast"),
        (
            "getelementptr ptr, ptr %a0, i64 230",
            "unsupported boundary instruction",
        ),
    ] {
        let wrong = changed(
            &module,
            "@c_abi_nth",
            "entry:",
            &format!("entry:\n  %extra = {extra}"),
        );
        c_fails(&subject, &wrong, "c_abi::nth", reason);
    }
}

#[test]
fn checks_jni_dispatch_and_handshake() {
    let (subject, module) = glue("gates_kt");
    for (from, to, reason) in [
        (
            "load ptr, ptr %a0",
            "load ptr, ptr %a1",
            "function table dereference",
        ),
        ("i64 230", "i64 229", "unsupported boundary instruction"),
        (
            "getelementptr ptr",
            "getelementptr i8",
            "untracked or optional pointer",
        ),
        (
            "ptr %a0, ptr %a1) nounwind",
            "ptr %a1, ptr %a0) nounwind",
            "GetDirectBufferAddress argument",
        ),
        (") nounwind", ")", "nounwind JNI pointer call"),
        (
            "ret ptr %v4",
            "ret ptr %a1",
            "GetDirectBufferAddress result",
        ),
    ] {
        let wrong = changed(&module, ".extern_address", from, to);
        c_fails(&subject, &wrong, "jni_raw::extern-address", reason);
    }
    for (name, path, from, to, why) in [
        (
            "_Native_contract",
            "jni::contract",
            "ret i64 %v1",
            "ret i64 0",
            "another value",
        ),
        (
            "_Native_address",
            "jni::address",
            "(ptr %env, ptr %buffer)",
            "(ptr %buffer, ptr %env)",
            "source byte",
        ),
        (
            "_Native_address",
            "jni::address",
            "ret i64 %v2",
            "ret i64 %v1",
            "operand type",
        ),
    ] {
        let wrong = changed(&module, name, from, to);
        c_fails(&subject, &wrong, path, why);
    }
}

#[test]
fn checks_jni_guards_loads_and_writes() {
    let (subject, module) = glue("gates_kt");
    let make = "gates_1lent_1Mark_1new";
    let push = "gates_1Vec_1lent_1Mark_1push";
    let same = "gates_1lent_1same";
    let copy = "gates_1Bytes_1copy";
    let guard = "bypassed before the call";
    for (name, from, to, why) in [
        (
            make,
            "trunc i64 %p3 to i32",
            "trunc i64 %p3 to i16",
            "operand type or width",
        ),
        (make, "or i1 %v2, %v5", "or i1 false, %v5", guard),
        (make, "and i64 %v3, 3", "and i64 %v3, 1", guard),
        (make, "ptr %v1, i64 4", "ptr %v1, i64 5", "output buffer"),
        (
            make,
            "entry:",
            "entry:\n  %ptr = inttoptr i64 %p3 to ptr\n  %bad = load i8, ptr %ptr, align 1",
            "untracked boundary address",
        ),
        (
            "gates_1lent_1either",
            "entry:",
            "entry:\n  %early = trunc i64 %p5 to i1",
            "boolean truncated before",
        ),
        (
            "gates_1lent_1either",
            "icmp ugt i64 %p5, 1",
            "icmp ugt i64 %p5, 257",
            guard,
        ),
        (
            push,
            "and i64 %v24, 3",
            "and i64 %v24, 1",
            "storage used before",
        ),
        (push, "icmp ugt i8 %v31, 1", "icmp ugt i8 %v31, 2", guard),
        (
            push,
            "load i32, ptr %v22",
            "load i32, ptr %v30",
            "source byte",
        ),
        (same, "icmp ne i64 %v17, 0", "icmp ne i64 %v17, 1", guard),
        (same, "and i64 %v28, 7", "and i64 %v28, 3", guard),
        (
            same,
            ", i64 0, i64 %v44",
            ", i64 %v44, i64 %v44",
            "absent borrow",
        ),
        (
            same,
            ", i64 0, i64 %v47",
            ", i64 %v47, i64 %v47",
            "absent borrow",
        ),
        (copy, "icmp ne i64 %p5, 0", "icmp ne i64 %p5, 1", guard),
        (copy, "inttoptr (i64 1 to ptr)", "null", "source byte"),
        (copy, "or i1 %v33, %v36", "or i1 false, %v36", guard),
    ] {
        let wrong = changed(&module, name, from, to);
        c_fails(&subject, &wrong, &name.replace("_1", "_"), why);
    }
}

#[test]
fn checks_jni_slice_elements_and_nested_enum() {
    // Neither a slice of bools nor a nested C enum occurs in the permanent JNI bindings.
    let Package { program, interface } = rattle_fixtures::package(
        "t",
        r#"
        public_type t::Tag {
            repr "u32"
            enum
            variant "A" unit
            variant "B" unit
        }
        public_type t::Pair {
            repr "C"
            field "n" "u32" public
            field "tag" "Tag" public
        }
        public_fn t::f {
            parameter flags "&[bool]"
            parameter pair "Pair" "t::Pair"
            parameter small "i8"
            parameter short "u16"
            result "u32"
        }
    "#,
        "
        type core::slice::RefSlice<t0> { variant(non_null, usize) }
        type t::Tag { variant() variant() tag u32 }
        type t::Pair { term t0 = t::Tag variant(u32, t0) }
        fn t::f(_0: t1, _1: t2, _2: i8, _3: u16) -> u32 {
            term t0 = bool term t1 = core::slice::RefSlice<t0> term t2 = t::Pair
            return 0:u32
        }
    ",
    )
    .unwrap();
    let binding = Binding {
        jni: true,
        exports: [("t::f".into(), "Java_t_f".into())].into(),
        ..Default::default()
    };
    let binding = binding
        .clone()
        .verify_text(&binding.axioms(&interface).unwrap(), &program, &interface)
        .unwrap();
    let request = Request {
        binding: Some(&binding),
        interface: Some(&interface),
        ..Default::default()
    };
    let target = mir2llvm::NativeTarget::LinuxX64.into();
    let module = mir2llvm::translate(
        UnprovedProgram::new(&program).assume_proven_for_testing(),
        &request,
        Subject::options(target, Build::Plain).unwrap(),
    )
    .unwrap()
    .text;
    let check = |text: &str| {
        let reports = walk_c(&program, text, &interface, &binding).unwrap();
        crate::verdict::settle(&[reports], 20, None)
            .unwrap()
            .0
            .remove(0)
    };
    let own = check(&module);
    assert!(own.iter().all(|v| v.findings.is_empty()), "{own:?}");
    for (from, to, why) in [
        ("icmp ugt i8", "icmp eq i8", "after an invalid element"),
        (
            "i32 1, label %is",
            "i32 2, label %is",
            "bypassed before the call",
        ),
    ] {
        let wrong = changed(&module, "Java_t_f", from, to);
        assert!(
            check(&wrong)
                .iter()
                .any(|v| v.name == "Java_t_f" && v.findings.iter().any(|f| f.why.contains(why))),
            "{why}: {wrong}"
        );
    }
}
