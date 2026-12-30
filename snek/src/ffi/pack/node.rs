//! npm has one archive per name and version. The web build gets its own name.
use super::{Entries, Language, Pack, archive, directory, language_name, stamp};
use anyhow::{Context, Result, ensure};
use serde_json::json;

impl Pack<'_> {
    pub(super) fn npm(&self, native: Option<&Entries>) -> Result<String> {
        let (language, suffix, platform) = match native {
            Some(_) => (Language::Node, "", "Node"),
            None => (Language::Web, "-web", "the web"),
        };
        let name = format!("{}{suffix}", self.name.to_ascii_lowercase());
        let mut entries = directory(&self.bindings(language_name(language)), "")?;
        let mut exports = serde_json::Map::new();
        exports.insert(
            ".".into(),
            json!({"types": "./index.d.ts", "default": "./index.mjs"}),
        );
        if native.is_some() {
            exports.insert("./package.json".into(), json!("./package.json"));
        }
        let package = json!({
            "description": format!("The functions of {} for {platform}", self.name),
            "name": name, "version": self.facts.version, "type": "module",
            "license": self.facts.license,
            "repository": {"type": "git", "url": format!("git+{}.git", self.facts.repository)},
            "main": "./index.mjs", "types": "./index.d.ts",
            "exports": exports
        });
        let mut targets = vec![];
        if let Some(native) = native {
            let index = entries.get_mut("index.mjs").context("no Node index.mjs")?;
            let local = format!(
                r#"return bindNative(get("./{}.node"), get("./index.json"));"#,
                self.name
            );
            let text = std::str::from_utf8(index)?;
            ensure!(
                text.matches(&local).count() == 1,
                "index.mjs doesn't load its addon as expected"
            );
            *index = text
                .replace(&local, &LOAD.replace("NAME", self.name))
                .into_bytes();
            for (file, bytes) in native {
                if let Some(target) = file.strip_suffix(&format!("/{}.node", self.name)) {
                    targets.push(target);
                    entries.insert(format!("libs/{file}"), bytes.clone());
                }
            }
        }
        entries.insert("package.json".into(), stamp(&package)?);
        self.attest(&mut entries, "snek-ffi.json", language, targets)?;
        let rooted = entries
            .into_iter()
            .map(|(path, bytes)| (format!("package/{path}"), bytes))
            .collect();
        let filename = format!("{name}-{}.tgz", self.facts.version);
        archive::tar(&self.root.join(&filename), &rooted)?;
        Ok(filename)
    }
}

const LOAD: &str = r#"const target = ({
  "linux:x64": "linux-x64", "linux:arm64": "linux-arm64",
  "darwin:x64": "mac-x64", "darwin:arm64": "mac-arm64",
  "android:x64": "android-x64", "android:arm64": "android-arm64",
})[`${process.platform}:${process.arch}`];
if (!target) throw new Error(`unsupported native target ${process.platform}/${process.arch}`);
return bindNative(get(`./libs/${target}/NAME.node`), get("./index.json"));"#;
