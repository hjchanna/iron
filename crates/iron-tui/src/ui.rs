use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List, ListItem, Paragraph, Tabs},
    Frame,
};

use crate::app::{ActivityBarItem, App, BottomPanelTab, FocusArea, RightSidebarTab};
use crate::colors;
use crate::mouse::LayoutAreas;

const GAP: u16 = 1;

pub fn draw(f: &mut Frame, app: &App) -> LayoutAreas {
    let _area = f.area();
    let mut layout_areas = LayoutAreas::new();
    let area = f.area();

    // Main layout with gaps
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),    // Content
            Constraint::Length(1), // Status bar
        ])
        .split(area);

    let content_area = main_chunks[0];
    let status_area = main_chunks[1];

    // Draw gap at top
    draw_gap(f, Rect::new(content_area.x, content_area.y, content_area.width, GAP));

    // Content layout
    let content_inner = Rect::new(
        content_area.x,
        content_area.y + GAP,
        content_area.width,
        content_area.height - GAP,
    );

    let content_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(get_content_constraints(app))
        .split(content_inner);

    let mut chunk_index = 0;

    // Activity bar
    draw_activity_bar(f, app, content_chunks[chunk_index]);
    layout_areas.activity_bar = content_chunks[chunk_index];
    chunk_index += 1;

    // Left sidebar
    if app.layout.left_sidebar_visible {
        if chunk_index > 1 {
            draw_gap(f, Rect::new(
                content_chunks[chunk_index].x - GAP,
                content_chunks[chunk_index].y,
                GAP,
                content_chunks[chunk_index].height,
            ));
        }
        draw_left_sidebar(f, app, content_chunks[chunk_index]);
        layout_areas.left_sidebar = content_chunks[chunk_index];
        chunk_index += 1;
    }

    // Center area
    let center_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(get_center_constraints(app))
        .split(content_chunks[chunk_index]);

    // Editor
    draw_editor_area(f, app, center_chunks[0]);
    layout_areas.editor = center_chunks[0];
    layout_areas.tab_bar = Rect::new(center_chunks[0].x, center_chunks[0].y, center_chunks[0].width, 1);
    layout_areas.breadcrumbs = Rect::new(center_chunks[0].x, center_chunks[0].y + 1, center_chunks[0].width, 1);

    // Bottom panel
    if app.layout.bottom_panel_visible && center_chunks.len() > 1 {
        draw_gap(f, Rect::new(
            center_chunks[1].x,
            center_chunks[1].y - GAP,
            center_chunks[1].width,
            GAP,
        ));
        draw_bottom_panel(f, app, center_chunks[1]);
        layout_areas.bottom_panel = center_chunks[1];
    }

    chunk_index += 1;

    // Right sidebar
    if app.layout.right_sidebar_visible {
        draw_gap(f, Rect::new(
            content_chunks[chunk_index].x - GAP,
            content_chunks[chunk_index].y,
            GAP,
            content_chunks[chunk_index].height,
        ));
        draw_right_sidebar(f, app, content_chunks[chunk_index]);
        layout_areas.right_sidebar = content_chunks[chunk_index];
    }

    // Status bar
    draw_status_bar(f, app, status_area);
    layout_areas.status_bar = status_area;

    layout_areas

    // Update layout areas for mouse hit testing
    // Note: This is a bit of a hack since we can't mutate app directly
    // In a real app, you'd use interior mutality or a separate state
}

fn draw_gap(f: &mut Frame, area: Rect) {
    let gap = Block::default().style(Style::default().bg(colors::CRUST));
    f.render_widget(gap, area);
}

fn get_content_constraints(app: &App) -> Vec<Constraint> {
    let mut constraints = vec![Constraint::Length(3)]; // Activity bar

    if app.layout.left_sidebar_visible {
        constraints.push(Constraint::Length(app.layout.left_sidebar_width));
    }

    constraints.push(Constraint::Min(40)); // Editor

    if app.layout.right_sidebar_visible {
        constraints.push(Constraint::Length(app.layout.right_sidebar_width));
    }

    constraints
}

fn get_center_constraints(app: &App) -> Vec<Constraint> {
    if app.layout.bottom_panel_visible {
        vec![
            Constraint::Min(10),
            Constraint::Length(app.layout.bottom_panel_height),
        ]
    } else {
        vec![Constraint::Min(10)]
    }
}

