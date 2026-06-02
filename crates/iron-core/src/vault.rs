use anyhow::Result;
use std::path::{Path, PathBuf};
use tracing::{info, warn};

use crate::config::Config;
use crate::note::Note;

/// Represents an Obsidian-compatible vault
#[derive(Debug)]
pub struct Vault {
    /// Root path of the vault
    pub root: PathBuf,
    /// All notes in the vault
    pub notes: Vec<Note>,
    /// Vault configuration
    pub config: Config,
}

impl Vault {
    /// Open a vault at the given path
    pub fn open(path: &Path) -> Result<Self> {
        info!("Opening vault at {:?}", path);

        if !path.exists() {
            return Err(anyhow::anyhow!("Vault path does not exist: {:?}", path));
        }

        let config = Config::load(path)?;
        let notes = Self::scan_notes(path)?;

        info!("Loaded {} notes from vault", notes.len());

        Ok(Self {
            root: path.to_path_buf(),
            notes,
            config,
        })
    }

    /// Scan all markdown files in the vault
    fn scan_notes(root: &Path) -> Result<Vec<Note>> {
        let mut notes = Vec::new();
        Self::scan_directory(root, root, &mut notes)?;
        Ok(notes)
    }

    /// Recursively scan a directory for markdown files
    fn scan_directory(dir: &Path, root: &Path, notes: &mut Vec<Note>) -> Result<()> {
        let entries = std::fs::read_dir(dir)?;

        for entry in entries {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                // Skip hidden directories and .obsidian
                let dir_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if dir_name.starts_with('.') {
                    continue;
                }
                Self::scan_directory(&path, root, notes)?;
            } else if path.extension().map_or(false, |ext| ext == "md") {
                match Self::load_note(&path) {
                    Ok(note) => notes.push(note),
                    Err(e) => warn!("Failed to load note {:?}: {}", path, e),
                }
            }
        }

        Ok(())
    }

    /// Load a single note from disk
    fn load_note(path: &Path) -> Result<Note> {
        let content = std::fs::read_to_string(path)?;
        let metadata = std::fs::metadata(path)?;

        let mut note = Note::new(path.to_path_buf(), content);
        note.size = metadata.len();
        note.parse();

        Ok(note)
    }

    /// Find a note by title
    pub fn find_by_title(&self, title: &str) -> Option<&Note> {
        self.notes.iter().find(|n| n.title == title)
    }

    /// Find a note by path
    pub fn find_by_path(&self, path: &Path) -> Option<&Note> {
        self.notes.iter().find(|n| n.path == path)
    }

    /// Get all backlinks to a given note
    pub fn backlinks_to(&self, title: &str) -> Vec<&Note> {
        self.notes
            .iter()
            .filter(|note| note.links.iter().any(|link| link.target == title))
            .collect()
    }

    /// Get all notes with a given tag
    pub fn notes_with_tag(&self, tag: &str) -> Vec<&Note> {
        self.notes
            .iter()
            .filter(|note| note.tags.iter().any(|t| t.name == tag))
            .collect()
    }
}
