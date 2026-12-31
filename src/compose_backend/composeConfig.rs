use std::path::Path;
use serde::Deserialize;


#[derive(Debug, Deserialize)]
pub struct ComposeConfig {
    hasRootfs: bool,
    hasPostScripts: bool,
    backend: BackendConfig,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum BackendConfig {
    Arch,
}