fn is_focused(app: &App, area: FocusArea) -> bool {
    app.layout.focus == area
}

fn focus_style(app: &App, area: FocusArea) -> Style {
    if is_focused(app, area) {
        Style::default().bg(colors::SURFACE0)
    } else {
        Style::default().bg(colors::MANTLE)
    }
}

fn draw_activity_bar(f: &mut Frame, app: &App, area: Rect) {
    let bg_color = if is_focused(app, FocusArea::ActivityBar) {
        colors::SURFACE0
    } else {
        colors::CRUST
    };

    let items = vec![
        ("E", ActivityBarItem::Explorer),
        ("S", ActivityBarItem::Search),
        ("G", ActivityBarItem::Graph),
        ("T", ActivityBarItem::Tags),
        ("O", ActivityBarItem::Outline),
        ("P", ActivityBarItem::Plugins),
    ];

    let mut lines: Vec<Line> = Vec::new();

    for (key, item) in &items {
        let is_selected = app.layout.activity_bar == *item;
        let is_hovered = false; // TODO: Track hover state

        let style = if is_selected {
            Style::default()
                .fg(colors::MAUVE)
                .bg(colors::SURFACE1)
                .add_modifier(Modifier::BOLD)
        } else if is_hovered {
            Style::default().fg(colors::TEXT).bg(colors::SURFACE0)
        } else {
            Style::default().fg(colors::OVERLAY1).bg(bg_color)
        };

        lines.push(Line::from(vec![
            Span::styled(format!(" {} ", key), style),
        ]));
    }

    let block = Block::default()
        .style(Style::default().bg(bg_color));

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}

fn draw_left_sidebar(f: &mut Frame, app: &App, area: Rect) {
    let bg_color = if is_focused(app, FocusArea::LeftSidebar) {
        colors::BASE
    } else {
        colors::MANTLE
    };

    match app.layout.activity_bar {
        ActivityBarItem::Explorer => draw_file_explorer(f, app, area, bg_color),
        ActivityBarItem::Search => draw_search_panel(f, app, area, bg_color),
        ActivityBarItem::Graph => draw_graph_panel(f, app, area, bg_color),
        ActivityBarItem::Tags => draw_tags_panel(f, app, area, bg_color),
        ActivityBarItem::Outline => draw_outline_panel(f, app, area, bg_color),
        ActivityBarItem::Plugins => draw_plugins_panel(f, app, area, bg_color),
    }
}

fn draw_file_explorer(f: &mut Frame, app: &App, area: Rect, bg_color: Color) {
    let items: Vec<ListItem> = app
        .vault
        .notes
        .iter()
        .enumerate()
        .map(|(i, note)| {
            let is_selected = i == app.layout.explorer_selected;
            let style = if is_selected {
                Style::default()
                    .fg(colors::TEXT)
                    .bg(colors::SURFACE1)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors::TEXT).bg(bg_color)
            };

            let prefix = if is_selected { "▸ " } else { "  " };
            ListItem::new(format!("{}{}", prefix, note.title)).style(style)
        })
        .collect();

    let header = Line::from(vec![
        Span::styled("  EXPLORER", Style::default().fg(colors::OVERLAY1).add_modifier(Modifier::BOLD)),
    ]);

    let list = List::new(items).block(
        Block::default()
            .title(header)
            .style(Style::default().bg(bg_color)),
    );

    f.render_widget(list, area);
}

fn draw_search_panel(f: &mut Frame, _app: &App, area: Rect, bg_color: Color) {
    let content = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  Search: ", Style::default().fg(colors::OVERLAY1)),
            Span::styled("█", Style::default().fg(colors::TEXT)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Type to search...", Style::default().fg(colors::OVERLAY0)),
        ]),
    ];

    let paragraph = Paragraph::new(content).block(
        Block::default()
            .title(Line::from(vec![
                Span::styled("  SEARCH", Style::default().fg(colors::OVERLAY1).add_modifier(Modifier::BOLD)),
            ]))
            .style(Style::default().bg(bg_color)),
    );

    f.render_widget(paragraph, area);
}

