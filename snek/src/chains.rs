//! Which crates are proved together, from the words of a command and each `snek.toml`.

use crate::external::Externals;
use crate::repo::{Reader, Repo, manifest_folder};
use anyhow::{Context, Result, ensure};
use snek::manifest::Manifest;
use snek::plan::Crate;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::thread;

#[cfg(test)]
mod test;

/// How many threads read crates.
const READERS: usize = 8;

/// Does the same in as many threads as this host has cores, or in this many. The first error is the answer.
pub fn in_threads(most: usize, work: impl Fn() -> Result<()> + Sync) -> Result<()> {
    let count = thread::available_parallelism().map_or(1, |it| it.get().min(most));
    thread::scope(|scope| {
        let threads: Vec<_> = (0..count).map(|_| scope.spawn(&work)).collect();
        let ended = threads.into_iter().map(|it| {
            it.join()
                .map_err(|_| anyhow::anyhow!("a thread panicked"))?
        });
        ended.collect()
    })
}

/// Crates that are proved together, the last one with those before it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    /// The folder in rattle/ of the last, if it is a program that we translate.
    pub program: Option<String>,
    pub folders: Vec<PathBuf>,
}

/// What a list of folders means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folders {
    /// Each is asked about, with what its own `snek.toml` brings. If one has none, they are a chain.
    Each,
    /// Only the last is, and it can use those before it.
    Chain,
    /// Like Chain, with only library dependencies for a manifest's tests.
    Tests,
}

/// The crates of a checkout.
#[derive(Clone, Copy)]
pub struct Crates<'a> {
    pub repo: &'a Repo,
    pub manifest: &'a Manifest,
    /// Those of other repositories that these use.
    pub externals: &'a Externals,
}

impl<'a> Crates<'a> {
    /// This folder in rattle/, after those that it uses.
    pub fn chain(&self, folder: &str) -> Result<Chain> {
        self.chain_with(folder, self.manifest.chain(folder))
    }

    fn chain_with(&self, folder: &str, chain: Option<Vec<String>>) -> Result<Chain> {
        let folder = self.manifest.folder(folder).unwrap_or(folder);
        let chain = chain.or_else(|| self.manifest.chain(folder));
        let chain =
            chain.with_context(|| format!("{} has no snek.toml", self.repo.path(folder)))?;
        let place = |it: &String| match self.externals.place(it) {
            Some(place) => place.to_owned(),
            None => self.repo.folder(it),
        };
        Ok(Chain {
            program: self.manifest.kept_in(folder).map(|_| folder.to_owned()),
            folders: chain.iter().map(place).collect(),
        })
    }

    /// What a library's tests are proved with.
    pub fn library_chain(&self, folder: &str) -> Result<Chain> {
        self.chain_with(folder, self.manifest.library_chain(folder))
    }

    /// Finds the crates that these words name.
    pub fn chains(&self, words: &[String], folders: Folders) -> Result<Vec<Chain>> {
        let resolve = |folder: &str| match folders {
            Folders::Tests => self.library_chain(folder),
            _ => self.chain(folder),
        };
        if !words.iter().any(|it| it.contains(std::path::is_separator)) {
            let chain = |it: &String| resolve(self.manifest.folder(it)?);
            return words.iter().map(chain).collect();
        }
        let paths = words.iter().map(|it| {
            ensure!(
                it.contains(std::path::is_separator),
                "`{it}` is a name and others are folders, so write ./{it} if it is one too"
            );
            fs::canonicalize(it).with_context(|| format!("no folder {it}"))
        });
        let paths: Vec<PathBuf> = paths.collect::<Result<_>>()?;
        if folders == Folders::Each || paths.len() == 1 {
            let ours: Option<Vec<_>> = paths.iter().map(|it| self.ours(it)).collect();
            if let Some(ours) = ours {
                return ours.into_iter().map(resolve).collect();
            }
        }
        Ok([Chain {
            program: None,
            folders: paths,
        }]
        .into())
    }

    /// The folder in rattle/ of a crate that has a manifest, or what stands for that.
    pub fn ours<'f>(&self, folder: &'f Path) -> Option<&'f str>
    where
        'a: 'f,
    {
        if let Some(it) = self.externals.at(folder) {
            return Some(it);
        }
        let inside = folder.strip_prefix(&self.repo.root).ok()?;
        let inside = inside.to_str()?;
        manifest_folder(self.manifest, Path::new(inside))
    }

    fn read_one(&self, folder: &Path, reader: Reader<'_>) -> Result<Crate> {
        match self.externals.at(folder) {
            Some(it) => self.externals.read(it, reader),
            None => self.repo.read(folder, reader),
        }
    }

    /// Reads all crates of these chains at once, for a look at many.
    pub fn read_all(
        &self,
        chains: &[Chain],
        reader: Reader<'_>,
    ) -> Result<BTreeMap<PathBuf, Crate>> {
        let folders: BTreeSet<_> = chains.iter().flat_map(|it| &it.folders).collect();
        let (folders, known) = (Mutex::new(folders.into_iter()), Mutex::default());
        let each = || -> Result<()> {
            loop {
                let next = folders
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .next();
                let Some(folder) = next else { return Ok(()) };
                let read = self.read_one(folder, reader)?;
                let mut known = known.lock().unwrap_or_else(PoisonError::into_inner);
                BTreeMap::insert(&mut known, folder.clone(), read);
            }
        };
        in_threads(READERS, each)?;
        Ok(known.into_inner().unwrap_or_else(PoisonError::into_inner))
    }

    /// Reads the crates of a chain, each once for all chains, with what each can use there.
    pub fn read(
        &self,
        chain: &Chain,
        known: &mut BTreeMap<PathBuf, Crate>,
        reader: Reader<'_>,
    ) -> Result<Vec<Crate>> {
        let mut read: Vec<Crate> = Vec::new();
        for (index, folder) in chain.folders.iter().enumerate() {
            if !known.contains_key(folder) {
                known.insert(folder.clone(), self.read_one(folder, reader)?);
            }
            let mut it = known.get(folder).cloned().context("it was just read")?;
            let before: Vec<_> = read.iter().map(|it| it.name().to_owned()).collect();
            let is_last = index.saturating_add(1) == chain.folders.len();
            let used = self.ours(folder).filter(|_| !is_last);
            it.below = self.manifest.seen(used, before);
            read.push(it);
        }
        Ok(read)
    }
}
