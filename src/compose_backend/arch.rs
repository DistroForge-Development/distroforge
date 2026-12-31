use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, bail};

use super::ComposeBackend;

pub struct Arch;

impl ComposeBackend for Arch {
    fn compose(&self, rootfs: &Path, packages: Vec<String>) -> anyhow::Result<()> {
        let build_folder = PathBuf::from("compose");
        fs::create_dir_all(&build_folder);
        install_packages(&build_folder, packages)?;
        Ok(())
    }
}

fn install_packages(build_folder: &Path, packages: Vec<String>) -> anyhow::Result<()> {
    //Use pacstrap to install packages
    let status = Command::new("pacstrap")
        .arg("-K")
        .arg(&build_folder)
        .args(&packages)
        .status()?;

    if !status.success() {
        bail!(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("pacstrap ended with an error: {:?}", status.code()),
        ));
    }
    Ok(())
}