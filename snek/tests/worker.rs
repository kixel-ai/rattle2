//! Check the worker's entire Rust boundary, including Work::execute, inactive
//! platform branches, and the helpers with their own command digests.
#[path = "../build/worker.rs"]
mod worker;

use proc_macro2::{TokenStream, TokenTree};
use std::fs;
use std::path::Path;
use syn::visit::{self, Visit};
use syn::{ItemMod, ItemUse, UseTree};

// lines.rs is the CLI planner for marks.rs. Its digest travels in the command,
// but only marks.rs runs in the worker.
fn sources() -> impl Iterator<Item = &'static str> {
    worker::SOURCES
        .iter()
        .chain(worker::PRINT)
        .chain(worker::INTERPRET)
        .chain(worker::LINES)
        .copied()
        .filter(|p| p.contains("/src/") && p.ends_with(".rs") && *p != "snek/src/lines.rs")
}

struct Imports<'a> {
    file: &'a str,
    errors: Vec<String>,
    execute: bool,
}

impl Imports<'_> {
    fn check(&mut self, path: &[String]) {
        let Some(root) = path.first() else { return };
        let next = path.get(1).map(String::as_str);
        let allowed = match root.as_str() {
            "std" | "core" | "alloc" => true,
            "crate" => {
                let krate = self.file.split('/').next().unwrap();
                next.is_some_and(|name| sources().any(|p| p == format!("{krate}/src/{name}.rs")))
                    && !path
                        .iter()
                        .any(|name| name == "parent" || name == "Sandbox")
            }
            "rattle_ir" => {
                next == Some("stdlib") && sources().any(|p| p == "rattle-ir/src/stdlib.rs")
            }
            "snek_manifest" => {
                next == Some("Digest") && sources().any(|p| p == "snek-manifest/src/digest.rs")
            }
            "super" => self.file.starts_with("snek/src/sandbox/") && next == Some("*"),
            "parent" => self.file == "snek/src/sandbox.rs" && next == Some("Sandbox"),
            "Sandbox" => false,
            "print" | "interpret" => self.file == "snek/src/sandbox/execute.rs",
            "marks" => matches!(
                self.file,
                "snek/src/sandbox/execute.rs" | "snek/src/sandbox/tool.rs"
            ),
            "fs" | "io" | "fmt" | "thread" | "u8" | "u64" | "u128" | "i32" | "usize" => true,
            _ => {
                root.starts_with(char::is_uppercase)
                    || worker::PACKAGES.contains(&root.replace('_', "-").as_str())
                    || sources().any(|p| p == format!("snek/src/sandbox/{root}.rs"))
            }
        };
        if !allowed {
            self.errors.push(path.join("::"));
        }
    }

    fn imports(&mut self, prefix: &mut Vec<String>, tree: &UseTree) {
        match tree {
            UseTree::Group(group) => {
                for item in &group.items {
                    self.imports(prefix, item);
                }
            }
            UseTree::Path(path) => {
                prefix.push(path.ident.to_string());
                self.imports(prefix, &path.tree);
                prefix.pop();
            }
            _ => {
                prefix.push(match tree {
                    UseTree::Name(name) => name.ident.to_string(),
                    UseTree::Rename(rename) => rename.ident.to_string(),
                    _ => "*".into(),
                });
                self.check(prefix);
                prefix.pop();
            }
        }
    }

    // syn treats macro arguments as opaque. Look for qualified paths even
    // inside format!, ensure!, nested calls and other token groups.
    fn tokens(&mut self, tokens: TokenStream) {
        let mut tokens = tokens.into_iter().peekable();
        while let Some(token) = tokens.next() {
            match token {
                TokenTree::Group(group) => self.tokens(group.stream()),
                TokenTree::Ident(name) => {
                    let mut path = vec![name.to_string()];
                    while matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':' && p.spacing() == proc_macro2::Spacing::Joint)
                    {
                        tokens.next();
                        tokens.next();
                        if !matches!(tokens.peek(), Some(TokenTree::Ident(_))) {
                            break;
                        }
                        path.push(tokens.next().unwrap().to_string());
                    }
                    if path.len() > 1 {
                        self.check(&path);
                    }
                }
                _ => (),
            }
        }
    }
}

