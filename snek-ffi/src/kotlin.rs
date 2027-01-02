//! Direct JNI. Every argument is one JVM long, either integer bits or the address of
//! a value in the caller's direct buffer. Return values use that same buffer.
use crate::abi::{Abi, Own, Ty};
use crate::ir::{Access, Arg, AsyncFunction, Field, Form, Function, Int, Type};
use crate::package::{Files, Library};
use crate::rattle::{self, names::Names};
use std::collections::BTreeSet;
use std::fmt::Write;

#[cfg(test)]
mod test;
mod values;
type Result<T> = std::result::Result<T, String>;

pub fn crate_of(name: &str) -> String {
    format!("{name}_kt")
}
pub(crate) fn symbol(name: &str, method: &str) -> String {
    let escape = |s: &str| s.replace('_', "_1");
    format!(
        "Java_org_kixel_rattle_{}_Native_{}",
        escape(name),
        escape(method)
    )
}

pub fn crossing(library: &Library, names: &Names) -> Result<Files> {
    let abi = Abi::new(&library.api, &library.name)?;
    let contract = crate::header::contract_hash(&abi);
    rattle::jni(&abi, &library.sources, names, contract)
}

#[derive(Clone, Copy)]
pub struct Kotlin<'a>(pub &'a Abi<'a>);

// Keep Kotlin keywords usable and avoid shadowing Frame properties/methods or async locals.
fn parameter(name: &str) -> String {
    let name = match name.trim_end_matches('_') {
        "b" | "base" | "Native" | "Loan" | "Unit" | "Outcome" | "work" | "owner" | "borrow"
        | "read" | "checkStatus" | "pin" | "bufferAddress" | "scratch" | "done" | "require"
        | "check" | "call" | "asynchronous" => format!("{name}_"),
        _ => crate::name::parameter(name),
    };
    format!("`{name}`")
}

fn list(all: impl Iterator<Item = String>) -> String {
    all.collect::<Vec<_>>().join(", ")
}

pub fn field(f: &Field) -> String {
    format!("`{}`", crate::name::escape(&f.name))
}

pub fn method(f: &Function) -> String {
    f.path[1..].join("_")
}

// ART may suspend the world while waiting for a FastNative. The transitive MIR effects
// cover the callee. Restrict the wrapper too, to register-sized numbers and plain inputs.
fn leaf(f: &Function, owner: Option<&Type>) -> bool {
    f.total
        && f.no_block
        && f.no_foreign_callback
        && f.access == Access::Call
        && owner.is_none_or(Type::is_plain)
        && !f.rebuilds
        && !f.holds
        && f.params.iter().all(|p| p.ty.base().is_plain())
        && f.err.is_none()
        && matches!(f.ok, Type::Bool | Type::Int(_) | Type::Unit)
}

/// What the tasks of a library need of kotlinx.coroutines.
const COROUTINES: &str = "\
import kotlin.coroutines.EmptyCoroutineContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.suspendCancellableCoroutine
";

/// The parameters of a function on their way to its entry point.
struct Inputs {
    /// Each with its type, as Kotlin declares it.
    fields: Vec<String>,
    /// What checks and writes them.
    setup: String,
    /// What the entry point gets of each.
    words: Vec<String>,
    /// The end of what they take of the frame.
    end: usize,
}

fn native(out: &mut String, name: &str, count: usize, fast: bool) {
    if fast {
        *out += "    @dalvik.annotation.optimization.FastNative\n";
    }
    let args = list((0..=count).map(|i| format!("p{i}: Long")));
    let _ = writeln!(out, "    @JvmStatic external fun {name}({args})");
}

