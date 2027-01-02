//! The types that cross, each as Rattle and as C has it, and what makes one of the other.

use super::*;

impl Writer<'_> {
    /// Rattle's own type.
    pub(super) fn own(&self, ty: &Type) -> Result<String> {
        let api = self.abi.api;
        Ok(match ty {
            Type::Unit => "()".into(),
            Type::Bool => "bool".into(),
            Type::Int(int) => int.rust().into(),
            Type::U128 => "u128".into(),
            Type::I128 => "i128".into(),
            // C's may be NaN. A crate with one that never is has another type, which Rattle refuses then.
            Type::F32 | Type::MaybeNanF32 => "std::num::MaybeNan<f32>".into(),
            Type::F64 | Type::MaybeNanF64 => "std::num::MaybeNan<f64>".into(),
            Type::Array(n, it) => format!("[{}; {n}]", self.own(it)?),
            Type::Option(it) => format!("Option<{}>", self.own(it)?),
            Type::Result(ok, err) => format!("Result<{}, {}>", self.own(ok)?, self.own(err)?),
            Type::Tuple(all) => self.tuple(all)?,
            Type::Ref(Mutability::Not, it) => format!("&{}", self.own(it)?),
            Type::Ref(Mutability::Mut, it) => format!("&mut {}", self.own(it)?),
            Type::Enum(i) if api.enums[*i].is_kind => "i32".into(),
            Type::Record(_) | Type::Enum(_) => self.path(ty)?,
            Type::Closure(_) => return Err("it takes a callback".into()),
            Type::Slice(i) => match &api.objects[*i].form {
                Form::List(it) => format!("[{}]", self.own(it)?),
                _ => "str".into(),
            },
            Type::Object(i) => match &api.objects[*i].form {
                _ if api.objects[*i].lifetimes > 0 => {
                    return Err(format!(
                        "{} borrows from another value",
                        api.objects[*i].path.join("::")
                    ));
                }
                Form::String => "std::string::String".into(),
                Form::List(it) => format!("std::vec::Vec<{}>", self.own(it)?),
                Form::Array(n, it) => format!("[{}; {n}]", self.own(it)?),
                Form::Tuple(all) => self.tuple(all)?,
                _ => self.path(ty)?,
            },
        })
    }

    pub(super) fn tuple(&self, all: &[Type]) -> Result<String> {
        let all: Result<Vec<String>> = all.iter().map(|it| Ok(self.own(it)? + ", ")).collect();
        Ok(format!("({})", all?.concat()))
    }

    /// Where the crate has a type that it has a name for.
    pub(super) fn path(&self, ty: &Type) -> Result<String> {
        self.public(&self.source(ty)?)
    }

    /// Where the source of a type is, which is its name in MIR.
    pub(super) fn source(&self, ty: &Type) -> Result<String> {
        let path = self.abi.api.path(ty).cloned().unwrap_or_default();
        let found = self.sources.types.get(&path);
        found
            .cloned()
            .ok_or(format!("no source has the type {}", path.join("::")))
    }

    /// How this crate names what a source has at this path.
    pub(super) fn public(&self, path: &str) -> Result<String> {
        if self.names.is_outside(path) {
            return Err(format!(
                "{path} is of an `[external]` crate whose cached source wasn't loaded; run `snek fetch --sources`"
            ));
        }
        let found = self.names.public(path);
        let found = found.ok_or(format!(
            "no crate exports {path}, which others can't name then"
        ))?;
        let name = found.split("::").next().unwrap_or_default().to_string();
        self.crates.borrow_mut().insert(name);
        Ok(found)
    }

    /// What a handle of an object has.
    pub(super) fn held(&self, i: usize) -> Result<String> {
        let object = &self.abi.api.objects[i];
        if object.lifetimes > 0 {
            if !object.sync {
                let path = object.path.join("::");
                return Err(format!(
                    "{path} borrows from another value, and isn't `Sync`"
                ));
            }
            return Ok(format!(
                "Kept<{}, {}_rest>",
                self.item(i)?,
                self.abi.object(i)
            ));
        }
        let own = self.own(&Type::Object(i))?;
        Ok(match self.abi.api.objects[i].sync {
            true => own,
            false => format!("Exclusive<{own}>"),
        })
    }

    /// The type that C passes.
    pub(super) fn c(&self, ty: &Ty) -> Result<String> {
        Ok(match ty {
            Ty::Void => "()".into(),
            Ty::Bool => "bool".into(),
            Ty::Int(int) => int.rust().into(),
            Ty::F32 => "std::num::MaybeNan<f32>".into(),
            Ty::F64 => "std::num::MaybeNan<f64>".into(),
            Ty::U128 => "snek_u128".into(),
            Ty::Struct(name) | Ty::Enum(name) => name.clone(),
            Ty::Status => "i32".into(),
            Ty::Handle { object, .. } => self.abi.object(*object),
            Ty::Ref(i) => join(&self.abi.object(*i), "ref"),
            Ty::Mut(i) => join(&self.abi.object(*i), "mut"),
            Ty::Fn(..) | Ty::Data => return Err("it takes a callback".into()),
            Ty::Out(it) | Ty::InOut(it) => format!("&mut {}", self.c(it)?),
            Ty::In(it) => format!("&[{}]", self.c(it)?),
            Ty::Text => "&'static [u8]".into(),
        })
    }

    /// The crate's own type, where C has only its bytes.
    pub(super) fn opaque(&self, ty: &Type) -> Option<Result<String>> {
        match ty {
            Type::Record(i) if self.abi.api.records[*i].opaque.is_some() => Some(self.path(ty)),
            _ => None,
        }
    }

    /// The type that C passes for a value of the API's.
    pub(super) fn passed(&self, ty: &Type) -> Result<String> {
        match self.opaque(ty) {
            Some(it) => it,
            None => self.c(&self.abi.ty(ty)),
        }
    }

    pub(super) fn named(&self, name: &str) -> Option<Type> {
        let api = self.abi.api;
        let records = (0..api.records.len()).map(Type::Record);
        let enums = (0..api.enums.len()).map(Type::Enum);
        let mut all = records.chain(enums);
        let found = all.find(|it| match it {
            Type::Record(i) => self.abi.record(*i) == name,
            Type::Enum(i) => self.abi.enumeration(*i) == name,
            _ => false,
        });
        found.or_else(|| self.abi.structs.get(name).cloned())
    }

    /// The type of a C parameter.
    pub(super) fn parameter(&self, ty: &Ty) -> Result<String> {
        Ok(match ty {
            Ty::Struct(name) | Ty::Enum(name) => match self.named(name) {
                Some(it) => self.passed(&it)?,
                None => name.clone(),
            },
            Ty::Handle { object, .. } => format!("Option<&{}>", self.abi.object(*object)),
            Ty::Ref(i) if !self.abi.api.objects[*i].form.is_sliced() => {
                format!("&mut {}", self.c(ty)?)
            }
            Ty::Out(it) => format!(
                "&mut Slot<{}>",
                match &**it {
                    // Null is none, and room for one that is never none has the same bytes.
                    Ty::Handle { object, .. } => format!("Option<{}>", self.abi.object(*object)),
                    it => self.parameter(it)?.replace("&mut ", ""),
                }
            ),
            Ty::InOut(it) => format!("&mut {}", self.parameter(it)?),
            _ => self.c(ty)?,
        })
    }

    /// The type of what a function gives.
    pub(super) fn result(&self, ty: &Ty) -> Result<String> {
        Ok(match ty {
            Ty::Struct(_) => self.parameter(ty)?,
            Ty::Handle { object, .. } => format!("Option<{}>", self.abi.object(*object)),
            _ => self.c(ty)?,
        })
    }

    /// Whether C's type is Rattle's own.
    pub(super) fn is_same(&self, ty: &Type) -> bool {
        matches!(
            ty,
            Type::Bool
                | Type::Int(_)
                | Type::F32
                | Type::F64
                | Type::MaybeNanF32
                | Type::MaybeNanF64
        ) || self.opaque(ty).is_some()
    }

    /// C's value of a Rattle one.
    pub(super) fn lower(&self, ty: &Type, value: &str) -> String {
        match ty {
            // Only a `match` of our own makes one.
            Type::Enum(i) if self.abi.api.enums[*i].is_kind => value.into(),
            _ if self.is_same(ty) => value.into(),
            Type::U128 => format!("lower_u128({value})"),
            Type::I128 => format!("lower_i128({value})"),
            _ => format!("lower_{}({value})", self.key(ty)),
        }
    }

    pub(super) fn lift(&self, ty: &Type, value: &str) -> String {
        match ty {
            _ if self.is_same(ty) => value.into(),
            Type::U128 => format!("lift_u128({value})"),
            Type::I128 => format!("lift_i128({value})"),
            _ => format!("lift_{}({value})", self.key(ty)),
        }
    }

    pub(super) fn key(&self, ty: &Type) -> String {
        match self.abi.ty(ty) {
            Ty::Struct(name) | Ty::Enum(name) => name,
            _ => "unit".into(),
        }
    }

    /// A value to give where there is none, unless it has one inside that only its crate can make.
    pub(super) fn zero(&self, ty: &Type) -> Option<String> {
        let api = self.abi.api;
        let fields = |all: &[Field]| -> Option<String> {
            let all = all.iter().filter(|it| it.ty != Type::Unit);
            let all: Option<Vec<String>> = all
                .map(|it| {
                    Some(format!(
                        "{}: {}",
                        ident(&escape(&it.name)),
                        self.zero(&it.ty)?
                    ))
                })
                .collect();
            Some(all?.join(", "))
        };
        Some(match ty {
            Type::Bool => "false".into(),
            Type::Int(_) => "0".into(),
            Type::F32 | Type::MaybeNanF32 => "std::num::MaybeNan::<f32>::new(0.0)".into(),
            Type::F64 | Type::MaybeNanF64 => "std::num::MaybeNan::<f64>::new(0.0)".into(),
            Type::U128 | Type::I128 => "snek_u128 { lo: 0, hi: 0 }".into(),
            Type::Option(_) => format!("{}::None", self.key(ty)),
            Type::Result(_, err) => match &**err {
                Type::Unit => format!("{}::Err", self.key(ty)),
                err => format!(
                    "{}::Err(MaybeUninit::uninit(), {})",
                    self.key(ty),
                    self.zero(err)?
                ),
            },
            Type::Tuple(all) => {
                let all: Option<Vec<String>> = (all.iter().enumerate())
                    .map(|(n, it)| Some(format!("_{n}: {}", self.zero(it)?)))
                    .collect();
                format!("{} {{ {} }}", self.key(ty), all?.join(", "))
            }
            Type::Array(n, it) => {
                let all = vec![self.zero(it)?; *n].join(", ");
                format!("{} {{ items: [{all}] }}", self.key(ty))
            }
            Type::Record(i) if api.records[*i].opaque.is_some() => return None,
            Type::Record(i) => {
                format!(
                    "{} {{ {} }}",
                    self.key(ty),
                    fields(&api.records[*i].fields)?
                )
            }
            Type::Enum(i) => {
                let first = api.enums[*i].variants.first()?;
                let variant = format!("{}::{}", self.key(ty), ident(&first.name));
                match first.fields.is_empty() {
                    true => variant,
                    false => {
                        let payload = self.abi.payload(*i, &first.name);
                        let pad = self.pad(*i).map_or("", |_| "MaybeUninit::uninit(), ");
                        format!("{variant}({pad}{payload} {{ {} }})", fields(&first.fields)?)
                    }
                }
            }
            _ => return None,
        })
    }

    /// C's alignment of a plain value.
    pub(super) fn align(&self, ty: &Type) -> u64 {
        let api = self.abi.api;
        let most = |all: &[Field]| all.iter().map(|it| self.align(&it.ty)).max().unwrap_or(1);
        match ty {
            Type::Unit | Type::Bool => 1,
            Type::Int(it) => match it.rust().trim_start_matches(['u', 'i']) {
                "8" => 1,
                "16" => 2,
                "32" => 4,
                _ => 8,
            },
            Type::F32 | Type::MaybeNanF32 => 4,
            Type::Array(_, it) | Type::Option(it) => self.align(it),
            Type::Result(ok, err) => self.align(ok).max(self.align(err)),
            Type::Tuple(all) => all.iter().map(|it| self.align(it)).max().unwrap_or(1),
            Type::Record(i) => match &api.records[*i].opaque {
                Some(it) => it.unit(),
                None => most(&api.records[*i].fields),
            },
            Type::Enum(i) => {
                let all = api.enums[*i].variants.iter();
                all.map(|it| most(&it.fields)).max().unwrap_or(1).max(4)
            }
            _ => 8,
        }
    }

    /// What is between the number of an enum with data and C's `union`, where some variant alone would begin earlier.
    pub(super) fn pad(&self, i: usize) -> Option<&'static str> {
        (self.align(&Type::Enum(i)) > 4).then_some("MaybeUninit<u32>")
    }

    // ---- Plain values

    pub(super) fn plain(&mut self) -> Result<()> {
        self.types += "\
/// C has no number of 128 bits.
#[repr(C)]
#[derive(Clone, Copy, Drop)]
pub struct snek_u128 {
    pub lo: u64,
    pub hi: u64,
}

#[inline]
pub(crate) fn lower_u128(it: u128) -> snek_u128 {
    snek_u128 { lo: (it & 0xffff_ffff_ffff_ffff) as u64, hi: (it >> 64) as u64 }
}

#[inline]
pub(crate) fn lift_u128(it: snek_u128) -> u128 {
    (it.hi as u128) << 64 | it.lo as u128
}

#[inline]
pub(crate) fn lower_i128(it: i128) -> snek_u128 {
    lower_u128(it.cast_unsigned())
}

#[inline]
pub(crate) fn lift_i128(it: snek_u128) -> i128 {
    lift_u128(it).cast_signed()
}

";
        let structs: Vec<Type> = self.abi.structs.values().cloned().collect();
        for ty in &structs {
            self.unnamed(ty)?;
        }
        for i in 0..self.abi.api.records.len() {
            self.record(i)?;
        }
        for i in 0..self.abi.api.enums.len() {
            self.enumeration(i)?;
        }
        Ok(())
    }

    /// A C type, with what makes one of a value and back.
    pub(super) fn structure(
        &mut self,
        ty: &Type,
        text: &str,
        lower: &str,
        lift: &str,
    ) -> Result<()> {
        let (name, own) = (self.key(ty), self.own(ty)?);
        let _ = write!(
            self.types,
            "#[derive(Drop)]\n{text}\n\n#[inline]\npub(crate) fn lower_{name}(it: {own}) -> {name} {{\n    {lower}\n}}\n\n\
             #[inline]\npub(crate) fn lift_{name}(it: {name}) -> {own} {{\n    {lift}\n}}\n\n"
        );
        Ok(())
    }

    pub(super) fn unnamed(&mut self, ty: &Type) -> Result<()> {
        let name = self.key(ty);
        match ty {
            Type::Option(it) => {
                // C has a `bool` in the place of the number, and never reads the value of none.
                self.structure(
                    ty,
                    &format!(
                        "#[repr(u8)]\npub enum {name} {{\n    None,\n    Some({}),\n}}",
                        self.passed(it)?
                    ),
                    &format!(
                        "match it {{ None => {name}::None, Some(it) => {name}::Some({}) }}",
                        self.lower(it, "it")
                    ),
                    &format!(
                        "match it {{ {name}::None => None, {name}::Some(it) => Some({}) }}",
                        self.lift(it, "it")
                    ),
                )
            }
            Type::Result(ok, err) => {
                let is_unit = [**ok == Type::Unit, **err == Type::Unit];
                let ok_c = if is_unit[0] {
                    String::new()
                } else {
                    format!("({})", self.passed(ok)?)
                };
                // The error is behind the room of the value.
                let err_c = match is_unit {
                    [_, true] => String::new(),
                    [true, false] => format!("({})", self.passed(err)?),
                    [false, false] => {
                        format!("(MaybeUninit<{}>, {})", self.passed(ok)?, self.passed(err)?)
                    }
                };
                let (bind, room) = match is_unit {
                    [_, true] => ("", ""),
                    [true, false] => ("(it)", ""),
                    [false, false] => ("(_, it)", "MaybeUninit::uninit(), "),
                };
                let make = |name: &str, unit: bool, room: &str, value: String| match unit {
                    true => name.to_string(),
                    false => format!("{name}({room}{value})"),
                };
                let ok_bind = if is_unit[0] { "" } else { "(it)" };
                let unit = |is: bool, it: String| if is { "()".to_string() } else { it };
                self.structure(
                    ty,
                    &format!("#[repr(u8)]\npub enum {name} {{\n    Err{err_c},\n    Ok{ok_c},\n}}"),
                    &format!(
                        "match it {{ Ok(it) => {}, Err(it) => {} }}",
                        make(&format!("{name}::Ok"), is_unit[0], "", self.lower(ok, "it")),
                        make(&format!("{name}::Err"), is_unit[1], room, self.lower(err, "it"))
                    ),
                    &format!(
                        "match it {{ {name}::Ok{ok_bind} => Ok({}), {name}::Err{bind} => Err({}) }}",
                        unit(is_unit[0], self.lift(ok, "it")),
                        unit(is_unit[1], self.lift(err, "it"))
                    ),
                )
            }
            Type::Tuple(all) => {
                let mut fields = String::new();
                let (mut lower, mut lift, mut bind) = (Vec::new(), String::new(), String::new());
                for (n, it) in all.iter().enumerate() {
                    let _ = writeln!(fields, "    pub _{n}: {},", self.passed(it)?);
                    lower.push(format!("_{n}: {}", self.lower(it, &format!("f{n}"))));
                    lift += &format!("{}, ", self.lift(it, &format!("it._{n}")));
                    bind += &format!("f{n}, ");
                }
                self.structure(
                    ty,
                    &format!("#[repr(C)]\npub struct {name} {{\n{fields}}}"),
                    &format!("let ({bind}) = it;\n    {name} {{ {} }}", lower.join(", ")),
                    &format!("({lift})"),
                )
            }
            Type::Array(n, it) => {
                let (lower, lift) = match self.is_same(it) {
                    true => ("it".to_string(), "it.items".to_string()),
                    false => {
                        let all: Vec<String> = (0..*n).map(|n| format!("f{n}")).collect();
                        let bind = format!("[{}]", all.join(", "));
                        let each = |f: &dyn Fn(&str) -> String| {
                            let all: Vec<String> = all.iter().map(|it| f(it)).collect();
                            all.join(", ")
                        };
                        (
                            format!("{{ let {bind} = it; [{}] }}", each(&|x| self.lower(it, x))),
                            format!(
                                "{{ let {bind} = it.items; [{}] }}",
                                each(&|x| self.lift(it, x))
                            ),
                        )
                    }
                };
                self.structure(
                    ty,
                    &format!(
                        "#[repr(C)]\npub struct {name} {{\n    pub items: [{}; {n}],\n}}",
                        self.passed(it)?
                    ),
                    &format!("{name} {{ items: {lower} }}"),
                    &lift,
                )
            }
            _ => Ok(()),
        }
    }

    /// The fields of a C struct, and the ones that a value of each side is made of.
    pub(super) fn fields(&self, all: &[Field], bound: &str) -> Result<[String; 3]> {
        let (mut fields, mut lower, mut lift) = (String::new(), Vec::new(), Vec::new());
        for it in all {
            let (own, c) = (ident(&it.name), ident(&escape(&it.name)));
            if it.ty == Type::Unit {
                lift.push(format!("{own}: ()"));
                continue;
            }
            let _ = writeln!(fields, "    pub {c}: {},", self.passed(&it.ty)?);
            lower.push(format!(
                "{c}: {}",
                self.lower(&it.ty, &format!("f_{}", it.name))
            ));
            lift.push(format!(
                "{own}: {}",
                self.lift(&it.ty, &format!("{bound}.{c}"))
            ));
        }
        Ok([fields, lower.join(", "), lift.join(", ")])
    }

    /// The fields of a Rattle value, each bound to a name.
    pub(super) fn bound(all: &[Field]) -> String {
        let all = all
            .iter()
            .map(|it| format!("{}: f_{}", ident(&it.name), it.name));
        all.collect::<Vec<_>>().join(", ")
    }

    pub(super) fn record(&mut self, i: usize) -> Result<()> {
        let ty = Type::Record(i);
        let record = &self.abi.api.records[i];
        if let Some(room) = &record.opaque {
            let unit = format!("[u{}; {}]", 8 * room.unit(), room.units());
            self.values.insert(self.source(&ty)?, unit);
            return Ok(());
        }
        let (name, own) = (self.key(&ty), self.own(&ty)?);
        let [fields, lower, lift] = self.fields(&record.fields, "it")?;
        let bound = Self::bound(&record.fields);
        self.structure(
            &ty,
            &format!("#[repr(C)]\npub struct {name} {{\n{fields}}}"),
            &format!("let {own} {{ {bound} }} = it;\n    {name} {{ {lower} }}"),
            &format!("{own} {{ {lift} }}"),
        )
    }

    pub(super) fn enumeration(&mut self, i: usize) -> Result<()> {
        let it = &self.abi.api.enums[i];
        let ty = Type::Enum(i);
        let name = self.key(&ty);
        if it.is_bare() {
            let mut variants = String::new();
            let (mut lower, mut lift) = (String::new(), String::new());
            let own = self.own(&ty)?;
            for it in &it.variants {
                let variant = ident(&it.name);
                let _ = writeln!(variants, "    {variant} = {},", it.discriminant);
                lower += &format!("{own}::{variant} => {name}::{variant}, ");
                lift += &format!("{name}::{variant} => {own}::{variant}, ");
            }
            let text = format!("#[repr(i32)]\npub enum {name} {{\n{variants}}}");
            if it.is_kind {
                let _ = write!(self.types, "#[derive(Drop)]\n{text}\n\n");
                return Ok(());
            }
            return self.structure(
                &ty,
                &text,
                &format!("match it {{ {lower}}}"),
                &format!("match it {{ {lift}}}"),
            );
        }
        let own = self.own(&ty)?;
        let pad = self.pad(i);
        let (mut variants, mut lower, mut lift) = (String::new(), String::new(), String::new());
        for it in &it.variants {
            let variant = ident(&it.name);
            if it.fields.is_empty() {
                let _ = writeln!(variants, "    {variant},");
                lower += &format!("{own}::{variant} => {name}::{variant}, ");
                lift += &format!("{name}::{variant} => {own}::{variant}, ");
                continue;
            }
            let payload = self.abi.payload(i, &it.name);
            let [fields, lowered, lifted] = self.fields(&it.fields, "it")?;
            let _ = write!(
                self.types,
                "#[repr(C)]\n#[derive(Drop)]\npub struct {payload} {{\n{fields}}}\n\n"
            );
            let (room, value, skip) = match pad {
                Some(it) => (format!("{it}, "), "MaybeUninit::uninit(), ", "_, "),
                None => (String::new(), "", ""),
            };
            let _ = writeln!(variants, "    {variant}({room}{payload}),");
            lower += &format!(
                "{own}::{variant} {{ {} }} => {name}::{variant}({value}{payload} {{ {lowered} }}), ",
                Self::bound(&it.fields)
            );
            lift += &format!("{name}::{variant}({skip}it) => {own}::{variant} {{ {lifted} }}, ");
        }
        self.structure(
            &ty,
            &format!("#[repr(i32)]\npub enum {name} {{\n{variants}}}"),
            &format!("match it {{ {lower}}}"),
            &format!("match it {{ {lift}}}"),
        )
    }
}
