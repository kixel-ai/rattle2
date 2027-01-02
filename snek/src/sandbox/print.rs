//! Package the verdict and slice the MIR reached by each interpreter entry.
use super::*;

pub(super) fn package(
    work: &Work<'_>,
    args: &[String],
    run_program: bool,
    text: &mut String,
) -> Result<u8> {
    let [_, folder, libraries, exports, shown, interpreted, calls] = args else {
        bail!("invalid printing command")
    };
    let leaf = |p: &str| p.rsplit('/').next().unwrap_or_default().to_owned();
    let name = leaf(folder);
    let mir = format!("proofs/{name}.mir");
    if run_program {
        let program = process::output(&mut work.executable(&format!("proofs/{name}"))?)?;
        if !program.status.success() {
            return finish(program, text);
        }
    }
    let tool = || work.executable("proofs/mirtext");
    let mut cmd = tool()?;
    cmd.args([
        "package",
        &mir,
        &name,
        &format!("ours/{folder}/src/main.rt"),
        &format!("proofs/{name}.expansion"),
        &format!("proofs/{name}.rti"),
    ]);
    for library in libraries.split_whitespace() {
        let lib = leaf(library);
        cmd.args([
            &lib,
            &format!("ours/{library}/src/lib.rt"),
            &format!("proofs/{lib}.expansion"),
            &format!("proofs/{lib}.rti"),
        ]);
    }
    cmd.arg("--").args(exports.split_whitespace());
    let package = process::output(cmd.args(shown.split_whitespace()))?;
    if !package.status.success() {
        return finish(package, text);
    }
    fs::write(work.path(format!("tmp/{name}.printed")), package.stdout)?;
    for function in interpreted
        .split_whitespace()
        .chain(calls.split_whitespace())
    {
        let short = function.rsplit("::").next().context("missing function")?;
        let file = format!("tmp/{name}.{short}.slice");
        let result = process::output(tool()?.args(["slice", &mir, function, &file]))?;
        if !result.status.success() {
            return finish(result, text);
        }
    }
    Ok(0)
}
