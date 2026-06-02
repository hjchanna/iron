use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Block, Borders, Widget},
};

/// Status bar component
pub struct StatusBar {
    mode: String,
    file_name: String,
    line: usize,
    column: usize,
    style: Style,
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            mode: "NORMAL".to_string(),
            file_name: String::new(),
            line: 0,
            column: 0,
            style: Style::default(),
        }
    }

    pub fn mode(mut self, mode: String) -> Self {
        self.mode = mode;
        self
    }

    pub fn file_name(mut self, file_name: String) -> Self {
        self.file_name = file_name;
        self
    }

    pub fn position(mut self, line: usize, column: usize) -> Self {
        self.line = line;
        self.column = column;
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

impl Widget for StatusBar {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let status_text = format!(
            " {} | {} | {}:{} ",
            self.mode, self.file_name, self.line, self.column
        );

        buf.set_string(area.x, area.y, &status_text, self.style);
    }
}
