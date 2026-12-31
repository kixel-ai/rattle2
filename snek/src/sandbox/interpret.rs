//! Keep cases in input order even when chunks finish out of order.
use super::*;
pub(super) fn answers(
    work: &Work<'_>,
    args: &[String],
    outputs: &[String],
    cores: &File,
    text: &mut String,
) -> Result<u8> {
    let ([_, slice, function], [output]) = (args, outputs) else {
        bail!("invalid interpreter command")
    };
    let output = work.path(destination(output)?);
    let run = |input: Option<PathBuf>| {
        crate::cores::using(cores, || {
            let mut cmd = work.executable("proofs/interpret")?;
            cmd.args([slice, function]);
            if let Some(input) = input {
                cmd.arg("1").stdin(File::open(input)?);
            }
            process::output(&mut cmd)
        })
    };
    let cases = work.path("proofs/cases.txt");
    let mut results = if cases.try_exists()? {
        let data = fs::read(cases)?;
        thread::scope(|scope| {
            let mut jobs = Vec::new();
            for (i, chunk) in split_cases(&data).into_iter().enumerate() {
                let path = work.path(format!("tmp/part.{i}"));
                fs::write(&path, chunk)?;
                jobs.push(scope.spawn(move || run(Some(path))));
            }
            jobs.into_iter()
                .map(|job| {
                    job.join()
                        .map_err(|_| anyhow::anyhow!("interpreter thread panicked"))?
                })
                .collect::<Result<Vec<_>>>()
        })?
    } else {
        vec![run(None)?]
    };
    // A refused or interrupted chunk must not leave an answer for its siblings.
    if let Some(index) = results.iter().position(|it| !it.status.success()) {
        return finish(results.swap_remove(index), text);
    }
    let mut file = File::create(output)?;
    for result in results {
        file.write_all(&result.stdout)?;
    }
    Ok(0)
}

/// Split interpreter input into at most 32 non-empty jobs without ever asking
/// `chunks` for a zero width. A final unterminated line stays in its chunk.
fn split_cases(data: &[u8]) -> Vec<Vec<u8>> {
    let lines = data
        .split_inclusive(|byte| *byte == b'\n')
        .collect::<Vec<_>>();
    if lines.is_empty() {
        return Vec::new();
    }
    let width = lines.len().div_ceil(32);
    lines.chunks(width).map(|chunk| chunk.concat()).collect()
}

#[cfg(test)]
mod test;