fn draw_graph_panel(f: &mut Frame, app: &App, area: Rect, bg_color: Color) {
    let mut lines: Vec<Line> = Vec::new();

    if let Some(note) = app.active_note() {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled(
                format!("  [{}]", note.title),
                Style::default().fg(colors::GREEN).add_modifier(Modifier::BOLD),
            ),
        ]));
        lines.push(Line::from(""));

        if !note.links.is_empty() {
            lines.push(Line::from(vec![
                Span::styled("  Links:", Style::default().fg(colors::YELLOW)),
            ]));
            for link in &note.links {
                let style = if app.vault.find_by_title(&link.target).is_some() {
                    Style::default().fg(colors::BLUE)
                } else {
                    Style::default().fg(colors::RED)
                };
                lines.push(Line::from(vec![
                    Span::raw("    ├─ "),
                    Span::styled(&link.target, style),
                ]));
            }
            lines.push(Line::from(""));
        }

        let backlinks = app.vault.backlinks_to(&note.title);
        if !backlinks.is_empty() {
            lines.push(Line::from(vec![
                Span::styled("  Backlinks:", Style::default().fg(colors::YELLOW)),
            ]));
            for bl in &backlinks {
                lines.push(Line::from(vec![
                    Span::raw("    ├─ "),
                    Span::styled(&bl.title, Style::default().fg(colors::PINK)),
                ]));
            }
        }
    } else {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("  Select a note", Style::default().fg(colors::OVERLAY0)),
        ]));
    }

    let paragraph = Paragraph::new(lines).block(
        Block::default()
            .title(Line::from(vec![
                Span::styled("  GRAPH", Style::default().fg(colors::OVERLAY1).add_modifier(Modifier::BOLD)),
            ]))
            .style(Style::default().bg(bg_color)),
    );

    f.render_widget(paragraph, area);
}

fn draw_tags_panel(f: &mut Frame, app: &App, area: Rect, bg_color: Color) {
    let mut tags: Vec<String> = Vec::new();

    for note in &app.vault.notes {
        for tag in &note.tags {
            if !tags.contains(&tag.name) {
                tags.push(tag.name.clone());
            }
        }
    }

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    if tags.is_empty() {
        lines.push(Line::from(vec![
            Span::styled("  No tags found", Style::default().fg(colors::OVERLAY0)),
        ]));
    } else {
        for tag in &tags {
            let count = app
                .vault
                .notes
                .iter()
                .filter(|n| n.tags.iter().any(|t| t.name == *tag))
                .count();

            lines.push(Line::from(vec![
                Span::styled(format!("  #{}", tag), Style::default().fg(colors::PINK)),
                Span::styled(format!(" ({})", count), Style::default().fg(colors::OVERLAY0)),
            ]));
        }
    }

    let paragraph = Paragraph::new(lines).block(
        Block::default()
            .title(Line::from(vec![
                Span::styled("  TAGS", Style::default().fg(colors::OVERLAY1).add_modifier(Modifier::BOLD)),
            ]))
            .style(Style::default().bg(bg_color)),
    );

    f.render_widget(paragraph, area);
}

fn draw_outline_panel(f: &mut Frame, app: &App, area: Rect, bg_color: Color) {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    if let Some(note) = app.active_note() {
        for line in note.content.lines() {
            if line.starts_with("# ") {
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("  {}", line),
                        Style::default().fg(colors::SKY).add_modifier(Modifier::BOLD),
                    ),
                ]));
            } else if line.starts_with("## ") {
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("    {}", line),
                        Style::default().fg(colors::BLUE),
                    ),
                ]));
            } else if line.starts_with("### ") {
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("      {}", line),
                        Style::default().fg(colors::MAUVE),
                    ),
                ]));
            }
        }
    } else {
        lines.push(Line::from(vec![
            Span::styled("  No note selected", Style::default().fg(colors::OVERLAY0)),
        ]));
    }

    let paragraph = Paragraph::new(lines).block(
        Block::default()
            .title(Line::from(vec![
                Span::styled("  OUTLINE", Style::default().fg(colors::OVERLAY1).add_modifier(Modifier::BOLD)),
            ]))
            .style(Style::default().bg(bg_color)),
    );

    f.render_widget(paragraph, area);
}

fn draw_plugins_panel(f: &mut Frame, _app: &App, area: Rect, bg_color: Color) {
    let content = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  Installed Plugins", Style::default().fg(colors::YELLOW).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  No plugins installed", Style::default().fg(colors::OVERLAY0)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  WASM plugins coming soon...", Style::default().fg(colors::OVERLAY0)),
        ]),
    ];

    let paragraph = Paragraph::new(content).block(
        Block::default()
            .title(Line::from(vec![
                Span::styled("  PLUGINS", Style::default().fg(colors::OVERLAY1).add_modifier(Modifier::BOLD)),
            ]))
            .style(Style::default().bg(bg_color)),
    );

    f.render_widget(paragraph, area);
}

