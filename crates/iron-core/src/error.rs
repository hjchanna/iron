use thiserror::Error;

#[derive(Error, Debug)]
pub enum IronError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Note not found: {0}")]
    NoteNotFound(String),

    #[error("Vault error: {0}")]
    Vault(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("Search error: {0}")]
    Search(String),

    #[error("Plugin error: {0}")]
    Plugin(String),

    #[error("TOML deserialization error: {0}")]
    TomlDeserialize(#[from] toml::de::Error),

    #[error("TOML serialization error: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, IronError>;
