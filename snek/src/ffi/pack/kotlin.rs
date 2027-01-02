//! Compile the wrappers with the caller's Kotlin distribution. Never ship the compile-only Android stub.
use super::{DESKTOP, Entries, Language, Pack, archive, run_tool};
use anyhow::{Context, Result, ensure};
use std::env;
use std::ffi::OsString;
use std::fmt::Write;
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use zip::ZipArchive;

pub(super) fn group<'a>(
    cli: Option<&'a str>,
    release: Option<&'a snek_manifest::Release>,
    name: &str,
) -> Result<&'a str> {
    let configured = release
        .and_then(|it| it.ffi.get(name))
        .and_then(|it| it.maven_group.as_deref());
    let group = cli.or(configured).unwrap_or("ai.kixel");
    ensure!(
        group.split('.').all(|part| !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))),
        "invalid Maven group {group:?}"
    );
    Ok(group)
}

pub(super) struct Tools {
    compiler: PathBuf,
    stdlib: PathBuf,
    /// Only wrappers with a poll method or async functions use it.
    coroutines: Option<PathBuf>,
}

impl Tools {
    /// What these bindings need, before anything is built.
    pub(super) fn discover(bindings: &Path) -> Result<Self> {
        Self::discover_with(bindings, |it| env::var_os(it))
    }

    pub(super) fn discover_with(
        bindings: &Path,
        variables: impl Fn(&str) -> Option<OsString>,
    ) -> Result<Self> {
        let program = if cfg!(windows) {
            "kotlinc.bat"
        } else {
            "kotlinc"
        };
        let compiler = env::split_paths(&variables("PATH").unwrap_or_default())
            .map(|folder| folder.join(program))
            .find(|path| path.is_file())
            .context("cannot find kotlinc on PATH")?
            .canonicalize()?;
        Self::installed(compiler, bindings, variables)
    }

    /// The libraries beside this compiler, or where the environment has them.
    pub(super) fn installed(
        compiler: PathBuf,
        bindings: &Path,
        variables: impl Fn(&str) -> Option<OsString>,
    ) -> Result<Self> {
        let jar = |variable: &str, file: &str| -> Result<PathBuf> {
            let path = match variables(variable) {
                Some(path) => PathBuf::from(path),
                None => compiler
                    .parent()
                    .and_then(Path::parent)
                    .context("kotlinc has no installation directory")?
                    .join("lib")
                    .join(file),
            };
            ensure!(
                path.is_file(),
                "missing {file} at {} (set {variable})",
                path.display()
            );
            Ok(path)
        };
        let stdlib = jar("KOTLIN_STDLIB", "kotlin-stdlib.jar")?;
        // Only a reader pump and async functions suspend.
        let source = bindings.join("kotlin/Bindings.kt");
        let source = fs::read_to_string(&source).with_context(|| source.display().to_string())?;
        let suspends = bindings.join("kotlin/Readers.kt").is_file()
            || source.contains("\nimport kotlinx.coroutines.");
        let coroutines = suspends
            .then(|| jar("COROUTINES", "kotlinx-coroutines-core-jvm.jar"))
            .transpose()?;
        Ok(Self {
            compiler,
            stdlib,
            coroutines,
        })
    }
}

fn jar(path: &Path) -> Result<ZipArchive<BufReader<File>>> {
    ZipArchive::new(BufReader::new(File::open(path)?))
        .with_context(|| format!("read {}", path.display()))
}

fn member(path: &Path, name: &str) -> Result<String> {
    let mut text = String::new();
    jar(path)?
        .by_name(name)
        .with_context(|| format!("{} has no {name}", path.display()))?
        .read_to_string(&mut text)?;
    Ok(text)
}

fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