// The only modules we skip are gated on test, including all(test, unix).
fn test_only(attr: &syn::Attribute) -> bool {
    if !attr.path().is_ident("cfg") {
        return false;
    }
    match attr.parse_args::<syn::Meta>() {
        Ok(syn::Meta::Path(path)) => path.is_ident("test"),
        Ok(syn::Meta::List(list)) if list.path.is_ident("all") => list
            .parse_args_with(
                syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
            )
            .is_ok_and(|terms| terms.iter().any(|m| m.path().is_ident("test"))),
        _ => false,
    }
}

fn ordinary_module(item: &ItemMod) -> bool {
    item.content.is_none()
        && !item
            .attrs
            .iter()
            .any(|a| a.path().is_ident("path") || a.path().is_ident("cfg_attr"))
}

impl<'ast> Visit<'ast> for Imports<'_> {
    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        self.imports(&mut Vec::new(), &item.tree);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        if path.segments.len() > 1 || path.leading_colon.is_some() {
            self.check(
                &path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>(),
            );
        }
        visit::visit_path(self, path);
    }

    fn visit_item_mod(&mut self, item: &'ast ItemMod) {
        let name = item.ident.to_string();
        if name == "test" && item.attrs.iter().any(test_only) {
            return;
        }
        let file = format!("{}/{name}.rs", self.file.trim_end_matches(".rs"));
        if !ordinary_module(item)
            || !(sources().any(|p| p == file)
                || (self.file == "snek/src/sandbox.rs" && name == "parent"))
        {
            self.errors.push(file);
        }
        visit::visit_item_mod(self, item);
    }

    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        self.errors.push(item.ident.to_string());
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if let Some(name) = mac.path.segments.last()
            && matches!(
                name.ident.to_string().as_str(),
                "include" | "include_bytes" | "include_str" | "macro_rules"
            )
        {
            self.errors.push(name.ident.to_string());
        }
        self.tokens(mac.tokens.clone());
        visit::visit_macro(self, mac);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if let syn::Type::Path(ty) = &*item.self_ty
            && ty.path.segments.last().is_some_and(|s| s.ident == "Work")
            && item
                .items
                .iter()
                .any(|i| matches!(i, syn::ImplItem::Fn(f) if f.sig.ident == "execute"))
        {
            self.execute = true;
        }
        visit::visit_item_impl(self, item);
    }
}

fn inspect<'a>(file: &'a str, text: &str) -> Imports<'a> {
    let mut imports = Imports {
        file,
        errors: vec![],
        execute: false,
    };
    imports.visit_file(&syn::parse_file(text).unwrap());
    imports
}

// The crate roots contain unrelated code that must stay out of the hash.
// Check their module declarations so a #[path] or re-export can't silently
// switch the worker to a different file.
#[test]
fn worker_modules_come_from_the_listed_files() {
    for entry in [
        "snek/src/main.rs",
        "snek-manifest/src/lib.rs",
        "rattle-ir/src/lib.rs",
    ] {
        let text = fs::read_to_string(Path::new("..").join(entry)).unwrap();
        let file = syn::parse_file(&text).unwrap();
        let folder = Path::new(entry).parent().unwrap();
        for path in sources()
            .map(Path::new)
            .filter(|p| p.parent() == Some(folder))
        {
            let name = path.file_stem().unwrap().to_str().unwrap();
            let mut modules = file.items.iter().filter_map(|item| match item {
                syn::Item::Mod(m) if m.ident == name => Some(m),
                _ => None,
            });
            assert!(
                modules.next().is_some_and(ordinary_module) && modules.next().is_none(),
                "{entry} must declare {name} from {}",
                path.display()
            );
        }
        if entry == "snek-manifest/src/lib.rs" {
            assert!(file.items.iter().any(|item| matches!(item,
                syn::Item::Use(u) if matches!(&u.tree, UseTree::Path(p)
                    if p.ident == "digest" && matches!(&*p.tree, UseTree::Name(n) if n.ident == "Digest"))
            )), "the worker uses snek_manifest::Digest from digest.rs");
        }
    }
}

