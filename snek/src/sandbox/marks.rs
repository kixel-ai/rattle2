//! Add a source mark in a private copy of the pinned compiler.
use super::*;
const BEFORE: &str = "            walk.go_to(function.end_of(point));\n            if has_flags {\n                flags::clear_lent_flags";
const MARK: &str = "            let span = function.site(point).span();\n            let length = match statement {\n                Statement::Drop(..) | Statement::Unpack(..) | Statement::Exit(_) | Statement::Return(_) => {\n                    (span.len() as u64).min((1 << 28) - 1)\n                }\n                _ => 0,\n            };\n            let mark = (1 << 63) + (length << 32) + span.start() as u64;\n            self.set(self.temporaries.count, Rvalue::Operand(Operand::Constant(mir::Ty::Usize, mark)));\n";
pub(super) const USES: &str = "base,cli,codegen,driver,encoding,engine,files,limits,mir,mir_library,object,pool,resolve,syntax";
pub(super) fn lower(work: &Work<'_>) -> Result<String> {
    fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
        fs::create_dir(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let target = dst.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                copy_dir(&entry.path(), &target)?;
            } else if entry.file_name() == "emitter.rt" {
                let source = fs::read_to_string(entry.path())?;
                ensure!(
                    source.matches(BEFORE).count() == 1,
                    "unrecognized Rattle emitter"
                );
                fs::write(target, source.replace(BEFORE, &format!("{MARK}{BEFORE}")))?;
            } else {
                fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    }
    copy_dir(
        &work.path("rattle/rattle/compiler/lower/src"),
        &work.path("tmp/lower"),
    )?;
    Ok("tmp/lower/lib.rt".to_owned())
}
pub(super) fn run(
    work: &Work<'_>,
    args: &[String],
    outputs: &[String],
    text: &mut String,
) -> Result<u8> {
    let ([_, args @ ..], [marked, places]) = (args, outputs) else {
        bail!("invalid line command")
    };
    let result = process::output(
        work.executable("proofs/lines")?
            .args(["tmp/marked", &destination(places)?])
            .args(args),
    )?;
    if !result.status.success() {
        return finish(result, text);
    }
    let functions = fs::read_to_string(work.path("functions"))?;
    let result = process::output(
        work.executable("proofs/mirtext")?
            .args(["program", "tmp/marked"])
            .args(functions.lines()),
    )?;
    if !result.status.success() {
        return finish(result, text);
    }
    fs::write(work.path(destination(marked)?), result.stdout)?;
    Ok(0)
}
