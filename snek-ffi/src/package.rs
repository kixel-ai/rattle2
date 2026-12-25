//! What `snek ffi` writes for a library.

use crate::abi::Abi;
use crate::collect::collect;
use crate::ir::Api;
use crate::lock::Lock;
use crate::{glue, header};
use std::path::Path;

type Result<T> = std::result::Result<T, String>;

/// A library, and all that it exports.
pub struct Library {
    pub name: String,
    pub api: Api,
}

/// The API of the library in this folder: a proven crate of `rattle/`, or several that a `library.toml` lists.
pub fn read(folder: &Path) -> Result<Library> {
    read_without(folder, &[])
}

/// As [`read`], without these of its exports, as a crate of examples has some that no language gets.
pub fn read_without(folder: &Path, left_out: &[&str]) -> Result<Library> {
    let mut source = mir2rs::Library::read(folder)?;
    let mut own = || {
        for path in left_out {
            let mut modules = source.modules.iter_mut();
            let found = modules.find_map(|it| {
                let at = it.exports.iter().position(|own| own == path)?;
                Some(it.exports.remove(at))
            });
            found.ok_or(format!("it doesn't export {path}, which is to be left out"))?;
        }
        Ok(Library {
            name: source.name.clone(),
            api: collect(&source)?,
        })
    };
    own().map_err(|error: String| format!("{}: {error}", folder.display()))
}

impl Library {
    /// What its `api.json` has to be.
    pub fn lock(&self) -> Lock {
        Lock::new(&self.api, &self.name)
    }

    /// What its C header declares, for a review to read.
    pub fn outline(&self) -> Result<String> {
        Ok(header::outline(&Abi::new(&self.api, &self.name)?))
    }
}

/// Paths below the output folder, and the text of each.
pub type Files = Vec<(String, String)>;

/// The C header of a library, the types that every library's header shares, and the glue to build into it.
pub fn files(library: &Library) -> Result<Files> {
    let abi = Abi::new(&library.api, &library.name)?;
    let made = header::header(&abi);
    Ok(vec![
        (format!("include/{}.h", abi.prefix), made.text),
        ("include/snek/std.h".into(), header::STD.into()),
        ("glue.rs".into(), glue::glue(&abi, made.contract)),
    ])
}
