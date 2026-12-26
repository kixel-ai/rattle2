//! Reads all that the cache has, whatever it was noted as.

use super::{Entry, Store, UNPACKED, collect::files, hash};
use crate::chains::in_threads;
use anyhow::Result;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

#[cfg(test)]
mod test;

/// What a check of the whole cache read, and found wrong.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Verified {
    pub entries: usize,
    pub objects: usize,
    pub copies: usize,
    /// The files that aren't what a run wrote, by their paths in the cache, with why.
    pub damaged: Vec<String>,
}

impl Store {
    /// Reads every entry, object and copy. It deletes nothing, and a look believes none of the damaged ones from then on.
    pub fn verify(&self) -> Result<Verified> {
        let (steps, unpacked) = (self.root.join("steps"), self.root.join(UNPACKED));
        let entries = files(&steps, "")?;
        let objects = files(&self.root.join("objects"), ".zst")?;
        let copies = files(&unpacked, "")?;
        let mut done = Verified {
            entries: entries.len(),
            objects: objects.len(),
            copies: copies.len(),
            damaged: Vec::new(),
        };
        // Those that lack an object, by its path. A collection may delete both meanwhile.
        let mut lacking = BTreeMap::<PathBuf, PathBuf>::new();
        for (key, _) in entries {
            let path = steps.join(key.to_string());
            let Some(bytes) = there(fs::read(&path))? else {
                continue;
            };
            match Entry::parse(key, &bytes) {
                Ok(entry) => {
                    let objects = entry.objects().into_iter().map(|it| self.object(it));
                    lacking.extend(
                        objects
                            .filter(|it| !it.exists())
                            .map(|it| (it, path.clone())),
                    );
                }
                Err(error) => done.damaged.push(self.shown(&path, &error)),
            }
        }
        for (object, step) in lacking {
            if step.exists() {
                let error = anyhow::anyhow!("{} names it, and it is gone", step.display());
                done.damaged.push(self.shown(&object, &error));
            }
        }

        let work = objects.into_iter().map(|it| (it.0, true));
        let work = work.chain(copies.into_iter().map(|it| (it.0, false)));
        let (work, damaged) = (Mutex::new(work), Mutex::new(&mut done.damaged));
        let each = || -> Result<()> {
            loop {
                let next = work.lock().unwrap_or_else(PoisonError::into_inner).next();
                let Some((digest, is_object)) = next else {
                    return Ok(());
                };
                let path = match is_object {
                    true => self.object(digest),
                    false => self.copy(digest),
                };
                let Some(file) = there(File::open(&path))? else {
                    continue;
                };
                let checked = match is_object {
                    true => self.unpack(&file, digest, &mut io::sink()),
                    false => hash(&file).and_then(|it| {
                        anyhow::ensure!(it == digest, "it has other bytes than it had");
                        Ok(())
                    }),
                };
                if let Err(error) = checked {
                    let mut damaged = damaged.lock().unwrap_or_else(PoisonError::into_inner);
                    damaged.push(self.shown(&path, &error));
                }
            }
        };
        in_threads(usize::MAX, each)?;
        done.damaged.sort();
        Ok(done)
    }

    fn shown(&self, path: &std::path::Path, error: &anyhow::Error) -> String {
        let path = path.strip_prefix(&self.root).unwrap_or(path);
        format!("{}: {error:#}", path.display())
    }
}

/// None if a collection deleted it meanwhile.
fn there<T>(read: io::Result<T>) -> io::Result<Option<T>> {
    match read {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        read => read.map(Some),
    }
}
