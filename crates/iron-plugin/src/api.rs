use serde::{Deserialize, Serialize};
use std::path::Path;

/// Plugin API interface
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginApi {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub hooks: Vec<PluginHook>,
    pub commands: Vec<PluginCommand>,
}

/// Plugin hook types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PluginHook {
    OnNoteOpen,
    OnNoteSave,
    OnNoteCreate,
    OnNoteDelete,
    OnSearch,
    OnRender,
}

/// Plugin command
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginCommand {
    pub name: String,
    pub description: String,
    pub keybinding: Option<String>,
}

/// Plugin manifest (plugin.toml)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub entry: String,
    pub hooks: Vec<String>,
    pub commands: Vec<PluginCommand>,
}

impl PluginManifest {
    /// Load manifest from file
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let manifest: Self = toml::from_str(&content)?;
        Ok(manifest)
    }
}
