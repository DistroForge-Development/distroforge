use std::path::Path;

pub mod arch;
pub mod composeConfig;
use anyhow::{Context, Result};
use composeConfig::ComposeConfig;

pub trait ComposeBackend {
    fn compose(&self, rootfs: &Path, packages: Vec<String>) -> anyhow::Result<()>;
}

pub fn load_config(path: &Path) -> Result<ComposeConfig> {
    let content = std::fs::read_to_string(path)
        .context("Cannot read config file")?;

    Ok(toml::from_str(&content)?)
}

pub fn load_packages(path: &Path) -> Result<Vec<String>> {
    let content = std::fs::read_to_string(path)
        .context("Cannot read packages.list")?;

    Ok(content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(String::from)
        .collect()
    )
}