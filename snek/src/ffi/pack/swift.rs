//! A static XCFramework can be assembled on any host. Only macOS has two architectures.
use super::{Entries, Language, Pack, archive};
use anyhow::{Context, Result, ensure};
use std::fmt::Write;
use std::fs;

// Mach-O fat_header followed by two fat_arch records, all big-endian. Align both archives to 2^3 bytes.
fn universal(arm: &[u8], x64: &[u8]) -> Result<Vec<u8>> {
    let start = 48u32;
    let arm_size = u32::try_from(arm.len())?;
    let x64_start = start
        .checked_add(arm_size)
        .and_then(|n| n.checked_next_multiple_of(8))
        .context("macOS library too large for a fat archive")?;
    let mut bytes = Vec::new();
    for field in [
        0xcafebabe,
        2,
        0x0100000c,
        0,
        start,
        arm_size,
        3,
        0x01000007,
        3,
        x64_start,
        x64.len().try_into()?,
        3,
    ] {
        bytes.extend(field.to_be_bytes());
    }
    bytes.extend(arm);
    bytes.resize(x64_start.try_into()?, 0);
    bytes.extend(x64);
    Ok(bytes)
}

impl Pack<'_> {
    pub(super) fn swift(&self, native: &Entries) -> Result<String> {
        let name = self.name;
        let (mut entries, targets) = self.xcframework(native)?;
        let source = self.bindings("swift").join(format!("{name}.swift"));
        entries.insert(format!("Sources/{name}/{name}.swift"), fs::read(source)?);
        let mut settings = Vec::new();
        for target in &targets {
            let os = if target.starts_with("mac-") {
                "macOS"
            } else {
                "iOS"
            };
            for lib in super::native::dependencies(native, target)? {
                let method = if lib.framework {
                    "linkedFramework"
                } else {
                    "linkedLibrary"
                };
                let setting = format!(".{method}(\"{}\", .when(platforms: [.{os}]))", lib.name);
                if !settings.contains(&setting) {
                    settings.push(setting);
                }
            }
        }
        let linker = if settings.is_empty() {
            String::new()
        } else {
            format!(",\n            linkerSettings: [{}]", settings.join(", "))
        };
        entries.insert(
            "Package.swift".into(),
            include_str!("Package.swift.in")
                .replace("@NAME@", name)
                .replace("@LINKER@", &linker)
                .into_bytes(),
        );
        self.attest(&mut entries, "snek-ffi.json", Language::Swift, targets)?;
        let filename = format!("{name}-{}.xcframework.zip", self.facts.version);
        archive::zip(&self.root.join(&filename), &entries)?;
        Ok(filename)
    }

    pub(super) fn xcframework(&self, native: &Entries) -> Result<(Entries, Vec<&'static str>)> {
        let name = self.name;
        let framework = format!("{name}.xcframework");
        let file = format!("lib{name}.a");
        let mut headers = self.headers(false)?;
        headers.insert(
            "module.modulemap".into(),
            format!("module C_{name} {{\n    header \"{name}.h\"\n    export *\n}}\n").into_bytes(),
        );
        let mut entries = Entries::new();
        let mut targets = vec![];
        let mut plist = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>AvailableLibraries</key>
    <array>
"#,
        );
        let library = |target: &str| native.get(&format!("{target}/lib{name}_c.a"));
        for (platform, arm, simulator) in [
            ("macos", "mac-arm64", false),
            ("ios", "ios-arm64", false),
            ("ios", "ios-simulator-arm64", true),
        ] {
            let x64 = (platform == "macos").then(|| library("mac-x64")).flatten();
            let mut archs = vec![];
            let aarch64 = library(arm);
            if aarch64.is_some() {
                archs.push("arm64");
                targets.push(arm);
            }
            if x64.is_some() {
                archs.push("x86_64");
                targets.push("mac-x64");
            }
            let bytes = match (aarch64, x64) {
                (Some(a), Some(b)) => universal(a, b)?,
                (Some(one), None) | (None, Some(one)) => one.clone(),
                (None, None) => continue,
            };
            let variant = if simulator { "-simulator" } else { "" };
            let id = format!("{platform}-{}{variant}", archs.join("_"));
            entries.insert(format!("{framework}/{id}/{file}"), bytes);
            for (path, bytes) in &headers {
                entries.insert(
                    format!("{framework}/{id}/Headers/C_{name}/{path}"),
                    bytes.clone(),
                );
            }
            writeln!(
                plist,
                "      <dict>
        <key>BinaryPath</key><string>{file}</string>
        <key>HeadersPath</key><string>Headers</string>
        <key>LibraryIdentifier</key><string>{id}</string>
        <key>LibraryPath</key><string>{file}</string>
        <key>SupportedArchitectures</key><array>"
            )?;
            for arch in archs {
                writeln!(plist, "          <string>{arch}</string>")?;
            }
            writeln!(
                plist,
                "        </array>\n        <key>SupportedPlatform</key><string>{platform}</string>"
            )?;
            if simulator {
                plist.push_str(
                    "        <key>SupportedPlatformVariant</key><string>simulator</string>\n",
                );
            }
            plist.push_str("      </dict>\n");
        }
        ensure!(!targets.is_empty(), "no static library for Apple");
        plist.push_str("    </array>\n    <key>CFBundlePackageType</key><string>XFWK</string>\n    <key>XCFrameworkFormatVersion</key><string>1.0</string>\n</dict>\n</plist>\n");
        entries.insert(format!("{framework}/Info.plist"), plist.into_bytes());
        targets.sort();
        Ok((entries, targets))
    }
}
