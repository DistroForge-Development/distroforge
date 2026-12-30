/* 
use std::path::Path;
use std::process::Command;

use anyhow::Result;

use super::ComposeBackend;

pub struct ModuleName {
    
}

impl ComposeBackend for ModuleName {
    fn compose(&self, rootfs: &Path) -> anyhow::Result<()> {
        install_packages();
        post_scripts();
        Ok(())
    }
} 

fn install_packages() -> anyhow::Result<()> {
    Add bootstrap rootfs package instalation from config
    Ok(())
}

fn post_scripts() -> anyhow::Result<()> {
    TODO: Make one fuction for post-scripts
    Ok(())
}
*/