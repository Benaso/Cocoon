#[cfg(target_os = "linux")]
use anyhow::{Context, Result};
#[cfg(target_os = "linux")]
use nix::sched::{CloneFlags, unshare};

#[cfg(target_os = "linux")]
pub struct NamespaceManager {
    flags: CloneFlags,
}

#[cfg(target_os = "linux")]
impl NamespaceManager {
    pub fn new() -> Self {
        let flags = CloneFlags::CLONE_NEWUSER
            | CloneFlags::CLONE_NEWNS
            | CloneFlags::CLONE_NEWPID
            | CloneFlags::CLONE_NEWNET
            | CloneFlags::CLONE_NEWUTS
            | CloneFlags::CLONE_NEWIPC;
        Self { flags }
    }

    pub fn enter(&self) -> Result<()> {
        unshare(self.flags).context("Failed to unshare namespaces")?;
        Ok(())
    }
}
