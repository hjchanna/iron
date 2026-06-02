use ratatui::style::{Color, Modifier, Style};

/// Application theme
#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub background: Color,
    pub foreground: Color,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub border: Color,
    pub selection: Style,
    pub title: Style,
    pub text: Style,
    pub link: Style,
    pub tag: Style,
    pub heading: Style,
    pub code: Style,
    pub blockquote: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Self::catppuccin_mocha()
    }
}

impl Theme {
    /// Catppuccin Mocha theme
    pub fn catppuccin_mocha() -> Self {
        Self {
            name: "catppuccin-mocha".to_string(),
            background: Color::Rgb(30, 30, 46),     // #1e1e2e
            foreground: Color::Rgb(205, 214, 244),   // #cdd6f4
            primary: Color::Rgb(137, 180, 250),      // #89b4fa
            secondary: Color::Rgb(137, 220, 235),    // #89dceb
            accent: Color::Rgb(245, 194, 231),       // #f5c7e7
            error: Color::Rgb(243, 139, 168),        // #f38ba8
            warning: Color::Rgb(249, 226, 175),      // #f9e2af
            success: Color::Rgb(166, 227, 161),      // #a6e9a1
            border: Color::Rgb(69, 71, 90),          // #45475a
            selection: Style::default()
                .bg(Color::Rgb(69, 71, 90))
                .add_modifier(Modifier::BOLD),
            title: Style::default()
                .fg(Color::Rgb(137, 180, 250))
                .add_modifier(Modifier::BOLD),
            text: Style::default().fg(Color::Rgb(205, 214, 244)),
            link: Style::default()
                .fg(Color::Rgb(137, 180, 250))
                .add_modifier(Modifier::UNDERLINED),
            tag: Style::default().fg(Color::Rgb(245, 194, 231)),
            heading: Style::default()
                .fg(Color::Rgb(137, 220, 235))
                .add_modifier(Modifier::BOLD),
            code: Style::default().fg(Color::Rgb(166, 227, 161)),
            blockquote: Style::default().fg(Color::Rgb(166, 173, 200)),
        }
    }

    /// Gruvbox Dark theme
    pub fn gruvbox_dark() -> Self {
        Self {
            name: "gruvbox-dark".to_string(),
            background: Color::Rgb(40, 40, 40),      // #282828
            foreground: Color::Rgb(235, 219, 178),    // #ebdbb2
            primary: Color::Rgb(131, 165, 152),       // #83a598
            secondary: Color::Rgb(250, 189, 47),      // #fabd2f
            accent: Color::Rgb(211, 134, 155),        // #d3869b
            error: Color::Rgb(251, 73, 52),           // #fb4934
            warning: Color::Rgb(250, 189, 47),        // #fabd2f
            success: Color::Rgb(184, 187, 38),        // #b8bb26
            border: Color::Rgb(102, 92, 84),          // #665c54
            selection: Style::default()
                .bg(Color::Rgb(80, 73, 69))
                .add_modifier(Modifier::BOLD),
            title: Style::default()
                .fg(Color::Rgb(131, 165, 152))
                .add_modifier(Modifier::BOLD),
            text: Style::default().fg(Color::Rgb(235, 219, 178)),
            link: Style::default()
                .fg(Color::Rgb(131, 165, 152))
                .add_modifier(Modifier::UNDERLINED),
            tag: Style::default().fg(Color::Rgb(211, 134, 155)),
            heading: Style::default()
                .fg(Color::Rgb(250, 189, 47))
                .add_modifier(Modifier::BOLD),
            code: Style::default().fg(Color::Rgb(184, 187, 38)),
            blockquote: Style::default().fg(Color::Rgb(189, 174, 147)),
        }
    }
}
