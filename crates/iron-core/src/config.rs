use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub vault: VaultConfig,
    pub editor: EditorConfig,
    pub theme: ThemeConfig,
    pub search: SearchConfig,
    pub graph: GraphConfig,
    pub plugins: PluginsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultConfig {
    pub path: PathBuf,
    pub daily_folder: String,
    pub template_folder: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorConfig {
    pub vim_mode: bool,
    pub auto_save: bool,
    pub auto_save_interval: u64,
    pub tab_size: u8,
    pub line_numbers: bool,
    pub word_wrap: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchConfig {
    pub max_results: usize,
    pub context_lines: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphConfig {
    pub layout: String,
    pub show_tags: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginsConfig {
    pub enabled: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            vault: VaultConfig {
                path: PathBuf::from("."),
                daily_folder: "daily".to_string(),
                template_folder: "templates".to_string(),
            },
            editor: EditorConfig {
                vim_mode: true,
                auto_save: true,
                auto_save_interval: 5000,
                tab_size: 2,
                line_numbers: true,
                word_wrap: true,
            },
            theme: ThemeConfig {
                name: "catppuccin-mocha".to_string(),
            },
            search: SearchConfig {
                max_results: 50,
                context_lines: 2,
            },
            graph: GraphConfig {
                layout: "force-directed".to_string(),
                show_tags: true,
            },
            plugins: PluginsConfig {
                enabled: Vec::new(),
            },
        }
    }
}

impl Config {
    /// Load configuration from vault directory
    pub fn load(vault_path: &Path) -> Result<Self> {
        let config_path = vault_path.join(".iron").join("config.toml");

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Self::default())
        }
    }

    /// Save configuration to vault directory
    pub fn save(&self, vault_path: &Path) -> Result<()> {
        let config_dir = vault_path.join(".iron");
        std::fs::create_dir_all(&config_dir)?;

        let config_path = config_dir.join("config.toml");
        let content = toml::to_string_pretty(self)?;
        std::fs::write(config_path, content)?;

        Ok(())
    }
}
