//! What a connection of many paths names its paths by.

use super::Conn;
use super::paths::{Path, PathMap, PathState};
use crate::path::Id;
use std::ops::{Index, IndexMut};

pub(super) trait Route: Sized + 'static {
    type Path: Copy + Eq;
    type Paths: Index<Self::Path, Output = Path<Self>> + IndexMut<Self::Path>;
    type PathState: PathState;

    fn id(path: Self::Path) -> Id;
    #[expect(dead_code, reason = "`kuic` asks for it elsewhere")]
    fn data_path(conn: &Conn<Self>) -> Self::Path;
}

/// `kuic` keeps more for each path of such a connection, which is not here.
#[derive(Debug)]
pub(super) struct Many;

impl Route for Many {
    type Path = Id;
    type Paths = PathMap<Path<Self>>;
    type PathState = ();

    fn id(path: Id) -> Id {
        path
    }

    fn data_path(conn: &Conn<Self>) -> Id {
        conn.paths.lowest()
    }
}
