/// Whether a process runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Life {
    /// It runs.
    Up,
    /// It was asked to go, and still runs.
    Draining,
    /// It was killed, and nothing took its place yet.
    Down,
}

/// Which processes run.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CrashRestart {
    lives: Vec<Life>,
}

impl CrashRestart {
    /// All of them run.
    pub fn new(nodes: usize) -> CrashRestart {
        CrashRestart {
            lives: vec![Life::Up; nodes],
        }
    }

    /// How a node is.
    pub fn life(&self, node: usize) -> Life {
        self.lives[node]
    }

    /// Whether a node can be called.
    pub fn is_up(&self, node: usize) -> bool {
        self.lives[node] != Life::Down
    }

    pub(crate) fn drain(&mut self, node: usize) {
        self.lives[node] = Life::Draining;
    }

    pub(crate) fn kill(&mut self, node: usize) {
        self.lives[node] = Life::Down;
    }

    pub(crate) fn spawn(&mut self, node: usize) {
        self.lives[node] = Life::Up;
    }
}
