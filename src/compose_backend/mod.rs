use std::path::Path;

pub mod arch;

pub trait ComposeBackend {
    fn compose(&self, rootfs: &Path) -> anyhow::Result<()>;
}