fn draw_editor_area(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Tabs
            Constraint::Length(1), // Breadcrumbs
            Constraint::Min(1),   // Editor content
        ])
        .split(area);

    draw_tabs(f, app, chunks[0]);
    draw_breadcrumbs(f, app, chunks[1]);
    draw_editor_content(f, app, chunks[2]);
}

fn draw_tabs(f: &mut Frame, app: &App, area: Rect) {
    let tab_titles: Vec<Line> = app
        .layout
        .open_tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            let is_active = i == app.layout.active_tab;
            let style = if is_active {
                Style::default()
                    .fg(colors::TEXT)
                    .bg(colors::BASE)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors::OVERLAY0).bg(colors::MANTLE)
            };

            Line::from(vec![
                Span::styled(format!(" {} ", tab.title), style),
            ])
        })
        .collect();

    let tabs = Tabs::new(tab_titles)
        .select(app.layout.active_tab)
        .style(Style::default().bg(colors::MANTLE));

    f.render_widget(tabs, area);
}

fn draw_breadcrumbs(f: &mut Frame, app: &App, area: Rect) {
    let breadcrumb = if let Some(tab) = app.active_tab() {
        let folder = tab
            .path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|f| f.to_str())
            .unwrap_or("vault");

        let line_count = app
            .active_note()
            .map(|n| n.content.lines().count())
            .unwrap_or(0);

        format!("  {} › {} · {} lines", folder, tab.title, line_count)
    } else {
        "  No file open".to_string()
    };

    let paragraph = Paragraph::new(Line::from(vec![
        Span::styled(breadcrumb, Style::default().fg(colors::OVERLAY0)),
    ]))
    .style(Style::default().bg(colors::MANTLE));

    f.render_widget(paragraph, area);
}

fn draw_editor_content(f: &mut Frame, app: &App, area: Rect) {
    let bg_color = if is_focused(app, FocusArea::Editor) {
        colors::BASE
    } else {
        colors::MANTLE
    };

    if let Some(note) = app.active_note() {
        let scroll_y = app.layout.editor_scroll_y as usize;

        let content_lines: Vec<Line> = note
            .content
            .lines()
            .enumerate()
            .map(|(i, line)| {
                let line_num = format!("{:>4} │ ", i + 1);
                let mut spans = vec![
                    Span::styled(line_num, Style::default().fg(colors::SURFACE2)),
                ];

                // Syntax highlighting
                if line.starts_with("# ") {
                    spans.push(Span::styled(
                        line.to_string(),
                        Style::default().fg(colors::SKY).add_modifier(Modifier::BOLD),
                    ));
                } else if line.starts_with("## ") {
                    spans.push(Span::styled(
                        line.to_string(),
                        Style::default().fg(colors::BLUE).add_modifier(Modifier::BOLD),
                    ));
                } else if line.starts_with("### ") {
                    spans.push(Span::styled(
                        line.to_string(),
                        Style::default().fg(colors::MAUVE).add_modifier(Modifier::BOLD),
                    ));
                } else if line.starts_with("- [ ] ") || line.starts_with("- [x] ") {
                    spans.push(Span::styled(
                        line.to_string(),
                        Style::default().fg(colors::GREEN),
                    ));
                } else if line.starts_with("> ") {
                    spans.push(Span::styled(
                        line.to_string(),
                        Style::default().fg(colors::YELLOW),
                    ));
                } else if line.starts_with("```") {
                    spans.push(Span::styled(
                        line.to_string(),
                        Style::default().fg(colors::RED),
                    ));
                } else {
                    let parts = highlight_wiki_links(line);
                    spans.extend(parts);
                }

                Line::from(spans)
            })
            .collect();

        let editor = Paragraph::new(content_lines)
            .style(Style::default().bg(bg_color))
            .scroll((scroll_y as u16, 0));

        f.render_widget(editor, area);
    } else {
        let welcome = vec![
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "  Welcome to Iron",
                    Style::default()
                        .fg(colors::MAUVE)
                        .add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("  ", Style::default()),
                Span::styled("Terminal Knowledge Base", Style::default().fg(colors::OVERLAY1)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("  Quick Start:", Style::default().fg(colors::YELLOW)),
            ]),
            Line::from(vec![
                Span::styled("    Alt+1", Style::default().fg(colors::GREEN)),
                Span::styled("  Focus explorer", Style::default().fg(colors::OVERLAY1)),
            ]),
            Line::from(vec![
                Span::styled("    Alt+2", Style::default().fg(colors::GREEN)),
                Span::styled("  Focus editor", Style::default().fg(colors::OVERLAY1)),
            ]),
            Line::from(vec![
                Span::styled("    Alt+B", Style::default().fg(colors::GREEN)),
                Span::styled("  Toggle left sidebar", Style::default().fg(colors::OVERLAY1)),
            ]),
            Line::from(vec![
                Span::styled("    Alt+R", Style::default().fg(colors::GREEN)),
                Span::styled("  Toggle right sidebar", Style::default().fg(colors::OVERLAY1)),
            ]),
            Line::from(vec![
                Span::styled("    Alt+J", Style::default().fg(colors::GREEN)),
                Span::styled("  Toggle bottom panel", Style::default().fg(colors::OVERLAY1)),
            ]),
            Line::from(vec![
                Span::styled("    Alt+Q", Style::default().fg(colors::GREEN)),
                Span::styled("  Quit", Style::default().fg(colors::OVERLAY1)),
            ]),
        ];

        let paragraph = Paragraph::new(welcome).style(Style::default().bg(bg_color));

        f.render_widget(paragraph, area);
    }
}

