use super::*;
use crate::module::Outcome;

fn root() -> std::path::PathBuf {
    Path::new("..").to_path_buf()
}

fn c_module() -> (Subject, String) {
    let subject = Subject::of_crate(
        &root().join("rattle/c_abi_models"),
        rattle_ir::proof::package(&root().join("rattle/c_abi_models")).unwrap(),
        Target::LinuxX64,
        &[],
    )
    .unwrap();
    let module = subject.translate(&subject.exports).unwrap();
    (subject, module)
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
        "{path} did not fail for {reason}"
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

fn web_parts(subject: &Subject) -> mir2llvm::web::Web {
    let source = subject.web.as_ref().unwrap();
    let options = Options {
        target: Target::Wasm32,
        facts: Facts::default(),
        ..Options::default()
    };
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
        Target::LinuxX64,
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
    let wrong = mutate("slab_Bytes_eq", "icmp ne i64 %v3, 0", "icmp ne i64 %v3, 1");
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
    let wrong = mutate(
        "slab_Cache_chunk",
        "icmp eq ptr %a4, null",
        "icmp ne ptr %a4, null",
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
    let subject = Subject::of_crate(&folder, package, Target::LinuxX64, &[]).unwrap();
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
        ("i1 %a0(ptr %a1,", "i1 %a1(ptr %a0,", "boundary"),
        ("(ptr %a1, ptr %a2,", "(ptr %a2, ptr %a1,", "source byte"),
        ("call zeroext i1", "call i1", "signature differs"),
        ("ptr %a4) nounwind", "ptr %a3) nounwind", "source byte"),
        // The tag that C left has to be one that there is.
        ("i32 7, label", "i32 8, label", "enum tag"),
        ("load i32, ptr %a4", "load i32, ptr %a3", "boundary"),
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

/// `lent::cases::Mark` is a `u32`, a `bool` and three bytes of padding, in one register of C's.
#[test]
fn only_padding_may_be_undefined() {
    let (subject, module) = glue("lent_c");
    let (made, pushed) = ("@lent_Mark_new", "@lent_Vec_Mark_push");
    for (name, from, to, why) in [
        // The flag is in the padding, or nowhere.
        (made, "ptr %v4, i64 4", "ptr %v4, i64 5", "register part"),
        (
            made,
            "\n  store i8 %v6, ptr %v5, align 1",
            "",
            "register part",
        ),
        (
            made,
            "\n  store i32 %v2, ptr %v4, align 4",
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
