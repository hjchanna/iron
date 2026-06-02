use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Block, Borders, Widget},
};

/// Markdown editor component
pub struct Editor {
    content: String,
    cursor_x: usize,
    cursor_y: usize,
    scroll_y: usize,
    style: Style,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            content: String::new(),
            cursor_x: 0,
            cursor_y: 0,
            scroll_y: 0,
            style: Style::default(),
        }
    }

    pub fn content(mut self, content: String) -> Self {
        self.content = content;
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

impl Widget for Editor {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Editor ");

        // TODO: Implement actual editor rendering
        // For now, just show the content
        let inner = block.inner(area);
        block.render(area, buf);

        // Render content lines
        for (y, line) in self.content.lines().enumerate() {
            if y >= inner.height as usize {
                break;
            }
            let y_pos = inner.y + y as u16;
            for (x, ch) in line.chars().enumerate() {
                if x >= inner.width as usize {
                    break;
                }
                let x_pos = inner.x + x as u16;
                buf.set_string(x_pos, y_pos, &ch.to_string(), self.style);
            }
        }
    }
}