fn draw_right_sidebar(f: &mut Frame, app: &App, area: Rect) {
    let bg_color = if is_focused(app, FocusArea::RightSidebar) {
        colors::BASE
    } else {
        colors::MANTLE
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1)])
        .split(area);

    // Tab bar
    let tab_titles = vec!["Backlinks", "Tags", "Outline", "Properties"];
    let selected_tab = match app.layout.right_sidebar_tab {
        RightSidebarTab::Backlinks => 0,
        RightSidebarTab::Tags => 1,
        RightSidebarTab::Outline => 2,
        RightSidebarTab::Properties => 3,
    };

    let tabs: Vec<Span> = tab_titles
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let style = if i == selected_tab {
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors::OVERLAY0)
            };
            Span::styled(format!(" {} ", title), style)
        })
        .collect();

    let tab_line = Line::from(tabs);
    let tab_paragraph = Paragraph::new(tab_line).style(Style::default().bg(bg_color));
    f.render_widget(tab_paragraph, chunks[0]);

    // Content
    match app.layout.right_sidebar_tab {
        RightSidebarTab::Backlinks => draw_backlinks_content(f, app, chunks[1], bg_color),
        RightSidebarTab::Tags => draw_tags_content(f, app, chunks[1], bg_color),
        RightSidebarTab::Outline => draw_outline_content(f, app, chunks[1], bg_color),
        RightSidebarTab::Properties => draw_properties_content(f, app, chunks[1], bg_color),
    }
}

fn draw_backlinks_content(f: &mut Frame, app: &App, area: Rect, bg_color: Color) {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    if let Some(note) = app.active_note() {
        let backlinks = app.vault.backlinks_to(&note.title);

        if backlinks.is_empty() {
            lines.push(Line::from(vec![
                Span::styled("  No backlinks", Style::default().fg(colors::OVERLAY0)),
            ]));
        } else {
            for bl in &backlinks {
                lines.push(Line::from(vec![
                    Span::styled(format!("  • {}", bl.title), Style::default().fg(colors::BLUE)),
                ]));
            }
        }
    } else {
        lines.push(Line::from(vec![
            Span::styled("  No note selected", Style::default().fg(colors::OVERLAY0)),
        ]));
    }

    let paragraph = Paragraph::new(lines).style(Style::default().bg(bg_color));
    f.render_widget(paragraph, area);
}

fn draw_tags_content(f: &mut Frame, app: &App, area: Rect, bg_color: Color) {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    if let Some(note) = app.active_note() {
        if note.tags.is_empty() {
            lines.push(Line::from(vec![
                Span::styled("  No tags", Style::default().fg(colors::OVERLAY0)),
            ]));
        } else {
            for tag in &note.tags {
                lines.push(Line::from(vec![
                    Span::styled(format!("  #{}", tag.name), Style::default().fg(colors::PINK)),
                ]));
            }
        }
    } else {
        lines.push(Line::from(vec![
            Span::styled("  No note selected", Style::default().fg(colors::OVERLAY0)),
        ]));
    }

    let paragraph = Paragraph::new(lines).style(Style::default().bg(bg_color));
    f.render_widget(paragraph, area);
}

