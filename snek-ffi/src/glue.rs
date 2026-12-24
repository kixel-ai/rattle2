//! The Rust side of an [`Abi`]: each C function, which makes the call that [`crate::call`] writes, of what C passes and into what
//! C gets. Nothing here is proven: tests check it.

use crate::abi::{Abi, Own, Sig, Ty};
use crate::call::{Rust, ident, local};
use crate::ir::{Arg, Closure, Field, Function, Mutability, Type, Variant};
use crate::name::{escape, member, parameter};
use rattle_ir::plant;

/// The glue of a library whose header has the hash `contract`: a module to include in a crate that depends on each of the
/// API's crates by its own name, and on `snek-std`.
pub fn glue(abi: &Abi, contract: u64) -> String {
    let mut writer = Writer {
        abi,
        rust: Rust { api: abi.api },
        out: String::new(),
    };
    writer.write(contract);
    let Writer { out, .. } = writer;
    format!(
        "// Written by `snek ffi`: the C functions of {}. Do not edit. Only tests check it.\n\
         #[allow(clippy::all, dead_code, non_camel_case_types, non_snake_case, unused_braces, unused_mut, unused_parens, \
         unused_unsafe, unused_variables, mismatched_lifetime_syntaxes)]\n\
         #[expect(clippy::undocumented_unsafe_blocks, reason = \"the header has the contract of each C function\")]\n\
         pub mod {}_c {{\nuse ::snek_std as rt;\nuse ::std::ffi::c_void;\n\n{out}}}\n",
        abi.api.crates.join(", "),
        abi.prefix,
    )
}

/// How a plain value crosses.
const PLAIN: &str = r#"/// A plain value, and the C struct or number that it crosses as.
pub trait Plain: Sized {
	type C: Copy;
	fn lower(&self) -> Self::C;
	/// # Safety
	/// It is as `lower` or the header's rules make one.
	unsafe fn lift(c: Self::C, w: &str) -> Self;
}

macro_rules! numbers {
	($($ty:ty)*) => {$(
		impl Plain for $ty {
			type C = $ty;
			#[inline(always)]
			fn lower(&self) -> $ty { *self }
			#[inline(always)]
			unsafe fn lift(c: $ty, _: &str) -> $ty { c }
		}
	)*};
}
numbers!(() bool u8 u16 u32 u64 usize i8 i16 i32 i64 isize f32 f64);

impl Plain for u128 {
	type C = rt::U128;
	fn lower(&self) -> rt::U128 { rt::U128::lower(*self) }
	unsafe fn lift(c: rt::U128, _: &str) -> u128 { c.lift() }
}

impl Plain for i128 {
	type C = rt::U128;
	fn lower(&self) -> rt::U128 { rt::U128::lower(*self as u128) }
	unsafe fn lift(c: rt::U128, _: &str) -> i128 { c.lift() as i128 }
}

pub type C<T> = <T as Plain>::C;
"#;

struct Writer<'a> {
    abi: &'a Abi<'a>,
    rust: Rust<'a>,
    out: String,
}

