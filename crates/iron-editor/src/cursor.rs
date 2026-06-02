/// Cursor position in the editor
#[derive(Debug, Clone)]
pub struct Cursor {
    pub x: usize,
    pub y: usize,
    pub desired_x: usize,
}

impl Cursor {
    /// Create a new cursor at position (0, 0)
    pub fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            desired_x: 0,
        }
    }

    /// Move cursor up
    pub fn move_up(&mut self) {
        if self.y > 0 {
            self.y -= 1;
            self.x = self.x.min(self.desired_x);
        }
    }

    /// Move cursor down
    pub fn move_down(&mut self, max_lines: usize) {
        if self.y + 1 < max_lines {
            self.y += 1;
            self.x = self.x.min(self.desired_x);
        }
    }

    /// Move cursor left
    pub fn move_left(&mut self) {
        if self.x > 0 {
            self.x -= 1;
            self.desired_x = self.x;
        }
    }

    /// Move cursor right
    pub fn move_right(&mut self) {
        self.x += 1;
        self.desired_x = self.x;
    }

    /// Move cursor to start of line
    pub fn move_to_line_start(&mut self) {
        self.x = 0;
        self.desired_x = 0;
    }

    /// Move cursor to end of line
    pub fn move_to_line_end(&mut self, line_length: usize) {
        self.x = line_length;
        self.desired_x = self.x;
    }

    /// Set cursor position
    pub fn set_position(&mut self, x: usize, y: usize) {
        self.x = x;
        self.y = y;
        self.desired_x = x;
    }
}

impl Default for Cursor {
    fn default() -> Self {
        Self::new()
    }
}