fn draw_outline_content(f: &mut Frame, app: &App, area: Rect, bg_color: Color) {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    if let Some(note) = app.active_note() {
        let mut found = false;
        for line in note.content.lines() {
            if line.starts_with("# ") {
                found = true;
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("  {}", line),
                        Style::default().fg(colors::SKY).add_modifier(Modifier::BOLD),
                    ),
                ]));
            } else if line.starts_with("## ") {
                found = true;
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("    {}", line),
                        Style::default().fg(colors::BLUE),
                    ),
                ]));
            } else if line.starts_with("### ") {
                found = true;
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("      {}", line),
                        Style::default().fg(colors::MAUVE),
                    ),
                ]));
            }
        }

        if !found {
            lines.push(Line::from(vec![
                Span::styled("  No headings found", Style::default().fg(colors::OVERLAY0)),
            ]));
        }
    } else {
        lines.push(Line::from(vec![
            Span::styled("  No note selected", Style::default().fg(colors::OVERLAY0)),
        ]));
    }

    let paragraph = Paragraph::new(lines).style(Style::default().bg(bg_color));
    f.render_widget(paragraph, area);
}

fn draw_properties_content(f: &mut Frame, app: &App, area: Rect, bg_color: Color) {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    if let Some(note) = app.active_note() {
        lines.push(Line::from(vec![
            Span::styled("  Title: ", Style::default().fg(colors::OVERLAY0)),
            Span::styled(&note.title, Style::default().fg(colors::TEXT)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  Path: ", Style::default().fg(colors::OVERLAY0)),
            Span::styled(
                note.path.display().to_string(),
                Style::default().fg(colors::TEXT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  Size: ", Style::default().fg(colors::OVERLAY0)),
            Span::styled(format!("{} bytes", note.size), Style::default().fg(colors::TEXT)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  Lines: ", Style::default().fg(colors::OVERLAY0)),
            Span::styled(
                note.content.lines().count().to_string(),
                Style::default().fg(colors::TEXT),
            ),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  Links: ", Style::default().fg(colors::OVERLAY0)),
            Span::styled(note.links.len().to_string(), Style::default().fg(colors::TEXT)),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  Tags: ", Style::default().fg(colors::OVERLAY0)),
            Span::styled(note.tags.len().to_string(), Style::default().fg(colors::TEXT)),
        ]));
    } else {
        lines.push(Line::from(vec![
            Span::styled("  No note selected", Style::default().fg(colors::OVERLAY0)),
        ]));
    }

    let paragraph = Paragraph::new(lines).style(Style::default().bg(bg_color));
    f.render_widget(paragraph, area);
}

fn draw_bottom_panel(f: &mut Frame, app: &App, area: Rect) {
    let bg_color = if is_focused(app, FocusArea::BottomPanel) {
        colors::BASE
    } else {
        colors::MANTLE
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(1)])
        .split(area);

    // Tab bar
    let tab_titles = vec!["Terminal", "Search", "Logs", "Problems"];
    let selected_tab = match app.layout.bottom_panel_tab {
        BottomPanelTab::Terminal => 0,
        BottomPanelTab::Search => 1,
        BottomPanelTab::Logs => 2,
        BottomPanelTab::Problems => 3,
    };

    let tabs: Vec<Span> = tab_titles
        .iter()
        .enumerate()
        .map(|(i, title)| {
            let style = if i == selected_tab {
                Style::default()
                    .fg(colors::TEXT)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(colors::OVERLAY0)
            };
            Span::styled(format!(" {} ", title), style)
        })
        .collect();

    let tab_line = Line::from(tabs);
    let tab_paragraph = Paragraph::new(tab_line).style(Style::default().bg(bg_color));
    f.render_widget(tab_paragraph, chunks[0]);

    // Content
    match app.layout.bottom_panel_tab {
        BottomPanelTab::Terminal => draw_terminal_content(f, chunks[1], bg_color),
        BottomPanelTab::Search => draw_search_results_content(f, app, chunks[1], bg_color),
        BottomPanelTab::Logs => draw_logs_content(f, app, chunks[1], bg_color),
        BottomPanelTab::Problems => draw_problems_content(f, chunks[1], bg_color),
    }
}

fn draw_terminal_content(f: &mut Frame, area: Rect, bg_color: Color) {
    let content = vec![
        Line::from(vec![
            Span::styled("  $ ", Style::default().fg(colors::GREEN)),
            Span::styled("█", Style::default().fg(colors::TEXT)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "  Terminal integration coming soon...",
                Style::default().fg(colors::OVERLAY0),
            ),
        ]),
    ];

    let paragraph = Paragraph::new(content).style(Style::default().bg(bg_color));
    f.render_widget(paragraph, area);
}

fn draw_search_results_content(f: &mut Frame, _app: &App, area: Rect, bg_color: Color) {
    let content = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  No search results", Style::default().fg(colors::OVERLAY0)),
        ]),
    ];

    let paragraph = Paragraph::new(content).style(Style::default().bg(bg_color));
    f.render_widget(paragraph, area);
}

