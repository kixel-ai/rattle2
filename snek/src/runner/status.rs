//! The last native answer to `status` in this checkout. Only an identical question about the same files, with every receipt,
//! output and earlier record checked again, can take it. Even then replay still checks every key and compares every standing.
//! No command that runs a step reads this file.

use super::*;
use serde::{Deserialize, Serialize};
use std::fs;

pub(super) struct Look {
    path: PathBuf,
    key: Digest,
}

#[derive(Serialize, Deserialize)]
struct Answered {
    key: Digest,
    open: Vec<bool>,
    verdicts: Vec<Verdict>,
}

impl Look {
    pub fn new(
        runner: &Runner<'_>,
        request: &Message,
        toolchain: &Toolchain,
        files: Digest,
    ) -> Self {
        let key = Digest::of_parts([
            runner.program.digest.as_bytes(),
            files.as_bytes(),
            toolchain.sandbox.as_bytes(),
            toolchain.stdlib.as_bytes(),
            toolchain.checkout.as_bytes(),
            &request.without_budget(),
        ]);
        let root = runner.crates.repo.root.as_os_str().as_encoded_bytes();
        let path = runner
            .store
            .steps()
            .with_file_name("status")
            .join(Digest::of(root).to_string());
        Self { path, key }
    }

    pub fn get(
        &self,
        runner: &Runner<'_>,
        session: &mut Session<'_>,
        toolchain: &Toolchain,
        record: &mut impl FnMut(&Aim) -> Result<Option<Record>>,
    ) -> Option<Verdicts> {
        let bytes = fs::read(&self.path).ok()?;
        let (seal, body) = bytes.split_first_chunk::<32>()?;
        let saved: Answered = serde_json::from_slice(body).ok()?;
        if saved.key != self.key {
            return None;
        }
        let mut told = Told::default();
        if !saved.open.is_empty() {
            told.records(session.plan(), saved.open, record).ok()?;
        }
        // Replay the previous look, resolving keys as their inputs arrive. OnlyLook cannot run anything.
        drive::run(
            session,
            runner.crates.repo,
            runner.store,
            runner.sandbox,
            runner.folders,
            #[cfg(feature = "llvm")]
            None,
        );
        if checksum(body, session, &told.history).is_some_and(|it| it.as_bytes() == seal) {
            let _ =
                File::open(&self.path).and_then(|it| it.set_modified(std::time::SystemTime::now()));
            return Some(Verdicts(saved.verdicts, Vec::new()));
        }
        // This is a new question. Start over for the native answer.
        *session = Session::new(
            session.plan(),
            toolchain.clone(),
            Policy::OnlyLook,
            session.budget(),
        );
        None
    }

    pub fn save(&self, session: &Session<'_>, told: &Told, verdicts: &Verdicts) -> Result<()> {
        let saved = Answered {
            key: self.key,
            open: told.open.clone(),
            verdicts: verdicts.0.clone(),
        };
        let body = serde_json::to_vec(&saved)?;
        if let Some(seal) = checksum(&body, session, &told.history) {
            crate::repo::write(&self.path, &[seal.as_bytes(), &body].concat())?;
        }
        Ok(())
    }
}

/// Include the answers to every question about the cache, even a missing entry. Never keep an answer after damage.
fn checksum(body: &[u8], session: &Session<'_>, history: &Message) -> Option<Digest> {
    let mut files = Message::default();
    for (id, _) in session.plan().steps() {
        if session.damage(id).is_some() {
            return None;
        }
        files.maybe(session.resolved(id), |out, it| out.digest(it.key));
        files.maybe(session.outputs(id), |out, outputs| {
            out.number(outputs.len());
            for (path, digest) in outputs {
                out.text(path);
                out.digest(*digest);
            }
        });
    }
    Some(Digest::of_parts([body, &files.0, &history.0]))
}