impl Writer<'_> {
    fn line(&mut self, line: impl AsRef<str>) {
        self.out.push_str(line.as_ref());
        self.out.push('\n');
    }

    fn write(&mut self, contract: u64) {
        let abi = self.abi;
        let library = &abi.prefix;
        let release = plant!("rt::release(node, epoch, is_mut, ticket)", "held-forever" => "let _ = (node, epoch, is_mut, ticket);");
        self.line(format!(
            r#"#[unsafe(no_mangle)]
pub extern "C" fn {library}_contract() -> u64 {{
	0x{contract:016x}
}}

#[unsafe(no_mangle)]
pub extern "C" fn {library}_status_message(status: i32) -> *const ::std::ffi::c_char {{
	rt::Status::text(status).as_ptr()
}}

#[unsafe(no_mangle)]
pub extern "C" fn {library}_status_holder() -> *const ::std::ffi::c_char {{
	rt::status_holder_ptr()
}}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn {library}_hold(node: *const c_void, epoch: u64, is_mut: bool, status: *mut i32) -> usize {{
	const AT: &str = "{library}_hold";
	unsafe {{ rt::hold(node, epoch, is_mut, AT).unwrap_or_else(|it| rt::failed(status, it, AT)) }}
}}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn {library}_release(node: *const c_void, epoch: u64, is_mut: bool, ticket: usize) {{
	unsafe {{ {release} }}
}}

{PLAIN}"#
        ));
        for (name, ty) in &abi.structs {
            self.unnamed(name, ty);
        }
        for i in 0..abi.api.records.len() {
            self.record(i);
        }
        for i in 0..abi.api.enums.len() {
            self.enumeration(i);
        }
        for i in 0..abi.api.objects.len() {
            for (own, sig) in abi.own(i) {
                self.own(i, own, &sig);
            }
        }
        for (owner, function) in abi.api.all() {
            self.function(function, owner.as_ref());
        }
    }

    // ---- Plain values

    /// A C struct, and how a value of `ty` becomes one and is made of one. `lift` may use `c`, and `lower` `self`.
    fn structure(&mut self, name: &str, ty: &str, fields: &str, lower: &str, lift: &str) {
        self.line(format!(
            "#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {name} {{ {fields} }}\n\n\
             impl Plain for {ty} {{\n\ttype C = {name};\n\tfn lower(&self) -> {name} {{ {lower} }}\n\t\
             unsafe fn lift(c: {name}, w: &str) -> Self {{ unsafe {{ {lift} }} }}\n}}\n"
        ));
    }

    /// The fields of a C struct, with what makes each of a place, and the Rust value of each.
    fn fields(&self, fields: &[(String, &Type)], place: &dyn Fn(usize) -> String) -> [String; 2] {
        // C has no field for a `()`.
        let some = fields.iter().enumerate().filter(|it| *it.1.1 != Type::Unit);
        let (mut declared, mut lowered) = (String::new(), String::new());
        for (n, (name, ty)) in some {
            declared += &format!("pub {name}: C<{}>, ", self.rust.ty(ty));
            lowered += &format!("{name}: {}.lower(), ", place(n));
        }
        [declared, lowered]
    }

    fn lift(&self, ty: &Type, place: &str) -> String {
        match ty {
            Type::Unit => "()".into(),
            ty => format!("<{} as Plain>::lift({place}, w)", self.rust.ty(ty)),
        }
    }

    fn unnamed(&mut self, name: &str, ty: &Type) {
        let own = self.rust.ty(ty);
        match ty {
            Type::Option(it) => {
                let value = vec![("value".to_string(), &**it)];
                let [declared, lowered] = self.fields(&value, &|_| "it".into());
                let lifted = self.lift(it, "c.value");
                let zero = "unsafe { ::std::mem::zeroed() }";
                self.structure(
                    name,
                    &own,
                    &format!("pub some: bool, {declared}"),
                    &format!("match self {{ Some(it) => {name} {{ some: true, {lowered} }}, None => {zero} }}"),
                    &format!("if c.some {{ Some({lifted}) }} else {{ None }}"),
                );
            }
            Type::Result(ok, err) => {
                let [value, given] = self.fields(&[("value".into(), ok)], &|_| "it".into());
                let [error, failed] = self.fields(&[("error".into(), err)], &|_| "it".into());
                let zero = "..unsafe { ::std::mem::zeroed() }";
                let lifted = [self.lift(ok, "c.value"), self.lift(err, "c.error")];
                self.structure(
                    name,
                    &own,
                    &format!("pub ok: bool, {value}{error}"),
                    &format!(
                        "match self {{ Ok(it) => {name} {{ ok: true, {given} {zero} }}, Err(it) => {name} {{ ok: false, {failed} {zero} }} }}"
                    ),
                    &format!("if c.ok {{ Ok({}) }} else {{ Err({}) }}", lifted[0], lifted[1]),
                );
            }
            Type::Tuple(all) => {
                let fields: Vec<(String, &Type)> = (all.iter().enumerate())
                    .map(|(n, it)| (format!("_{n}"), it))
                    .collect();
                let [declared, lowered] = self.fields(&fields, &|n| format!("self.{n}"));
                let lifted: String = (fields.iter())
                    .map(|(name, ty)| self.lift(ty, &format!("c.{name}")) + ", ")
                    .collect();
                let lowered = format!("{name} {{ {lowered} }}");
                self.structure(name, &own, &declared, &lowered, &format!("({lifted})"));
            }
            Type::Array(n, it) => {
                let item = self.rust.ty(it);
                self.structure(
                    name,
                    &own,
                    &format!("pub items: [C<{item}>; {n}],"),
                    &format!("{name} {{ items: ::std::array::from_fn(|n| self[n].lower()) }}"),
                    &format!("c.items.map(|it| {})", self.lift(it, "it")),
                );
            }
            _ => {}
        }
    }

    fn record(&mut self, i: usize) {
        let record = &self.abi.api.records[i];
        let name = self.abi.record(i);
        let own = self.rust.ty(&Type::Record(i));
        let Some(opaque) = record.opaque else {
            let fields: Vec<(String, &Type)> = self.named(&record.fields);
            let [declared, lowered] = self.fields(&fields, &|n| {
                format!("self.{}", ident(&record.fields[n].name))
            });
            let lifted = self.lifted(&record.fields, "c");
            let lowered = format!("{name} {{ {lowered} }}");
            self.structure(
                &name,
                &own,
                &declared,
                &lowered,
                &format!("{own} {{ {lifted} }}"),
            );
            return;
        };
        let unit = format!("u{}", 8 * opaque.unit());
        let units = opaque.units();
        // Some of its bytes may be padding, or be there only on another target.
        self.structure(
            &name,
            &own,
            &format!("pub opaque: [::std::mem::MaybeUninit<{unit}>; {units}],"),
            &format!(
                "let mut c = {name} {{ opaque: [::std::mem::MaybeUninit::uninit(); {units}] }}; \
                 unsafe {{ (&raw mut c.opaque).cast::<Self>().write_unaligned(*self) }}; c"
            ),
            "(&raw const c.opaque).cast::<Self>().read_unaligned()",
        );
        self.line(format!(
            "const _: () = assert!(size_of::<{own}>() <= size_of::<{name}>(), \"{name} has no room for its value\");\n"
        ));
    }

    fn named<'a>(&self, fields: &'a [Field]) -> Vec<(String, &'a Type)> {
        fields.iter().map(|it| (escape(&it.name), &it.ty)).collect()
    }

    /// The fields of a Rust value, each of the C struct at `place`.
    fn lifted(&self, fields: &[Field], place: &str) -> String {
        let field = |it: &Field| {
            let value = self.lift(&it.ty, &format!("{place}.{}", escape(&it.name)));
            format!("{}: {value}, ", ident(&it.name))
        };
        fields.iter().map(field).collect()
    }

    fn enumeration(&mut self, i: usize) {
        let it = &self.abi.api.enums[i];
        // Rust gives the place of a variant itself.
        if it.of.is_some() {
            return;
        }
        let name = self.abi.enumeration(i);
        let own = self.rust.ty(&Type::Enum(i));
        let number = |it: &Variant| {
            let own = it.discriminant;
            plant!(own, "swapped-variants" => own ^ 1)
        };
        let wrong = "n => rt::fail(w, &::std::format!(\"{n} is no variant\"))";
        if it.is_bare() {
            let arms =
                |arm: &dyn Fn(&Variant) -> String| it.variants.iter().map(arm).collect::<String>();
            let lower = arms(&|it| format!("{own}::{} => {}, ", ident(&it.name), it.discriminant));
            let lift = arms(&|it| format!("{} => {own}::{}, ", number(it), ident(&it.name)));
            self.line(format!(
                "impl Plain for {own} {{\n\ttype C = i32;\n\tfn lower(&self) -> i32 {{ match self {{ {lower}}} }}\n\t\
                 unsafe fn lift(c: i32, w: &str) -> Self {{ match c {{ {lift}{wrong} }} }}\n}}\n"
            ));
            return;
        }
        let (mut members, mut lower, mut lift) = (String::new(), String::new(), String::new());
        for (n, it) in it.variants.iter().enumerate() {
            let variant = format!("{own}::{}", ident(&it.name));
            if it.fields.is_empty() {
                lower += &format!(
                    "{variant} => {name} {{ tag: {n}, value: unsafe {{ ::std::mem::zeroed() }} }}, "
                );
                lift += &format!("{n} => {variant}, ");
                continue;
            }
            let (payload, member) = (self.abi.payload(i, &it.name), member(&it.name));
            members += &format!("pub {member}: {payload}, ");
            let [declared, lowered] = self.fields(&self.named(&it.fields), &|n| format!("f{n}"));
            let bound: String = (it.fields.iter().enumerate())
                .map(|(n, it)| format!("{}: f{n}, ", ident(&it.name)))
                .collect();
            let lifted = self.lifted(&it.fields, &format!("c.value.{member}"));
            lower += &format!(
                "{variant} {{ {bound} }} => {name} {{ tag: {n}, value: {name}_value {{ {member}: {payload} {{ {lowered} }} }} }}, "
            );
            lift += &format!("{n} => {variant} {{ {lifted} }}, ");
            self.line(format!(
                "#[repr(C)]\n#[derive(Clone, Copy)]\npub struct {payload} {{ {declared} }}\n"
            ));
        }
        self.line(format!(
            "#[repr(C)]\n#[derive(Clone, Copy)]\npub union {name}_value {{ {members} }}\n"
        ));
        self.structure(
            &name,
            &own,
            &format!("pub tag: i32, pub value: {name}_value,"),
            &format!("match self {{ {lower} }}"),
            &format!("match c.tag {{ {lift} {wrong} }}"),
        );
    }

    // ---- Functions

    /// The Rust of a C type.
    fn rs(&self, ty: &Ty) -> String {
        match ty {
            Ty::Void => "()".into(),
            Ty::Bool => "bool".into(),
            Ty::Int(int) => int.rust().into(),
            Ty::F32 => "f32".into(),
            Ty::F64 => "f64".into(),
            Ty::U128 => "rt::U128".into(),
            Ty::Struct(name) => name.clone(),
            Ty::Enum(_) | Ty::Status => "i32".into(),
            Ty::Handle { .. } => "*const c_void".into(),
            Ty::Ref(_) | Ty::Mut(_) => "rt::Ref".into(),
            Ty::Out(it) | Ty::InOut(it) => format!("*mut {}", self.rs(it)),
            Ty::In(it) => format!("*const {}", self.rs(it)),
            Ty::Text => "*const u8".into(),
            Ty::Data => "*mut c_void".into(),
            Ty::Fn(params, ret) => {
                let params: Vec<String> = (["*mut c_void".to_string()].into_iter())
                    .chain(params.iter().map(|it| self.rs(it)))
                    .collect();
                format!(
                    "unsafe extern \"C\" fn({}) -> {}",
                    params.join(", "),
                    self.rs(ret)
                )
            }
        }
    }

    /// A C function. Its body may use `?` on a check if it takes a `status`.
    fn export(&mut self, sig: &Sig, body: &str) {
        let params: Vec<String> = (sig.params.iter())
            .map(|(name, ty)| format!("{}: {}", raw(name), self.rs(ty)))
            .collect();
        let ret = self.rs(&sig.ret);
        let body = match sig.has_status() {
            true => format!(
                "let checked = (|| -> ::std::result::Result<{ret}, rt::Status> {{ unsafe {{\n\t\t{body}\n\t}} }})();\n\t\
                 match checked {{\n\t\tOk(it) => it,\n\t\tErr(it) => unsafe {{ rt::failed(status, it, AT) }},\n\t}}"
            ),
            false => format!("unsafe {{\n\t\t{body}\n\t}}"),
        };
        let name = &sig.name;
        self.line(format!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {name}({}) -> {ret} {{\n\tconst AT: &str = \"{name}\";\n\t{body}\n}}\n",
            params.join(", ")
        ));
    }

    fn own(&mut self, i: usize, own: Own, sig: &Sig) {
        let holder = self.rust.holder(i);
        let body = match own {
            Own::Free => plant!(
                format!("{holder}::free(this)"),
                "freed-twice" => format!("{holder}::free(this); {holder}::free(this)"),
                "never-freed" => "()".to_string(),
            ),
            Own::AsRef if self.abi.api.objects[i].form.is_sliced() => {
                format!("{holder}::lend(this, AT, |it| ::std::convert::AsRef::as_ref(it))")
            }
            Own::AsMut => format!(
                "let mut own = {holder}::borrow_mut(this, AT)?;\n\t\t\
                 let items: *mut [u8] = &mut own[..];\n\t\tOk(rt::Ref::slice_mut(items, own.lends_mut()))"
            ),
            Own::ViewText => {
                "match rt::Ref::view(ptr, len) { Some(it) => { *out = it; true } None => false }"
                    .into()
            }
            // C makes these itself.
            Own::AsRef | Own::View | Own::ViewMut => return,
        };
        self.export(sig, &body);
    }

    fn function(&mut self, function: &Function, owner: Option<&Type>) {
        let sig = self.abi.sig(function, owner);
        let pass = |arg: Arg| self.argument(function, owner, arg);
        let call = self.rust.call(function, owner, &sig.name, &pass);
        let mut lines = vec![call.before()];
        // What the call left in a plain value goes back to the caller.
        let own = (function.receiver)
            .zip(owner)
            .map(|(it, owner)| (Arg::Receiver, it.of(self.abi.api, owner)));
        let params = function.params.iter().enumerate();
        for (arg, ty) in own
            .into_iter()
            .chain(params.map(|(n, it)| (Arg::Param(n), it.ty.clone())))
        {
            if matches!(&ty, Type::Ref(Mutability::Mut, it) if it.is_plain()) {
                lines.push(format!(
                    "*{} = {}.lower();",
                    self.place(function, arg),
                    local(arg)
                ));
            }
        }
        let given = |n: usize, ty: &Type, value: &str| {
            if ty.some().is_ref() {
                return self.rust.borrow(&call, n, ty, value);
            }
            match ty.some() {
                Type::Object(_) => self.rust.own(function, ty, value),
                Type::Unit => "()".into(),
                // One that Rust names no type for.
                Type::Enum(i) if self.abi.api.enums[*i].of.is_some() => value.into(),
                it if it.is_plain() => format!("{value}.lower()"),
                _ => format!("(*{value}).lower()"),
            }
        };
        let write = |n: usize, name: &str, ty: &Type, value: &str| match ty {
            Type::Unit => String::new(),
            ty => format!("*{name} = {}; ", given(n, ty, value)),
        };
        let oks = function.oks();
        let names: Vec<String> = (0..oks.len()).map(|n| format!("r{n}")).collect();
        let writes: String = (oks.iter().enumerate())
            .map(|(n, ty)| write(n, &Abi::out(function, n), ty, &format!("r{n}")))
            .collect();
        let is_whole =
            oks.len() == 1 && !matches!(&function.ok, Type::Tuple(_) if !function.ok.is_plain());
        let pattern = match is_whole && !function.is_group() {
            true => "r0".to_string(),
            false => format!("({},)", names.join(", ")),
        };
        let result = match (&function.err, function.is_group()) {
            (Some(err), _) => {
                let fail = write(oks.len(), "err", err, "it");
                format!(
                    "match given {{ Ok({pattern}) => {{ {writes}true }} Err(it) => {{ {fail}false }} }}"
                )
            }
            (None, true) => {
                format!("match given {{ Some({pattern}) => {{ {writes}true }} None => false }}")
            }
            (None, false) if sig.ret == Ty::Void => format!("let {pattern} = given; {writes}"),
            (None, false) => given(0, &oks[0], "given"),
        };
        lines.push(match sig.has_status() {
            true => format!("Ok({{ {result} }})"),
            false => result,
        });
        self.export(&sig, &lines.join("\n\t\t"));
    }

    /// The name of an argument.
    fn place(&self, function: &Function, arg: Arg) -> String {
        match arg {
            Arg::Param(n) => raw(&parameter(&function.params[n].name)),
            _ => "this".into(),
        }
    }

    /// What C passes for an argument, as the call takes it.
    fn argument(&self, function: &Function, owner: Option<&Type>, arg: Arg) -> String {
        let name = self.place(function, arg);
        let ty = match (arg, function.receiver, owner) {
            (Arg::Param(n), ..) => function.params[n].ty.clone(),
            (_, Some(receiver), Some(owner)) => receiver.of(self.abi.api, owner),
            _ => return name,
        };
        let lift =
            |ty: &Type, place: &str| format!("<{} as Plain>::lift({place}, AT)", self.rust.ty(ty));
        match (&ty, ty.base()) {
            (_, Type::Closure(it)) => {
                let Arg::Param(n) = arg else { return name };
                self.closure(it, &name, &raw(&Abi::data(&function.params[n])))
            }
            (Type::Ref(Mutability::Mut, _), it) if it.is_plain() => lift(it, &format!("*{name}")),
            (_, it) if it.is_plain() => lift(it, &name),
            _ => name,
        }
    }

    /// The Rust closure that calls a function of C's.
    fn closure(&self, closure: &Closure, function: &str, data: &str) -> String {
        let names: Vec<String> = (0..closure.params.len()).map(|n| format!("p{n}")).collect();
        let mut passed = vec!["data.get()".to_string()];
        for (name, ty) in names.iter().zip(&closure.params) {
            passed.push(match ty.some() {
                it @ Type::Object(i) if it == ty => {
                    format!("{}::new({name})", self.rust.holder(*i))
                }
                Type::Object(i) => format!(
                    "match {name} {{ Some(it) => {}::new(it), None => ::std::ptr::null() }}",
                    self.rust.holder(*i)
                ),
                _ => format!("{name}.lower()"),
            });
        }
        let take = |ty: &Type, value: &str| match ty.some() {
            Type::Unit => "()".into(),
            it @ Type::Object(i) => {
                let take = format!("{}::into_value({value}, AT)", self.rust.holder(*i));
                match it == ty {
                    true => take,
                    false => format!("if {value}.is_null() {{ None }} else {{ Some({take}) }}"),
                }
            }
            it => format!("<{} as Plain>::lift({value}, AT)", self.rust.ty(it)),
        };
        let body = match &closure.err {
            None => {
                let passed = passed.join(", ");
                format!(
                    "let given = unsafe {{ {function}({passed}) }}; unsafe {{ {} }}",
                    take(&closure.ok, "given")
                )
            }
            Some(err) => {
                let mut outs = String::new();
                for (name, ty) in [("ok", &closure.ok), ("err", err)] {
                    if *ty != Type::Unit {
                        let c = self.rs(&self.abi.ty(ty));
                        outs +=
                            &format!("let mut {name} = ::std::mem::MaybeUninit::<{c}>::zeroed(); ");
                        passed.push(format!("{name}.as_mut_ptr()"));
                    }
                }
                let passed = passed.join(", ");
                let (ok, err) = (
                    take(&closure.ok, "ok.assume_init()"),
                    take(err, "err.assume_init()"),
                );
                format!(
                    "{outs}let given = unsafe {{ {function}({passed}) }}; unsafe {{ if given {{ Ok({ok}) }} else {{ Err({err}) }} }}"
                )
            }
        };
        let types: Vec<String> = (names.iter().zip(&closure.params))
            .map(|(name, ty)| format!("{name}: {}", self.rust.ty(ty)))
            .collect();
        let mutable = if closure.is_mut { "mut " } else { "" };
        format!(
            "&{mutable}{{ let data = rt::Data::new({data}); move |{}| {{ {body} }} }}",
            types.join(", ")
        )
    }
}

/// The Rust name of a C parameter.
fn raw(name: &str) -> String {
    match name {
        "self" => "this".into(),
        name => ident(name),
    }
}