fn draw_logs_content(f: &mut Frame, app: &App, area: Rect, bg_color: Color) {
    let spinner = if app.layout.is_loading {
        app.get_spinner()
    } else {
        " "
    };

    let content = vec![
        Line::from(vec![
            Span::styled(format!("  {} ", spinner), Style::default().fg(colors::GREEN)),
            Span::styled("[INFO]", Style::default().fg(colors::GREEN)),
            Span::styled(" Iron started", Style::default().fg(colors::TEXT)),
        ]),
    ];

    let paragraph = Paragraph::new(content).style(Style::default().bg(bg_color));
    f.render_widget(paragraph, area);
}

fn draw_problems_content(f: &mut Frame, area: Rect, bg_color: Color) {
    let content = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  No problems detected", Style::default().fg(colors::OVERLAY0)),
        ]),
    ];

    let paragraph = Paragraph::new(content).style(Style::default().bg(bg_color));
    f.render_widget(paragraph, area);
}

fn draw_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let focus_name = match app.layout.focus {
        FocusArea::ActivityBar => "ACTIVITY",
        FocusArea::LeftSidebar => "EXPLORER",
        FocusArea::Editor => "EDITOR",
        FocusArea::RightSidebar => "SIDEBAR",
        FocusArea::BottomPanel => "PANEL",
    };

    let tab_info = if !app.layout.open_tabs.is_empty() {
        format!(
            "Tab {}/{}",
            app.layout.active_tab + 1,
            app.layout.open_tabs.len()
        )
    } else {
        "No tabs".to_string()
    };

    let note_info = if app.active_note().is_some() {
        let y = app.layout.editor_scroll_y as usize;
        format!("Ln {}, Col {}", y + 1, 1)
    } else {
        String::new()
    };

    let status_text = format!(
        " {} │ {} │ {} │ {} │ Alt+H: Help │ Alt+Q: Quit ",
        focus_name, app.layout.status_message, tab_info, note_info
    );

    let status = Paragraph::new(Line::from(vec![
        Span::styled(
            status_text,
            Style::default().fg(colors::CRUST).bg(colors::MAUVE),
        ),
    ]));

    f.render_widget(status, area);
}

fn highlight_wiki_links(line: &str) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '[' {
            if let Some(&next) = chars.peek() {
                if next == '[' {
                    chars.next();
                    if !current.is_empty() {
                        spans.push(Span::raw(current.clone()));
                        current.clear();
                    }

                    let mut link_text = String::new();
                    let mut found_close = false;
                    while let Some(c) = chars.next() {
                        if c == ']' {
                            if let Some(&next) = chars.peek() {
                                if next == ']' {
                                    chars.next();
                                    found_close = true;
                                    break;
                                }
                            }
                        }
                        link_text.push(c);
                    }

                    if found_close {
                        spans.push(Span::styled(
                            format!("[[{}]]", link_text),
                            Style::default()
                                .fg(colors::BLUE)
                                .add_modifier(Modifier::UNDERLINED),
                        ));
                    } else {
                        spans.push(Span::raw(format!("[[{}", link_text)));
                    }
                    continue;
                }
            }
        }
        current.push(c);
    }

    if !current.is_empty() {
        spans.push(Span::raw(current));
    }

    spans
}
