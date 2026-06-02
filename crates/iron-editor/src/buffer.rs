/// Text buffer that stores lines of text
#[derive(Debug, Clone)]
pub struct TextBuffer {
    lines: Vec<String>,
}

impl TextBuffer {
    /// Create a new empty buffer
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
        }
    }

    /// Create a buffer from a string
    pub fn from(content: &str) -> Self {
        let lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
        if lines.is_empty() {
            Self::new()
        } else {
            Self { lines }
        }
    }

    /// Get the number of lines
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Get a line by index
    pub fn line(&self, index: usize) -> Option<&str> {
        self.lines.get(index).map(|s| s.as_str())
    }

    /// Get all lines
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Insert a character at position (x, y)
    pub fn insert_char(&mut self, x: usize, y: usize, ch: char) {
        if let Some(line) = self.lines.get_mut(y) {
            let x = x.min(line.len());
            line.insert(x, ch);
        }
    }

    /// Delete a character at position (x, y)
    pub fn delete_char(&mut self, x: usize, y: usize) {
        if y >= self.lines.len() {
            return;
        }

        if x < self.lines[y].len() {
            // Remove character within line
            self.lines[y].remove(x);
        } else if y + 1 < self.lines.len() {
            // Merge with next line
            let next_line = self.lines.remove(y + 1);
            self.lines[y].push_str(&next_line);
        }
    }

    /// Insert a new line at position y
    pub fn insert_line(&mut self, y: usize) {
        self.lines.insert(y, String::new());
    }

    /// Split line at position (x, y)
    pub fn split_line(&mut self, x: usize, y: usize) {
        if let Some(line) = self.lines.get(y) {
            let x = x.min(line.len());
            let rest = line[x..].to_string();
            self.lines[y].truncate(x);
            self.lines.insert(y + 1, rest);
        }
    }

    /// Convert buffer to string
    pub fn to_string(&self) -> String {
        self.lines.join("\n")
    }
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_buffer() {
        let buffer = TextBuffer::new();
        assert_eq!(buffer.line_count(), 1);
        assert_eq!(buffer.line(0), Some(""));
    }

    #[test]
    fn test_from_string() {
        let buffer = TextBuffer::from("hello\nworld");
        assert_eq!(buffer.line_count(), 2);
        assert_eq!(buffer.line(0), Some("hello"));
        assert_eq!(buffer.line(1), Some("world"));
    }

    #[test]
    fn test_insert_char() {
        let mut buffer = TextBuffer::from("hello");
        buffer.insert_char(5, 0, '!');
        assert_eq!(buffer.line(0), Some("hello!"));
    }

    #[test]
    fn test_delete_char() {
        let mut buffer = TextBuffer::from("hello");
        buffer.delete_char(4, 0);
        assert_eq!(buffer.line(0), Some("hell"));
    }
}
