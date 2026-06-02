use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::{Block, Borders, List, ListItem, Widget},
};

use iron_core::Vault;

/// File explorer component
pub struct FileExplorer<'a> {
    vault: &'a Vault,
    selected: usize,
    style: Style,
}

impl<'a> FileExplorer<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self {
            vault,
            selected: 0,
            style: Style::default(),
        }
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

impl<'a> Widget for FileExplorer<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(" Files ");

        let items: Vec<ListItem> = self
            .vault
            .notes
            .iter()
            .enumerate()
            .map(|(i, note)| {
                let style = if i == self.selected {
                    self.style
                } else {
                    Style::default()
                };
                ListItem::new(note.title.clone()).style(style)
            })
            .collect();

        let list = List::new(items).block(block);
        list.render(area, buf);
    }
}