pub fn files(library: &Library) -> Result<Files> {
    let abi = Abi::new(&library.api, &library.name)?;
    let p = &abi.prefix;
    if !p.bytes().all(|it| it.is_ascii_alphanumeric() || it == b'_') || *p != library.name {
        return Err(format!("invalid JNI package {}", library.name));
    }
    let kt = Kotlin(&abi);
    let mut out = include_str!("kotlin/runtime.kt").to_owned();
    if !abi.api.async_functions.is_empty() {
        let last = "import java.util.concurrent.ConcurrentHashMap\n";
        out = out.replace(last, &format!("{last}{COROUTINES}"));
        out += include_str!("kotlin/tasks.kt");
    }
    let mut out = out.replace("PREFIX", p);
    let contract = crate::header::contract_hash(&abi).cast_signed();
    let mut declarations = format!(
        "\nprivate object Native {{\n    init {{ loadNative(\"{p}_kt\"); check(contract() == {contract}L) {{ \"native ABI contract mismatch\" }} }}\n    @JvmStatic external fun contract(): Long\n    @JvmStatic external fun address(buffer: ByteBuffer): Long\n"
    );
    let mut size = 48; // borrow, status, handle
    let mut roots = 2; // A byte transfer pins the loan and its direct buffer.
    let mut tuples = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut claim = |name: String| {
        if names.insert(name.clone()) {
            Ok(())
        } else {
            Err(format!("duplicate Kotlin class {name}"))
        }
    };
    // `String`, `Error`, `Frame`, `Result`, `Range`, and `Number` are renamed to `Snek*` in
    // `Kotlin::named` rather than rejected, so only collisions on the resulting `Snek*` name fail.
    for name in [
        "Cleanup",
        "Native",
        "Bindings",
        "Handle",
        "Loan",
        "Lifetime",
        "Outcome",
        "BindingError",
        "PhantomReference",
        "ReferenceQueue",
        "ConcurrentHashMap",
        "Thread",
        "AutoCloseable",
        "Runnable",
        "IllegalStateException",
        "InterruptedException",
        "ThreadLocal",
        "ByteBuffer",
        "ByteOrder",
        "ByteArray",
        "System",
        "Math",
        "Int",
        "LongArray",
        "Long",
        "Boolean",
        "Unit",
        "Any",
        "Nothing",
    ] {
        claim(name.into())?;
    }
    // Any other library may have types of these names.
    if !abi.api.async_functions.is_empty() {
        for name in [
            "TaskGiven",
            "TaskStarted",
            "TaskAnswer",
            "Dispatchers",
            "EmptyCoroutineContext",
            "Throwable",
        ] {
            claim(name.into())?;
        }
    }
    if library.sources.poll.is_some() {
        for name in [
            "ReaderPump",
            "ReaderStep",
            "CancellationException",
            "CompletableDeferred",
            "Flow",
        ] {
            claim(name.into())?;
        }
    }
    for i in 0..abi.api.records.len() {
        let t = Type::Record(i);
        claim(kt.ty(&t)?)?;
        kt.record(i, &mut out)?;
    }
    for i in 0..abi.api.enums.len() {
        claim(kt.ty(&Type::Enum(i))?)?;
        kt.enumeration(i, &mut out)?;
    }
    for t in abi.structs.values() {
        if let Type::Tuple(items) = t {
            tuples.insert(items.len());
        }
        kt.codec(t, &mut out)?;
    }
    for (i, object) in abi.api.objects.iter().enumerate() {
        let name = kt.class(i);
        claim(name.clone())?;
        claim(format!("{name}Ref"))?;
        if object.form.is_bytes() {
            claim(format!("{name}Mut"))?;
        }
        kt.object(i, &mut out, &mut declarations)?;
    }
    let pump = library
        .sources
        .poll
        .as_ref()
        .map(|pair| kt.readers(pair))
        .transpose()?;
    out += "\nobject Bindings {\n";
    for (owner, f) in abi.api.all() {
        let sig = abi.sig(f, owner.as_ref());
        if let Type::Tuple(items) = f.ok.some() {
            tuples.insert(items.len());
        }
        if f.holds {
            return Err(format!("{} retains a borrow", sig.name));
        }
        if sig.params.len() >= 127 {
            return Err(format!("{} exceeds JVM parameter limit", sig.name));
        }
        native(
            &mut declarations,
            &sig.name,
            sig.params.len(),
            leaf(f, owner.as_ref()),
        );
        roots = roots.max(sig.params.len());
        size = size.max(
            kt.function(
                owner.as_ref(),
                f,
                &mut out,
                pump.as_ref()
                    .is_some_and(|(_, _, methods)| methods.contains(&method(f))),
            )
            .map_err(|e| format!("{}: {e}", sig.name))?,
        );
    }
    if !abi.api.async_functions.is_empty() {
        native(&mut declarations, &abi.rt("task_cancel"), 1, false);
        native(&mut declarations, &abi.rt("task_free"), 1, false);
    }
    for adapter in &abi.api.async_functions {
        let sig = abi.async_sig(adapter);
        if let Type::Tuple(items) = &adapter.function.ok {
            tuples.insert(items.len());
        }
        // Beside its arguments, a call gets room for the status, the work and the task.
        if sig.params.len() + 3 >= 127 {
            return Err(format!("{} exceeds JVM parameter limit", sig.name));
        }
        native(&mut declarations, &sig.name, sig.params.len() + 2, false);
        native(&mut declarations, &format!("{}_run", sig.name), 3, false);
        roots = roots.max(sig.params.len());
        size = size.max(
            kt.asynchronous(adapter, &mut out)
                .map_err(|e| format!("{}: {e}", sig.name))?,
        );
    }
    out += "}\n";
    for n in tuples {
        claim(format!("Parts{n}"))?;
        let args = list((0..n).map(|i| format!("T{i}")));
        let fields = list((0..n).map(|i| format!("val v{i}: T{i}")));
        let _ = writeln!(out, "data class Parts{n}<{args}>({fields})");
    }
    out += &declarations;
    out += "}\n";
    let out = out
        .replace("FRAME_SIZE", &size.to_string())
        .replace("ROOT_COUNT", &roots.to_string());
    let mut files = vec![
        ("kotlin/Bindings.kt".into(), out),
        (
            "compileOnly/FastNative.kt".into(),
            include_str!("kotlin/fast.kt").into(),
        ),
    ];
    if let Some((engine, readers, _)) = pump {
        let class = format!(
            "class {engine} private constructor(word: Long): Handle.Owner(Lifetime(word, Native::{p}_{engine}_free)) {{"
        );
        files[0].1 = files[0].1.replace(
            &class,
            &format!(
                "{class}\n    val readers = ReaderPump(this)\n    protected override fun beforeClose() = readers.shutdown()"
            ),
        );
        files.push(("kotlin/Readers.kt".into(), readers));
    }
    Ok(files)
}

