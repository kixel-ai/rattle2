//! Encode the Rust parser's typed values in field order for comparison with
//! the Rattle test program. Exhaustive patterns catch schema additions.
use rust_manifest::*;
use std::collections::{BTreeMap, BTreeSet};

pub(super) trait Snapshot {
    fn snapshot(&self, out: &mut Vec<u8>);

    fn expected(&self) -> Vec<u8> {
        let mut out = vec![1];
        self.snapshot(&mut out);
        out
    }
}

impl Snapshot for str {
    fn snapshot(&self, out: &mut Vec<u8>) {
        (self.len() as u64).snapshot(out);
        out.extend(self.as_bytes());
    }
}

impl Snapshot for String {
    fn snapshot(&self, out: &mut Vec<u8>) {
        self.as_str().snapshot(out);
    }
}

impl Snapshot for bool {
    fn snapshot(&self, out: &mut Vec<u8>) {
        out.push((*self).into());
    }
}

impl Snapshot for u32 {
    fn snapshot(&self, out: &mut Vec<u8>) {
        out.extend(self.to_le_bytes());
    }
}

impl Snapshot for u64 {
    fn snapshot(&self, out: &mut Vec<u8>) {
        out.extend(self.to_le_bytes());
    }
}

impl Snapshot for Digest {
    fn snapshot(&self, out: &mut Vec<u8>) {
        out.extend(self.as_bytes());
    }
}

impl<T: Snapshot> Snapshot for Option<T> {
    fn snapshot(&self, out: &mut Vec<u8>) {
        self.is_some().snapshot(out);
        if let Some(value) = self {
            value.snapshot(out);
        }
    }
}

impl<T: Snapshot> Snapshot for Vec<T> {
    fn snapshot(&self, out: &mut Vec<u8>) {
        (self.len() as u64).snapshot(out);
        for item in self {
            item.snapshot(out);
        }
    }
}

impl Snapshot for [String; 2] {
    fn snapshot(&self, out: &mut Vec<u8>) {
        for name in self {
            name.snapshot(out);
        }
    }
}

impl<K: Snapshot, V: Snapshot> Snapshot for BTreeMap<K, V> {
    fn snapshot(&self, out: &mut Vec<u8>) {
        (self.len() as u64).snapshot(out);
        for (key, value) in self {
            key.snapshot(out);
            value.snapshot(out);
        }
    }
}

impl Snapshot for BTreeSet<String> {
    fn snapshot(&self, out: &mut Vec<u8>) {
        (self.len() as u64).snapshot(out);
        for name in self {
            name.snapshot(out);
        }
    }
}

impl Snapshot for Aliases {
    fn snapshot(&self, out: &mut Vec<u8>) {
        (self.sources().count() as u64).snapshot(out);
        for key in self.sources() {
            key.snapshot(out);
            self.apply(key).snapshot(out);
        }
    }
}

impl Snapshot for Targets {
    fn snapshot(&self, out: &mut Vec<u8>) {
        match self {
            Targets::External => out.push(0),
            Targets::Workspace(items) => {
                out.push(1);
                items.snapshot(out);
            }
        }
    }
}

impl Snapshot for Avx2 {
    fn snapshot(&self, out: &mut Vec<u8>) {
        out.push(match self {
            Avx2::Off => 0,
            Avx2::Exports => 1,
            Avx2::Leaves => 2,
        });
    }
}

impl Snapshot for Host {
    fn snapshot(&self, out: &mut Vec<u8>) {
        self.as_str().snapshot(out);
    }
}
impl Snapshot for ToolHost {
    fn snapshot(&self, out: &mut Vec<u8>) {
        self.as_str().snapshot(out);
    }
}

macro_rules! words {
    ($($name:ident),*) => {$(
        impl Snapshot for $name {
            fn snapshot(&self, out: &mut Vec<u8>) { format!("{self:?}").to_ascii_lowercase().snapshot(out); }
        }
    )*};
}
words!(Runner, Glue, Passes, Ceiling);

macro_rules! records {
    ($($name:ident { $($field:ident),* })*) => {$(
        impl Snapshot for $name {
            fn snapshot(&self, out: &mut Vec<u8>) {
                let $name { $($field,)* } = self;
                $($field.snapshot(out);)*
            }
        }
    )*};
}

records! {
    Root { crates, skipped, targets, repository, release, mir_url, rattle, tools, upstream, external }
    External { git, rev, path }
    Rattle { commit, url, hosts }
    Binaries { compiler, stdlib, manifest }
    Tools { url, hosts }
    Bundle { sha256, url }
    Upstream { url, pins }
    Entry { hosted, deps, program_deps, model_only, aliases, rs, c, js, ffi, foreign, oracle, generated, is_brought }
    Generated { from, lang }
    Oracle { files, harness, checkout, ported, answers, count, profile, test }
    Foreign { image, sources, axioms, stack }
    Rs { package, exports, interpreted, no_interp_reason, calls, shown, stand_ins, types, avx2, avx2_roots, zeroed, no_boundary_alloc, targets, test_32bit, wrappers, benches }
    C { drivers, jni, exports, imports, opaque, handles, pointers, borrows, values, sources, host, python, node, interpreted, no_interp_reason, calls, shown }
    Bench { package, name, harness, checkout, pairs, threads }
    Ffi { exports, poll, refused, refused_by_python, parts, may_panic, async_functions }
    Js { exports, calls }
    Extension { name, docs, execute, end, buffer, release, functions, classes, attached, exceptions }
    Method { name, docs, path, passes, is_static }
    Class { name, docs, is_base, has_buffer, methods, repr, compare, hash, len }
    Exception { name, docs }
    Addon { end, functions, tasks }
    Tasks { run, skip, deliver, lose }
    Release { crates, groups, post_bump, check, policy, ffi, repository }
    CrateRelease { release, features }
    LibraryRelease { maven_group, maven_url, swift_repo, go_repo }
}