#[test]
fn worker_imports_are_covered() {
    let root = Path::new("..");
    assert_eq!(worker::digest(root).unwrap(), env!("SNEK_WORKER_DIGEST"));
    let mut execute = false;
    for file in sources() {
        let text = fs::read_to_string(root.join(file)).unwrap();
        let found = inspect(file, &text);
        assert!(
            found.errors.is_empty(),
            "{file} imports unlisted worker sources: {:?}",
            found.errors
        );
        execute |= found.execute;
    }
    assert!(execute, "Work::execute is outside the worker digest");
}

#[test]
fn refuses_unlisted_worker_imports() {
    let file = "snek/src/sandbox/execute.rs";
    for wrong in [
        "use crate::{files::copy, repo::Pins};",
        "use crate::unlisted as renamed;",
        "use super::parent::*;",
        "use snek_ffi as ffi;",
        "use rattle_ir::pkg::Package;",
        "mod extra;",
        "#[path = \"elsewhere.rs\"] mod extra;",
        "#[cfg(unix)] mod test;",
        "fn reads() { include_bytes!(\"../unlisted.rs\"); }",
        "impl Work<'_> { fn execute(&self) { crate::jobs::workers(1); } }",
        "fn helper() { ensure!(crate::store::lookers() > 0); }",
    ] {
        assert!(!inspect(file, wrong).errors.is_empty(), "{wrong}");
    }
    // Both imports name real files. Check the diagnostic on a complete worker
    // module, then repair the import and check that the guard clears.
    let source = fs::read_to_string(Path::new("..").join(file)).unwrap();
    let check = |module: &str| {
        inspect(
            file,
            &format!("{source}\nuse crate::{module}::copy as copy_file;"),
        )
        .errors
    };
    assert_eq!(check("store"), ["crate::store::copy"]);
    assert!(check("files").is_empty());
    assert_eq!(
        inspect(
            "rattle-ir/src/stdlib.rs",
            "use crate::proof::hash_of_parts;"
        )
        .errors,
        ["crate::proof::hash_of_parts"]
    );
}

#[test]
fn worker_key_changes_only_for_its_inputs() -> anyhow::Result<()> {
    let tree = tempfile::tempdir()?;
    let root = tree.path();
    let lock = fs::read_to_string("../Cargo.lock")?;
    fs::write(root.join("Cargo.lock"), &lock)?;
    for path in worker::SOURCES {
        let dest = root.join(path);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::copy(Path::new("..").join(path), dest)?;
    }
    let key = worker::digest(root)?;
    assert_eq!(key, env!("SNEK_WORKER_DIGEST"));
    for path in [
        "snek/src/cmd/explain.rs",
        "snek-ffi/src/lib.rs",
        "mir2llvm/src/lib.rs",
        "mir2rs/src/lib.rs",
    ]
    .iter()
    .chain(worker::PRINT)
    .chain(worker::INTERPRET)
    .chain(worker::LINES)
    {
        let dest = root.join(path);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::write(dest, "// edit")?;
    }
    assert_eq!(worker::digest(root)?, key);
    for path in worker::SOURCES {
        let dest = root.join(path);
        fs::write(&dest, "// changed")?;
        assert_ne!(worker::digest(root)?, key, "{path}");
        fs::copy(Path::new("..").join(path), dest)?;
    }

    // A registry checksum, including one reached only transitively.
    for (package, affects_worker) in [("clap", false), ("libc", true), ("zstd-sys", true)] {
        let mut changed = lock.clone();
        let (_, package_text) = lock
            .split_once(&format!("\nname = \"{package}\"\n"))
            .unwrap();
        let (_, checksum) = package_text.split_once("checksum = \"").unwrap();
        let start = lock.len() - checksum.len();
        changed.replace_range(start..start + 64, &"0".repeat(64));
        fs::write(root.join("Cargo.lock"), changed)?;
        assert_eq!(worker::digest(root)? != key, affects_worker, "{package}");
    }
    fs::write(
        root.join("Cargo.lock"),
        lock.replace("name = \"zstd-sys\"", "name = \"absent\""),
    )?;
    assert!(
        worker::digest(root)
            .unwrap_err()
            .to_string()
            .contains("zstd-sys")
    );
    Ok(())
}