impl Kotlin<'_> {
    fn readers(self, pair: &[String; 2]) -> Result<(String, String, [String; 4])> {
        let api = self.0.api;
        let lookup = |key: &str| {
            api.all()
                .find(|(_, f)| f.path[1..].join("::") == key)
                .ok_or_else(|| format!("no poll method {key}"))
        };
        let (owner, poll) = lookup(&pair[0])?;
        let (other, pop) = lookup(&pair[1])?;
        let Some(Type::Object(i)) = owner else {
            return Err("poll needs an engine handle".into());
        };
        let engine = self.class(i);
        let (close_owner, close) = lookup(&format!("{engine}::close_reader"))?;
        let (bytes_owner, bytes) = lookup(&format!("{engine}::bytes"))?;
        let (hold_owner, hold) = lookup(&format!("{engine}::hold"))?;
        let (end_owner, end) = lookup(&format!("{engine}::end"))?;
        let Type::Enum(step) = poll.ok else {
            return Err("poll needs a Step enum".into());
        };
        let reader = poll.params.first().ok_or("poll needs a reader")?;
        let variants = &api.enums[step].variants;
        let u64_ty = Type::Int(Int::U64);
        if owner != other
            || owner != close_owner
            || owner != bytes_owner
            || owner != hold_owner
            || owner != end_owner
            || [poll, pop, close, bytes, hold, end]
                .iter()
                .any(|it| it.err.is_some())
            || [poll, pop, close, hold, end]
                .iter()
                .any(|it| it.receiver != Some(crate::ir::Receiver::Mut))
            || bytes.receiver != Some(crate::ir::Receiver::Ref)
            || poll.params.len() != 2
            || poll.params[1].ty != u64_ty
            || !reader.ty.is_plain()
            || !pop.params.is_empty()
            || hold.params.len() != 4
            || !hold.params[0].ty.is_plain()
            || hold.params[1..].iter().any(|p| p.ty != u64_ty)
            || hold.ok != Type::Bool
            || !end.params.is_empty()
            || end.ok != Type::Unit
            || pop.ok != Type::Option(Box::new(u64_ty))
            || close.params.len() != 1
            || close.params[0].ty != reader.ty
            || close.ok != Type::Unit
            || bytes.params.len() != 1
            || bytes.params[0].ty != reader.ty
            || !matches!(&bytes.ok, Type::Option(it)
                if matches!(self.0.ty(it), Ty::Ref(i) if api.objects[i].form.is_bytes()))
            || !variants.iter().any(|v| v.name == "Chunk")
            || !variants
                .iter()
                .any(|v| v.name == "Wait" && v.fields.is_empty())
            || !variants.iter().any(|v| v.name == "End")
        {
            return Err(format!("invalid poll/pop_woken pair {pair:?}"));
        }
        let code = include_str!("kotlin/readers.kt")
            .replace("PREFIX", &self.0.prefix)
            .replace("ENGINE", &engine)
            .replace("READER", &self.ty(&reader.ty)?)
            .replace("STEP", &self.ty(&poll.ok)?)
            .replace("POLL", &method(poll))
            .replace("POP", &method(pop))
            .replace("BYTES", &method(bytes))
            .replace("GROUP", &self.ty(&hold.params[0].ty)?)
            .replace("HOLD", &method(hold))
            .replace("CLOSE", &method(close));
        Ok((engine, code, [poll, pop, hold, close].map(method)))
    }

    pub fn class(self, i: usize) -> String {
        self.named(&Type::Object(i))
    }

    fn named(self, t: &Type) -> String {
        let name = self
            .0
            .api
            .path(t)
            .map(|it| it[1..].join("_"))
            .unwrap_or_default();
        match name.as_str() {
            "String" | "Error" | "Frame" | "Result" | "Range" | "Number" => format!("Snek{name}"),
            _ => name,
        }
    }

    pub fn ty(self, t: &Type) -> Result<String> {
        Ok(match t {
            Type::Unit => "Unit".into(),
            Type::Int(_) => "Long".into(),
            Type::Bool => "Boolean".into(),
            Type::Object(_) | Type::Slice(_) | Type::Record(_) | Type::Enum(_) => self.named(t),
            Type::Option(it) if !matches!(**it, Type::Option(_)) => self.ty(it)? + "?",
            Type::Tuple(items) => {
                let types = items
                    .iter()
                    .map(|it| self.ty(it))
                    .collect::<Result<Vec<_>>>()?;
                format!("Parts{}<{}>", items.len(), types.join(", "))
            }
            Type::Ref(_, it) => match self.0.ty(t) {
                Ty::Ref(i) => self.class(i) + "Ref",
                Ty::Mut(i) => self.class(i) + "Mut",
                Ty::InOut(_) => return Err(format!("mutable plain reference {it:?}")),
                _ => self.ty(it)?,
            },
            _ => return Err(format!("no Kotlin representation for {t:?}")),
        })
    }

    fn object(self, i: usize, out: &mut String, declarations: &mut String) -> Result<()> {
        let name = self.class(i);
        let raw = self.0.object(i);
        let form = &self.0.api.objects[i].form;
        for (op, sig) in self.0.own(i) {
            match op {
                Own::View | Own::ViewMut => continue,
                _ => native(declarations, &sig.name, sig.params.len(), false),
            }
        }
        let _ = writeln!(
            out,
            "\nclass {name} private constructor(word: Long): Handle.Owner(Lifetime(word, Native::{raw}_free)) {{\n    companion object {{ @JvmSynthetic internal fun take(word: Long) = {name}(word.also {{ check(it != 0L) }}) }}"
        );
        let _ = writeln!(
            out,
            "    fun asRef() = call {{ Native.{raw}_as_ref(base + 32, owner(40, this@{name}), base); checkStatus(32); {name}Ref.wrap(read(0, this@{name})) }}"
        );
        if form.is_bytes() {
            let _ = writeln!(
                out,
                "    fun asMut() = call {{ Native.{raw}_as_mut(base + 32, owner(40, this@{name}), base); checkStatus(32); {name}Mut.wrap(read(0, this@{name})) }}"
            );
        }
        *out += "}\n";
        for suffix in if form.is_bytes() {
            &["Ref", "Mut"][..]
        } else {
            &["Ref"][..]
        } {
            let _ = writeln!(
                out,
                "class {name}{suffix} private constructor(@get:JvmSynthetic internal val loan: Loan) {{\n    companion object {{\n        @JvmSynthetic internal fun wrap(it: Loan) = {name}{suffix}(it)"
            );
            if form.is_bytes() {
                *out += "        @JvmStatic fun copyOf(bytes: ByteArray) = view(direct(bytes))\n        /**\n         * Views the remaining direct bytes without copying. The caller must not\n         * modify the buffer while a native call uses this view. Use copyOf for\n         * an independent snapshot.\n         */\n        @JvmStatic fun view(buffer: ByteBuffer): BytesPLACE {\n            val part = buffer.slice()\n".replace("BytesPLACE", &format!("{name}{suffix}")).as_str();
                if *suffix == "Mut" {
                    *out += "            require(!part.isReadOnly)\n";
                }
                *out += "            return wrap(Loan(part, addressOf(part), part.remaining().toLong(), 0, 0))\n        }\n";
            } else if form.block() == Some(&Type::Int(Int::U64)) {
                *out += r#"        @JvmStatic fun copyOf(values: LongArray): Vec_u64Ref {
            val b = ByteBuffer.allocateDirect(Math.multiplyExact(8, maxOf(1, values.size))).order(ByteOrder.nativeOrder())
            b.asLongBuffer().put(values)
            return wrap(Loan(b, addressOf(b), values.size.toLong(), 0, 0))
        }
"#;
            } else if form.block().is_some() {
                return Err(format!("unsupported numeric slice {name}"));
            } else if *form == Form::String {
                let _ = writeln!(
                    out,
                    "        @JvmStatic fun copyOf(bytes: ByteArray): {name}Ref = call {{\n            val part = direct(bytes)\n            Native.{raw}_view(base, addressOf(part), bytes.size.toLong(), base + 8)\n            require(b.get(0).toInt() != 0) {{ \"invalid UTF-8\" }}\n            wrap(read(8, part))\n        }}"
                );
            }
            *out += "    }\n";
            if form.is_sliced() {
                *out += "    val size: Long get() = loan.length\n";
            }
            if *suffix == "Mut" {
                native(declarations, &format!("{raw}_write"), 5, false);
                let _ = writeln!(
                    out,
                    "    @JvmOverloads fun write(bytes: ByteArray, offset: Long = 0) {{\n        require(offset in 0..size && bytes.size <= size - offset)\n        transfer(loan, frames.get().scratch(bytes.size).apply {{ put(bytes) }}) {{ out, source, address, _, status ->\n            Native.{raw}_write(out, source, address, bytes.size.toLong(), offset, status)\n        }}\n    }}"
                );
                native(declarations, &format!("{raw}_copy_mut"), 4, false);
                let _ = writeln!(out, "    fun copy() = copy(loan, Native::{raw}_copy_mut)");
            } else if form.block() == Some(&Type::Int(Int::U64)) {
                native(declarations, &format!("{raw}_read"), 3, false);
                let _ = writeln!(
                    out,
                    "    fun get(index: Long): Long = call {{ require(index in 0 until size); b.putInt(40, 0); Native.{raw}_read(base, borrow(8, loan), index, base + 40); checkStatus(40); b.getLong(0) }}"
                );
            } else if form.is_bytes() || *form == Form::String {
                native(declarations, &format!("{raw}_copy"), 4, false);
                let _ = writeln!(out, "    fun copy() = copy(loan, Native::{raw}_copy)");
            }
            *out += "}\n";
        }
        Ok(())
    }

    /// Puts each parameter in the frame from `offset` on.
    fn inputs(self, params: &[&Type], names: &[String], mut offset: usize) -> Result<Inputs> {
        let (mut fields, mut setup, mut words) = (vec![], String::new(), vec![]);
        for (&t, v) in params.iter().zip(names.iter().cloned()) {
            fields.push(format!("{v}: {}", self.ty(t)?));
            let at = offset;
            let optional = t.some() != t;
            let word = match self.0.ty(t) {
                Ty::Int(i) => {
                    setup += &range(i, &v);
                    v
                }
                Ty::Bool => format!("if ({v}) 1L else 0L"),
                Ty::Handle { .. } if optional => format!("{v}?.let {{ owner({at}, it) }} ?: 0L"),
                Ty::Handle { .. } => format!("owner({at}, {v})"),
                Ty::Mut(_) | Ty::Ref(_) if optional => {
                    format!("borrow({at}, {v}?.loan ?: Loan(Unit, 0, 0, 0, 0))")
                }
                Ty::Mut(_) | Ty::Ref(_) => format!("borrow({at}, {v}.loan)"),
                _ => {
                    setup += &format!("        {}\n", self.put(t.base(), &at.to_string(), &v)?);
                    format!("base + {at}")
                }
            };
            offset += self.layout(t)?.size.next_multiple_of(8);
            words.push(word);
        }
        Ok(Inputs {
            fields,
            setup,
            words,
            end: offset,
        })
    }

    /// The suspending form of a call. Its worker reads the answer from its own frame.
    fn asynchronous(self, adapter: &AsyncFunction, out: &mut String) -> Result<usize> {
        let f = &adapter.function;
        let sig = self.0.async_sig(adapter);
        let params: Vec<_> = f.params.iter().map(|p| &p.ty).collect();
        let names: Vec<_> = f.params.iter().map(|p| parameter(&p.name)).collect();
        let Inputs {
            fields,
            setup,
            words,
            end,
        } = self.inputs(&params, &names, 8)?;
        let mut started = vec!["base".to_string()];
        started.extend(words);
        started.push(format!("base + {end}"));
        started.push(format!("base + {}", end + 8));

        // The worker's: whether it was cancelled, the work, and the two parts of the answer.
        let error_at = 16;
        let [_, error, value] = &adapter.callback.params[..] else {
            return Err("an async callback takes three values".into());
        };
        let value_at = error_at + self.layout(error)?.size.next_multiple_of(8);
        let size = value_at + self.layout(value)?.size.next_multiple_of(8);
        // Whether a part is there, what it is, and what ends it.
        let part = |ty: &Type, slot: &Type, at: usize| -> Result<[String; 3]> {
            Ok(match self.0.ty(slot) {
                Ty::Bool => [
                    format!("b.get({at}).toInt() != 0"),
                    "Unit".into(),
                    String::new(),
                ],
                Ty::Handle { object, .. } => [
                    format!("b.getLong({at}) != 0L"),
                    format!("{}.take(b.getLong({at}))", self.class(object)),
                    ".close()".into(),
                ],
                _ => {
                    let inner = at + self.layout(ty)?.align();
                    [
                        format!("b.get({at}).toInt() != 0"),
                        self.get(ty, &inner.to_string())?,
                        String::new(),
                    ]
                }
            })
        };
        let [_, ok, end_ok] = part(&f.ok, value, value_at)?;
        let ends = |it: &str, end: &str| match end.is_empty() {
            true => "Unit".to_string(),
            false => format!("{it}{end}"),
        };
        let mut result = self.ty(&f.ok)?;
        let (answer, drop) = match &f.err {
            None => (ok, ends("it", &end_ok)),
            Some(ty) => {
                let [is_error, err, end_err] = part(ty, error, error_at)?;
                result = format!("Outcome<{result}, {}>", self.ty(ty)?);
                (
                    format!("if ({is_error}) Outcome.Err({err}) else Outcome.Ok({ok})"),
                    format!(
                        "when (it) {{ is Outcome.Ok -> {}; is Outcome.Err -> {} }}",
                        ends("it.value", &end_ok),
                        ends("it.value", &end_err)
                    ),
                )
            }
        };
        let _ = writeln!(
            out,
            "    /**\n     * `{0}` on a thread of Dispatchers.Default. It moves its arguments, but not in a coroutine that is cancelled already.\n     \
             * A cancellation resumes the coroutine at once, skips the call if that hasn't begun, and drops what it gives otherwise.\n     */\n    \
             @JvmStatic suspend fun {0}_async({1}): {result} = asynchronous<{result}>({{ call {{\n{setup}        \
             Native.{2}({3})\n        checkStatus(0)\n        TaskStarted(b.getLong({4}), b.getLong({end}))\n    }} }}, {{ work -> call {{\n        \
             b.putLong(8, work)\n        Native.{2}_run(base, base + 8, base + {error_at}, base + {value_at})\n        \
             if (b.get(0).toInt() != 0) null else TaskGiven({answer})\n    }} }}, {{ {drop} }})",
            method(f),
            fields.join(", "),
            sig.name,
            started.join(", "),
            end + 8,
        );
        Ok(size.max(end + 16))
    }

    fn function(
        self,
        owner: Option<&Type>,
        f: &Function,
        out: &mut String,
        internal: bool,
    ) -> Result<usize> {
        let sig = self.0.sig(f, owner);
        let recv = f.receiver.zip(owner).map(|(r, t)| r.of(self.0.api, t));
        let params: Vec<_> = recv.iter().chain(f.params.iter().map(|p| &p.ty)).collect();
        let names: Vec<_> = recv
            .iter()
            .map(|_| "self".to_owned())
            .chain(f.params.iter().map(|p| parameter(&p.name)))
            .collect();
        let direct = f.err.is_none() && !f.is_group() && f.oks().len() == 1;
        let mut offset = 8;
        if direct {
            offset = offset.max(self.layout(&f.oks()[0])?.size.next_multiple_of(8));
        }
        let Inputs {
            fields,
            mut setup,
            words,
            end: mut offset,
        } = self.inputs(&params, &names, offset)?;
        let mut args = vec!["base".to_string()];
        args.extend(words);
        if f.access == Access::Item {
            // Rattle's list accessor aborts for an invalid index. Keep that
            // native precondition from becoming a process-wide JVM abort.
            setup += &format!(
                "        require({} in 0 until {}.size)\n",
                names[1], names[0]
            );
        }
        let mut values = vec![];
        for (t, loan) in f.slots() {
            let at = if direct { 0 } else { offset };
            if !direct && *t != Type::Unit {
                args.push(format!("base + {at}"));
                offset += self.layout(t)?.size.next_multiple_of(8);
            }
            let v = match self.0.ty(t) {
                Ty::Handle { object, .. } => {
                    format!("{}.take(b.getLong({at}))", self.class(object))
                }
                Ty::Ref(_) | Ty::Mut(_) => {
                    let root = match loan {
                        Some(Arg::Static) => "Unit".into(),
                        Some(arg) => {
                            let n = match arg {
                                Arg::Receiver => 0,
                                Arg::Param(n) => n + usize::from(recv.is_some()),
                                Arg::Static => unreachable!(),
                            };
                            match self.0.ty(params[n]) {
                                Ty::Handle { .. } => names[n].clone(),
                                Ty::Ref(_) | Ty::Mut(_) => format!("{}.loan.root", names[n]),
                                _ => return Err(format!("invalid lender {arg:?}")),
                            }
                        }
                        None => return Err("no lender for borrow".into()),
                    };
                    format!("{}.wrap(read({at}, {root}))", self.ty(t.some())?)
                }
                _ => self.get(t, &at.to_string())?,
            };
            values.push(if t.some() != t {
                format!("if (b.getLong({at}) == 0L) null else {v}")
            } else {
                v
            });
        }
        let mut check = String::new();
        if sig.has_status() {
            args[0] = format!("base + {offset}");
            if *sig.value() != Ty::Void {
                args.push("base".into());
            }
            check = format!("        checkStatus({offset})\n");
            offset += 8;
        }
        if args.len() != sig.params.len() + 1 {
            return Err("unexpected JNI parameter count".into());
        }
        let err = if f.err.is_some() { values.pop() } else { None };
        let mut result = self.ty(&f.ok)?;
        let mut answer = if f.is_group() || values.len() > 1 {
            format!("Parts{}({})", values.len(), values.join(", "))
        } else {
            values.join("")
        };
        if let (Some(t), Some(e)) = (&f.err, err) {
            result = format!("Outcome<{result}, {}>", self.ty(t)?);
            answer =
                format!("if (b.get(0).toInt() != 0) Outcome.Ok({answer}) else Outcome.Err({e})");
        } else if f.is_group() {
            answer = format!("if (b.get(0).toInt() != 0) {answer} else null");
        }
        let notes = self.0.api.notes(f, &parameter);
        if !f.docs.is_empty() || !notes.is_empty() {
            *out += "    /**\n";
            for line in f.docs.lines().chain(notes.iter().map(String::as_str)) {
                let safe = line.replace("/*", "/ *").replace("*/", "* /");
                let _ = writeln!(out, "     * {safe}");
            }
            *out += "     */\n";
        }
        let visibility = if internal {
            "@JvmSynthetic internal "
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "    @JvmStatic {visibility}fun {}({}): {result} = call {{\n{setup}        Native.{}({})\n{check}        {answer}\n    }}",
            method(f),
            fields.join(", "),
            sig.name,
            args.join(", ")
        );
        Ok(offset)
    }
}

fn range(i: Int, v: &str) -> String {
    let bounds = match i {
        Int::Usize => "0L..Long.MAX_VALUE",
        Int::U8 => "0L..255L",
        Int::U16 => "0L..65535L",
        Int::U32 => "0L..4294967295L",
        Int::I8 => "-128L..127L",
        Int::I16 => "-32768L..32767L",
        Int::I32 => "-2147483648L..2147483647L",
        _ => return String::new(),
    };
    format!("        require({v} in {bounds})\n")
}
