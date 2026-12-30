use std::path::Path;
use std::process::Command;

use anyhow::Result;

use super::ComposeBackend;

pub struct Arch;

impl ComposeBackend for Arch {
    fn compose(&self, rootfs: &Path) -> anyhow::Result<()> {
        Ok(())
    }
}