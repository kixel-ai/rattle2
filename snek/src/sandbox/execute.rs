//! Run the staged command and collect its outputs.
use super::*;

impl Work<'_> {
    pub(super) fn run(
        &self,
        words: &[String],
        outputs: &[String],
        kept: Option<&str>,
        before: Option<&Path>,
        image: Option<&str>,
        cores: Option<&File>,
    ) -> Result<Done> {
        let cache = kept.map(destination).transpose()?;
        if let (Some(cache), Some(archive)) = (&cache, before) {
            let cache = self.path(cache);
            fs::create_dir(&cache)?;
            for entry in tar::Archive::new(File::open(archive)?).entries()? {
                let mut entry = entry?;
                ensure!(
                    entry.header().entry_type().is_file() || entry.header().entry_type().is_dir(),
                    "unexpected file in trial cache"
                );
                ensure!(entry.unpack_in(&cache)?, "invalid trial path");
            }
        }
        let mut text = String::new();
        let status = self.execute(words, outputs, image, cores, &mut text)?;
        let kept = if let Some(cache) = cache {
            let cache = self.path(cache);
            fs::create_dir_all(&cache)?;
            let mut file = NamedTempFile::new()?;
            let mut tar = tar::Builder::new(&mut file);
            tar.follow_symlinks(false);
            tar.append_dir_all(".", &cache)?;
            tar.finish()?;
            drop(tar);
            Some(file)
        } else {
            None
        };
        Ok(Done {
            status,
            text,
            kept,
            outputs: BTreeMap::new(),
        })
    }
    fn execute(
        &self,
        words: &[String],
        outputs: &[String],
        image: Option<&str>,
        cores: Option<&File>,
        text: &mut String,
    ) -> Result<u8> {
        let (op, args) = words.split_first().context("empty command")?;
        if let Some(program) = image {
            let script = crate::image::place(program, op)?
                .to_string_lossy()
                .into_owned();
            return crate::image::link(self, program, &script, text);
        }
        match op.as_str() {
            "stdlib/rattle" => {
                let mut cmd = self.command(op);
                let mut writes = false;
                for word in args {
                    if writes {
                        cmd.arg(destination(word)?);
                    } else {
                        cmd.arg(word);
                    }
                    writes = matches!(
                        word.as_str(),
                        "--output" | "--codegen-output" | "--export-output"
                    );
                }
                finish(process::output(&mut cmd)?, text)
            }
            "tool" => tool::build(self, args.first().context("missing tool")?, text),
            "hosted-helper" => tool::hosted(self, args, outputs, text),
            "copy-helper" => {
                let ([source], [target]) = (args, outputs) else {
                    bail!("invalid helper copy")
                };
                fs::copy(
                    self.path(relative(source)?),
                    self.path(destination(target)?),
                )?;
                Ok(0)
            }
            "missing-helper" => bail!("{}", args.first().context("missing helper diagnostic")?),
            "hosted-join" => {
                let [output] = outputs else {
                    bail!("invalid hosted join output")
                };
                finish(
                    process::output(
                        self.executable("proofs/join")?
                            .arg(destination(output)?)
                            .args(args),
                    )?,
                    text,
                )
            }
            "hosted-mirtext" => run::mirtext(self, args, outputs, text),
            "print" | "hosted-print" => print::package(self, args, op == "print", text),
            "answers" => interpret::answers(
                self,
                args,
                outputs,
                cores.context("missing interpreter slots")?,
                text,
            ),
            "marks" => marks::run(self, args, outputs, text),
            "entry" | "hosted-entry" => run::entry(self, args, outputs, op == "hosted-entry", text),
            "axioms" => run::axioms(self, args, text),
            "test" | "hosted-test" => run::tests(self, args, outputs, op == "hosted-test", text),
            "count" | "time" => run::measure(self, op, args, text),
            _ => bail!("unknown step {op}"),
        }
    }
}

pub(super) fn destination(name: &str) -> Result<String> {
    let name = name.strip_prefix("proofs/").unwrap_or(name);
    ensure!(
        relative(name)?.components().count() == 1,
        "invalid output {name}"
    );
    Ok(format!("tmp/{name}"))
}
pub(super) fn code(output: &Output) -> u8 {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = output.status.signal() {
            return 128_u8.saturating_add(sig as u8);
        }
    }
    output
        .status
        .code()
        .and_then(|c| c.try_into().ok())
        .unwrap_or(1)
}
pub fn finish(output: Output, text: &mut String) -> Result<u8> {
    text.push_str(&String::from_utf8_lossy(&output.stdout));
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok(code(&output))
}
