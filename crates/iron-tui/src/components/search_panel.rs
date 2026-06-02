use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Block, Borders, List, ListItem, Widget},
};

/// Search panel component
pub struct SearchPanel {
    query: String,
    results: Vec<SearchResult>,
    selected: usize,
    style: Style,
}

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub file_name: String,
    pub line_number: usize,
    pub context: String,
}

impl SearchPanel {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            results: Vec::new(),
            selected: 0,
            style: Style::default(),
        }
    }

    pub fn query(mut self, query: String) -> Self {
        self.query = query;
        self
    }

    pub fn results(mut self, results: Vec<SearchResult>) -> Self {
        self.results = results;
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

impl Widget for SearchPanel {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(format!(" Search: {} ", self.query));

        let items: Vec<ListItem> = self
            .results
            .iter()
            .enumerate()
            .map(|(i, result)| {
                let style = if i == self.selected {
                    self.style
                } else {
                    Style::default()
                };
                ListItem::new(format!("{}: {}", result.file_name, result.context)).style(style)
            })
            .collect();

        let list = List::new(items).block(block);
        list.render(area, buf);
    }
}
