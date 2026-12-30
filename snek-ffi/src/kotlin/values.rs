//! Layout of the #[repr(C)] records and explicitly tagged enums written by rattle::Writer.
//! The JVM never interprets an opaque record or compares its padding.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub size: usize,
    align: usize,
}

impl Layout {
    pub(super) fn align(self) -> usize {
        self.align
    }
    fn word(size: usize) -> Self {
        Self { size, align: size }
    }
    fn add(&mut self, it: Layout) -> usize {
        self.align = self.align.max(it.align);
        let at = self.size.next_multiple_of(it.align);
        self.size = at + it.size;
        at
    }
    fn finish(mut self) -> Self {
        self.size = self.size.next_multiple_of(self.align);
        self
    }
}

impl Kotlin<'_> {
    fn record_layout<'a>(self, fields: impl Iterator<Item = &'a Type>) -> Result<Layout> {
        let mut result = Layout { size: 0, align: 1 };
        for t in fields {
            result.add(self.layout(t)?);
        }
        Ok(result.finish())
    }

    pub(super) fn layout(self, t: &Type) -> Result<Layout> {
        let api = self.0.api;
        Ok(match self.0.ty(t) {
            Ty::Void => Layout { size: 0, align: 1 },
            Ty::Bool | Ty::Int(Int::U8 | Int::I8) => Layout::word(1),
            Ty::Int(Int::U16 | Int::I16) => Layout::word(2),
            Ty::Int(Int::U32 | Int::I32) | Ty::Enum(_) => Layout::word(4),
            Ty::Int(_) | Ty::Handle { .. } => Layout::word(8),
            Ty::Ref(_) | Ty::Mut(_) => Layout { size: 32, align: 8 },
            Ty::Struct(_) => match t.base() {
                Type::Option(it) => self.record_layout([&Type::Bool, it.as_ref()].into_iter())?,
                Type::Tuple(all) => self.record_layout(all.iter())?,
                Type::Record(i) => match api.records[*i].opaque {
                    Some(o) => Layout {
                        size: (o.units() * o.unit()) as usize,
                        align: o.unit() as usize,
                    },
                    None => self.record_layout(api.records[*i].fields.iter().map(|f| &f.ty))?,
                },
                Type::Enum(i) => {
                    let mut union = Layout { size: 0, align: 4 };
                    for v in &api.enums[*i].variants {
                        let it = self.record_layout(v.fields.iter().map(|f| &f.ty))?;
                        union.size = union.size.max(it.size);
                        union.align = union.align.max(it.align);
                    }
                    union.size += union.align;
                    union.finish()
                }
                _ => return Err(format!("no JNI struct for {t:?}")),
            },
            _ => return Err(format!("no JNI layout for {t:?}")),
        })
    }

    fn key(self, t: &Type) -> Result<String> {
        match self.0.ty(t) {
            Ty::Struct(name) | Ty::Enum(name) => Ok(name),
            _ => Err(format!("no JNI codec for {t:?}")),
        }
    }

    pub(super) fn get(self, t: &Type, at: &str) -> Result<String> {
        Ok(match t {
            Type::Unit => "Unit".into(),
            Type::Bool => format!("(b.get({at}).toInt() != 0)"),
            Type::Int(i) => match i {
                Int::U8 => format!("(b.get({at}).toLong() and 255L)"),
                Int::U16 => format!("(b.getShort({at}).toLong() and 65535L)"),
                Int::U32 => format!("(b.getInt({at}).toLong() and 4294967295L)"),
                Int::I8 => format!("b.get({at}).toLong()"),
                Int::I16 => format!("b.getShort({at}).toLong()"),
                Int::I32 => format!("b.getInt({at}).toLong()"),
                _ => format!("b.getLong({at})"),
            },
            _ => format!("read_{}({at})", self.key(t)?),
        })
    }

    pub(super) fn put(self, t: &Type, at: &str, value: &str) -> Result<String> {
        Ok(match t {
            Type::Unit => "Unit".into(),
            Type::Bool => format!("b.put({at}, if ({value}) 1.toByte() else 0.toByte())"),
            Type::Int(i) => {
                let put = match i {
                    Int::I8 | Int::U8 => format!("b.put({at}, {value}.toByte())"),
                    Int::I16 | Int::U16 => format!("b.putShort({at}, {value}.toShort())"),
                    Int::I32 | Int::U32 => format!("b.putInt({at}, {value}.toInt())"),
                    _ => format!("b.putLong({at}, {value})"),
                };
                range(*i, value) + &put
            }
            _ => format!("write_{}({at}, {value})", self.key(t)?),
        })
    }

    fn fields(self, fields: &[Field]) -> Result<String> {
        let args = fields
            .iter()
            .map(|f| Ok(format!("val {}: {}", field(f), self.ty(&f.ty)?)))
            .collect::<Result<Vec<_>>>()?;
        Ok(args.join(", "))
    }

    pub(super) fn record(self, i: usize, out: &mut String) -> Result<()> {
        let t = Type::Record(i);
        let name = self.ty(&t)?;
        let record = &self.0.api.records[i];
        if record.opaque.is_some() {
            let size = self.layout(&t)?.size;
            let eq = record.methods.iter().find(|it| it.access == Access::Eq);
            let hash = record.methods.iter().find(|it| it.access == Access::Hash);
            let identity = match (eq, hash) {
                (Some(eq), Some(hash)) => format!(
                    "    override fun equals(other: Any?): Boolean = other is {name} && Bindings.{}(this, other)\n    override fun hashCode(): Int = Bindings.{}(this).toInt()\n",
                    method(eq),
                    method(hash),
                ),
                (None, None) => String::new(),
                _ => return Err(format!("opaque {name} needs both eq and hash")),
            };
            let _ = writeln!(
                out,
                "class {name} private constructor(private val bytes: ByteArray) {{\n    companion object {{ @JvmSynthetic internal fun read(b: ByteBuffer, at: Int) = {name}(ByteArray({size}) {{ b.get(at + it) }}) }}\n{identity}    @JvmSynthetic internal fun write(b: ByteBuffer, at: Int) {{ bytes.forEachIndexed {{ i, v -> b.put(at + i, v) }} }}\n}}"
            );
        } else {
            let _ = writeln!(out, "data class {name}({})", self.fields(&record.fields)?);
        }
        self.codec(&t, out)
    }

    pub(super) fn enumeration(self, i: usize, out: &mut String) -> Result<()> {
        let t = Type::Enum(i);
        let name = self.ty(&t)?;
        let e = &self.0.api.enums[i];
        let _ = writeln!(out, "sealed interface {name} {{");
        for v in &e.variants {
            let key = format!("{name}_{}", v.name);
            if v.fields.is_empty() {
                let _ = writeln!(out, "    data object `{key}`: {name}");
            } else {
                let _ = writeln!(
                    out,
                    "    data class `{key}`({}): {name}",
                    self.fields(&v.fields)?
                );
            }
        }
        *out += "}\n";
        self.codec(&t, out)
    }

    fn parts<'a>(
        self,
        start: usize,
        fields: impl Iterator<Item = (String, &'a Type)>,
    ) -> Result<(String, String)> {
        let mut layout = Layout {
            size: start,
            align: 1,
        };
        let mut get = vec![];
        let mut put = String::new();
        for (key, t) in fields {
            let at = format!("at + {}", layout.add(self.layout(t)?));
            get.push(self.get(t, &at)?);
            let _ = writeln!(put, "        {}", self.put(t, &at, &format!("v.{key}"))?);
        }
        Ok((format!("({})", get.join(", ")), put))
    }

    pub(super) fn codec(self, t: &Type, out: &mut String) -> Result<()> {
        let name = self.ty(t)?;
        let key = self.key(t)?;
        let fields = |f: &'_ Field| field(f);
        let (get, put) = match t {
            Type::Record(i) => {
                let r = &self.0.api.records[*i];
                if r.opaque.is_some() {
                    (format!("{name}.read(b, at)"), "    v.write(b, at)".into())
                } else {
                    let (all, put) = self.parts(0, r.fields.iter().map(|f| (fields(f), &f.ty)))?;
                    (name.clone() + &all, put)
                }
            }
            Type::Enum(i) => {
                let mut get = String::from("when (b.getInt(at)) {\n");
                let mut put = String::from("    when (v) {\n");
                let align = self.layout(t)?.align;
                let e = &self.0.api.enums[*i];
                for (n, v) in e.variants.iter().enumerate() {
                    let variant = format!("{name}.`{name}_{}`", v.name);
                    let tag = if e.is_bare() {
                        v.discriminant
                    } else {
                        n as i128
                    };
                    let (mut args, set) =
                        self.parts(align, v.fields.iter().map(|f| (fields(f), &f.ty)))?;
                    if v.fields.is_empty() {
                        args.clear();
                    }
                    let _ = writeln!(get, "    {tag} -> {variant}{args}");
                    let _ = writeln!(
                        put,
                        "        is {variant} -> {{ b.putInt(at, {tag})\n{set}        }}"
                    );
                }
                get += "    else -> error(\"unknown native tag\")\n}";
                put += "    }";
                (get, put)
            }
            Type::Tuple(all) => {
                let (args, set) =
                    self.parts(0, all.iter().enumerate().map(|(i, t)| (format!("v{i}"), t)))?;
                (format!("Parts{}{args}", all.len()), set)
            }
            Type::Option(it) => {
                let at = format!("at + {}", self.layout(it)?.align);
                let read = self.get(it, &at)?;
                let write = self.put(it, &at, "v")?;
                (
                    format!("if (b.get(at).toInt() == 0) null else {read}"),
                    format!(
                        "    if (v == null) b.put(at, 0) else {{ b.put(at, 1)\n        {write}\n    }}"
                    ),
                )
            }
            _ => return Err(format!("no Kotlin codec for {t:?}")),
        };
        let _ = writeln!(
            out,
            "private fun Frame.read_{key}(at: Int): {name} = {get}\nprivate fun Frame.write_{key}(at: Int, v: {name}) {{\n{put}\n}}"
        );
        Ok(())
    }
}
