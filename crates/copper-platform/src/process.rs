//! Other processes of this user (to find the Jami app, or a Syncthing an earlier Copper left
//! running).

use crate::imp;

#[derive(Debug, Clone)]
pub struct Process {
    pub pid: i32,
    /// The program's short name (Linux: `/proc/<pid>/comm`; macOS: the executable's name).
    pub name: String,
    /// The command line, as bytes.
    pub args: Vec<Vec<u8>>,
}

/// Every process this user may look at.
pub fn list() -> Vec<Process> {
    imp::process::list()
}

/// Is a program of this name running?
pub fn running(name: &str) -> bool {
    list().iter().any(|p| p.name == name)
}
