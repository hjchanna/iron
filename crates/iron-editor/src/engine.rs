use anyhow::Result;

use crate::buffer::TextBuffer;
use crate::cursor::Cursor;

/// Main editor engine
pub struct EditorEngine {
    /// Current text buffer
    pub buffer: TextBuffer,
    /// Current cursor position
    pub cursor: Cursor,
    /// Editor mode
    pub mode: EditorMode,
    /// Undo history
    pub undo_stack: Vec<TextBuffer>,
    /// Redo history
    pub redo_stack: Vec<TextBuffer>,
}

/// Editor modes (vim-style)
#[derive(Debug, Clone, PartialEq)]
pub enum EditorMode {
    Normal,
    Insert,
    Visual,
    Command,
}

impl EditorEngine {
    /// Create a new editor engine
    pub fn new() -> Self {
        Self {
            buffer: TextBuffer::new(),
            cursor: Cursor::new(),
            mode: EditorMode::Normal,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Load content into the editor
    pub fn load(&mut self, content: &str) {
        self.buffer = TextBuffer::from(content);
        self.cursor = Cursor::new();
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    /// Get the current content
    pub fn content(&self) -> String {
        self.buffer.to_string()
    }

    /// Insert a character at cursor position
    pub fn insert_char(&mut self, ch: char) -> Result<()> {
        if self.mode != EditorMode::Insert {
            return Ok(());
        }

        self.save_undo();
        self.buffer.insert_char(self.cursor.x, self.cursor.y, ch);
        self.cursor.move_right();
        Ok(())
    }

    /// Delete character at cursor position
    pub fn delete_char(&mut self) -> Result<()> {
        if self.mode != EditorMode::Insert {
            return Ok(());
        }

        self.save_undo();
        self.buffer.delete_char(self.cursor.x, self.cursor.y);
        Ok(())
    }

    /// Save current state to undo stack
    fn save_undo(&mut self) {
        self.undo_stack.push(self.buffer.clone());
        self.redo_stack.clear();
    }

    /// Undo last change
    pub fn undo(&mut self) -> Result<()> {
        if let Some(previous) = self.undo_stack.pop() {
            self.redo_stack.push(self.buffer.clone());
            self.buffer = previous;
        }
        Ok(())
    }

    /// Redo last undone change
    pub fn redo(&mut self) -> Result<()> {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.buffer.clone());
            self.buffer = next;
        }
        Ok(())
    }

    /// Switch to normal mode
    pub fn normal_mode(&mut self) {
        self.mode = EditorMode::Normal;
    }

    /// Switch to insert mode
    pub fn insert_mode(&mut self) {
        self.mode = EditorMode::Insert;
    }

    /// Switch to visual mode
    pub fn visual_mode(&mut self) {
        self.mode = EditorMode::Visual;
    }
}

impl Default for EditorEngine {
    fn default() -> Self {
        Self::new()
    }
}