impl Pack<'_> {
    pub(super) fn pom(&self, stdlib: &str, coroutines: Option<&str>) -> Result<String> {
        let name = self.name;
        let version = &self.facts.version;
        let group = self.maven_group;
        let repository = xml(&self.facts.repository);
        let (organization, _) = repository
            .rsplit_once('/')
            .context("missing repository name")?;
        let (_, owner) = organization
            .rsplit_once('/')
            .context("missing repository owner")?;
        let mut licenses = String::new();
        for license in self.facts.license.split(" OR ") {
            let license = xml(license);
            write!(
                licenses,
                "<license><name>{license}</name><url>https://spdx.org/licenses/{license}.html</url></license>"
            )?;
        }
        let mut dependencies = String::new();
        for (namespace, artifact, version) in [
            ("org.jetbrains.kotlin", "kotlin-stdlib", Some(stdlib)),
            (
                "org.jetbrains.kotlinx",
                "kotlinx-coroutines-core-jvm",
                coroutines,
            ),
        ] {
            if let Some(version) = version {
                ensure!(!version.trim().is_empty(), "missing version of {artifact}");
                write!(
                    dependencies,
                    "<dependency><groupId>{namespace}</groupId><artifactId>{artifact}</artifactId><version>{}</version></dependency>",
                    xml(version.trim())
                )?;
            }
        }
        Ok(format!(
            "<project xmlns=\"http://maven.apache.org/POM/4.0.0\"><modelVersion>4.0.0</modelVersion><groupId>{group}</groupId>\
            <artifactId>{name}</artifactId><version>{version}</version>\
            <name>{name}</name><description>The functions of {name} for Kotlin and Java</description><url>{repository}</url>\
            <licenses>{licenses}</licenses>\
            <developers><developer><id>{owner}</id><organization>{owner}</organization>\
            <organizationUrl>{organization}</organizationUrl></developer></developers>\
            <scm><connection>scm:git:{repository}.git</connection><url>{repository}</url></scm>\
            <dependencies>{dependencies}</dependencies></project>\n"
        ))
    }

    pub(super) fn kotlin(&self, native: &Entries) -> Result<Vec<String>> {
        let name = self.name;
        let version = &self.facts.version;
        let tools = self
            .kotlin
            .as_ref()
            .context("Kotlin toolchain was not resolved")?;
        let manifest = member(&tools.stdlib, "META-INF/MANIFEST.MF")?;
        let kotlin = manifest
            .lines()
            .find_map(|line| line.strip_prefix("Implementation-Version: "))
            .context("kotlin-stdlib.jar has no Implementation-Version")?;
        let coroutine_version = tools
            .coroutines
            .as_deref()
            .map(|it| member(it, "META-INF/kotlinx_coroutines_core.version"))
            .transpose()?;
        let pom = self.pom(kotlin, coroutine_version.as_deref())?;
        let temp = tempfile::tempdir_in(self.root)?;
        let stub = temp.path().join("fastnative.jar");
        let compiled = temp.path().join("compiled.jar");
        run_tool(
            Command::new(&tools.compiler)
                .arg(self.bindings("compileOnly/FastNative.kt"))
                .arg("-d")
                .arg(&stub),
        )?;
        let mut sources = Vec::new();
        for entry in fs::read_dir(self.bindings("kotlin"))? {
            let path = entry?.path();
            if path.extension().is_some_and(|it| it == "kt") {
                sources.push(path);
            }
        }
        ensure!(!sources.is_empty(), "no Kotlin sources");
        sources.sort();
        // A unique module avoids two libraries installing the same META-INF file on Android.
        run_tool(
            Command::new(&tools.compiler)
                .args(["-module-name", name, "-classpath"])
                .arg(env::join_paths(
                    [&stub].into_iter().chain(&tools.coroutines),
                )?)
                .args(sources)
                .arg("-d")
                .arg(&compiled),
        )?;
        let mut classes = Entries::new();
        let mut archive = jar(&compiled)?;
        for index in 0..archive.len() {
            let mut file = archive.by_index(index)?;
            if !file.is_dir() {
                let mut bytes = Vec::new();
                file.read_to_end(&mut bytes)?;
                classes.insert(file.name()?.into_owned(), bytes);
            }
        }
        let mut artifacts = Vec::new();
        let mut android = Entries::new();
        let mut targets = vec![];
        for (target, abi) in [("android-arm64", "arm64-v8a"), ("android-x64", "x86_64")] {
            let library = format!("lib{name}_kt.so");
            if let Some(data) = native.get(&format!("{target}/{library}")) {
                android.insert(format!("jni/{abi}/{library}"), data.clone());
                targets.push(target);
            }
        }
        if !targets.is_empty() {
            // Normalize even the nested JAR, irrespective of the dates kotlinc wrote.
            let path = temp.path().join("classes.jar");
            archive::zip(&path, &classes)?;
            android.insert("classes.jar".into(), fs::read(path)?);
            // The SDK links a driver for the API that mir2llvm asks of it, whose functions no older system may have.
            let has_driver = |it: &&str| native.contains_key(&format!("{it}/native-libs"));
            let api = if targets.iter().any(has_driver) {
                26
            } else {
                24
            };
            let manifest = format!(
                "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"org.kixel.rattle.{name}\">\
                <uses-sdk android:minSdkVersion=\"{api}\" /></manifest>\n"
            );
            android.insert("AndroidManifest.xml".into(), manifest.into_bytes());
            self.attest(
                &mut android,
                "META-INF/snek-ffi.json",
                Language::Kotlin,
                targets,
            )?;
            let filename = format!("{name}-{version}-android.aar");
            archive::zip(&self.root.join(&filename), &android)?;
            artifacts.push(filename);
        }
        let mut targets = vec![];
        for (file, data) in native {
            if let Some((target, _)) = file.split_once('/')
                && DESKTOP.contains(&target)
                && [".so", ".dylib", ".dll"]
                    .iter()
                    .any(|ext| file.ends_with(ext))
            {
                classes.insert(format!("lib/{file}"), data.clone());
                targets.push(target);
            }
        }
        if !targets.is_empty() {
            classes.insert(
                format!("META-INF/maven/{}/{name}/pom.xml", self.maven_group),
                pom.into_bytes(),
            );
            self.attest(
                &mut classes,
                "META-INF/snek-ffi.json",
                Language::Kotlin,
                targets,
            )?;
            let filename = format!("{name}-{version}-maven.jar");
            archive::zip(&self.root.join(&filename), &classes)?;
            artifacts.push(filename);
        }
        ensure!(!artifacts.is_empty(), "no Kotlin libraries");
        Ok(artifacts)
    }
}
