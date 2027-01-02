//! Walk the pinned bootstrap BUILD files in dependency order, as bootstrap/steps.sh does.
use super::*;
use std::collections::BTreeSet;

fn name(label: &str) -> &str {
    label.rsplit(['/', ':']).next().unwrap_or(label)
}
fn visit(
    work: &Work<'_>,
    label: &str,
    marks: bool,
    seen: &mut BTreeSet<String>,
    words: &mut Vec<String>,
) -> Result<()> {
    if !seen.insert(label.to_owned()) {
        return Ok(());
    }
    let folder = label.split(':').next().context("missing label")?;
    let base = format!("rattle/rattle/{folder}");
    let build = fs::read_to_string(work.path(format!("{base}/BUILD.bazel")))
        .with_context(|| format!("missing BUILD.bazel for {label}"))?;
    let mut deps = Vec::new();
    if label != "library/core" {
        deps.push("library/core");
    }
    for line in build.lines() {
        let line = line.trim_start();
        let line = line.strip_prefix("deps = [").unwrap_or(line);
        if let Some(label) = line.strip_prefix("\"//") {
            deps.push(label.split_once('"').context("malformed dependency")?.0);
        }
    }
    for dep in &deps {
        visit(work, dep, marks, seen, words)?;
    }
    let krate = name(label);
    let root = match krate {
        "compiler_source" => "stdlib/compiler_source.rt".to_owned(),
        "table_listings" => "stdlib/listings.rt".to_owned(),
        "lower" if marks => marks::lower(work)?,
        _ => ["lib", "main"]
            .map(|it| format!("{base}/src/{it}.rt"))
            .into_iter()
            .find(|path| work.path(path).is_file())
            .with_context(|| format!("missing source for {label}"))?,
    };
    let rest = std::iter::once(root.as_str())
        .chain(deps.into_iter().map(name))
        .collect::<Vec<_>>();
    words.push(format!("{krate}={}", rest.join(",")));
    Ok(())
}

fn library() -> String {
    rattle_ir::stdlib::names().join(",")
}

fn sources(work: &Work<'_>, tool: &str) -> Result<Vec<String>> {
    let labels = &[
        "compiler/backend/codegen",
        "compiler/backend/object",
        "compiler/base",
        "compiler/encoding",
        "compiler/interpreter",
        "compiler/limits",
        "compiler/mir",
        "compiler/resolve",
        "compiler/syntax",
        "compiler/types",
        "compiler/backend/bodies:mir_library",
        "compiler/cli/header:file_header",
        "compiler/cli",
        "compiler/backend/link/versions:link_versions",
    ];
    let marks = tool == "lines";
    let roots: &[&str] = if marks { &["compiler/cli"] } else { labels };
    let mut words = Vec::new();
    let mut seen = BTreeSet::new();
    for &root in roots.iter().chain(["library/std", "library/arena"].iter()) {
        visit(work, root, marks, &mut seen, &mut words)?;
    }
    let uses = if marks {
        marks::USES.to_owned()
    } else {
        labels
            .iter()
            .map(|label| name(label))
            .collect::<Vec<_>>()
            .join(",")
    };
    let folder = if tool == "join" { "corpus/join" } else { tool };
    let implicit = rattle_ir::stdlib::IMPLICIT.join(",");
    words.push(format!(
        "{tool}=ours/{folder}/src/main.rt,{implicit},{uses}"
    ));
    Ok(words)
}

pub(super) fn build(work: &Work<'_>, tool: &str, text: &mut String) -> Result<u8> {
    let words = sources(work, tool)?;
    let mut cmd = work.command("stdlib/rattle");
    cmd.args([
        "build",
        "--output",
        &format!("tmp/{tool}"),
        "--unproved",
        "-O3",
        "--crate-name",
        tool,
        "--library-crates",
        &library(),
    ])
    .args(words);
    finish(process::output(&mut cmd)?, text)
}

/// Rebuild a stale helper from the same dependency graph as the native build.
/// Use the bundle's attested tools to package MIR without executing an x86 binary.
pub(super) fn hosted(
    work: &Work<'_>,
    args: &[String],
    outputs: &[String],
    text: &mut String,
) -> Result<u8> {
    let ([tool, _], [output]) = (args, outputs) else {
        bail!("invalid hosted helper command")
    };
    ensure!(
        matches!(tool.as_str(), "mirtext" | "interpret" | "lines"),
        "unsupported hosted helper {tool}"
    );
    let mut join = work.executable("proofs/join")?;
    let library = library();
    join.args(["tmp/whole", tool]);
    for source in sources(work, tool)? {
        let (name, rest) = source.split_once('=').context("invalid helper crate")?;
        let mut words = rest.split(',');
        let root = words.next().context("missing helper root")?;
        let mut inputs = Vec::new();
        for dep in words {
            inputs.extend([
                "--interface".to_owned(),
                format!("tmp/{dep}.rti"),
                "--codegen-interface".to_owned(),
                format!("tmp/{dep}.rtc"),
            ]);
        }
        let command = |step: &str, extension: &str| {
            let mut cmd = work.command("stdlib/rattle");
            cmd.args([
                step,
                "--library-crates",
                &library,
                "--crate-name",
                name,
                "--output",
                &format!("tmp/{name}.{extension}"),
            ]);
            cmd
        };
        if name != tool {
            let result = process::output(
                command("interface", "rti")
                    .args(["--codegen-output", &format!("tmp/{name}.rtc")])
                    .args(&inputs)
                    .arg(root),
            )?;
            if !result.status.success() {
                return finish(result, text);
            }
        }
        let result = process::output(
            command("mir", "mir")
                .arg("--unproved")
                .args(&inputs)
                .arg(root),
        )?;
        if !result.status.success() {
            return finish(result, text);
        }
        join.arg(format!("tmp/{name}.mir"));
    }
    let result = process::output(&mut join)?;
    if !result.status.success() {
        return finish(result, text);
    }
    let result = process::output(work.executable("proofs/hosted_mir")?.args([
        "tmp/whole",
        &format!("{tool}::main"),
        "os::thread_local::destroy_all",
    ]))?;
    if !result.status.success() {
        return finish(result, text);
    }
    fs::write(work.path(destination(output)?), result.stdout)?;
    Ok(0)
}
