use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::link::WikiLink;
use crate::tag::Tag;

/// Represents a single note in the vault
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    /// Absolute path to the note file
    pub path: PathBuf,
    /// Note title (filename without extension)
    pub title: String,
    /// Raw markdown content
    pub content: String,
    /// Parsed frontmatter metadata
    pub frontmatter: Frontmatter,
    /// Wiki links found in the note
    pub links: Vec<WikiLink>,
    /// Tags found in the note
    pub tags: Vec<Tag>,
    /// File creation time
    pub created_at: DateTime<Utc>,
    /// File last modified time
    pub modified_at: DateTime<Utc>,
    /// File size in bytes
    pub size: u64,
}

/// YAML frontmatter metadata
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Frontmatter {
    pub title: Option<String>,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_yaml::Value>,
}

impl Note {
    /// Create a new note with default values
    pub fn new(path: PathBuf, content: String) -> Self {
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();

        Self {
            path,
            title,
            content,
            frontmatter: Frontmatter::default(),
            links: Vec::new(),
            tags: Vec::new(),
            created_at: Utc::now(),
            modified_at: Utc::now(),
            size: 0,
        }
    }

    /// Parse wiki links and tags from content
    pub fn parse(&mut self) {
        self.links = WikiLink::parse_all(&self.content);
        self.tags = Tag::parse_all(&self.content);
    }
}
