use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::PathBuf;

use iron_core::Vault;

use crate::event::{Event, EventHandler};
use crate::mouse::{Area, MouseAction, MouseState, LayoutAreas};
use crate::colors::ColorScheme;
use ratatui::layout::Rect;
use std::time::Duration;

/// Main application state
pub struct App {
    pub running: bool,
    pub vault: Vault,
    pub colors: ColorScheme,
    pub events: EventHandler,
    pub layout: LayoutState,
    pub mouse: MouseState,
    pub layout_areas: LayoutAreas,
    pub spinner_frame: usize,
    pub scroll_target: f64,
    pub scroll_velocity: f64,
}

/// Layout state
pub struct LayoutState {
    pub focus: FocusArea,
    pub activity_bar: ActivityBarItem,
    pub left_sidebar_visible: bool,
    pub right_sidebar_visible: bool,
    pub bottom_panel_visible: bool,
    pub bottom_panel_tab: BottomPanelTab,
    pub right_sidebar_tab: RightSidebarTab,
    pub open_tabs: Vec<EditorTab>,
    pub active_tab: usize,
    pub explorer_selected: usize,
    pub explorer_scroll: usize,
    pub editor_scroll_y: f64,
    pub editor_scroll_x: f64,
    pub bottom_panel_height: u16,
    pub left_sidebar_width: u16,
    pub right_sidebar_width: u16,
    pub status_message: String,
    pub is_loading: bool,
    pub focus_transition: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FocusArea {
    ActivityBar,
    LeftSidebar,
    Editor,
    RightSidebar,
    BottomPanel,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ActivityBarItem {
    Explorer,
    Search,
    Graph,
    Tags,
    Outline,
    Plugins,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BottomPanelTab {
    Terminal,
    Search,
    Logs,
    Problems,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RightSidebarTab {
    Backlinks,
    Tags,
    Outline,
    Properties,
}

#[derive(Debug, Clone)]
pub struct EditorTab {
    pub title: String,
    pub path: PathBuf,
    pub note_index: usize,
}

impl App {
    pub fn new(vault: Vault) -> Self {
        let note_count = vault.notes.len();
        let first_tab = if note_count > 0 {
            Some(EditorTab {
                title: vault.notes[0].title.clone(),
                path: vault.notes[0].path.clone(),
                note_index: 0,
            })
        } else {
            None
        };

        let mut open_tabs = Vec::new();
        if let Some(tab) = first_tab {
            open_tabs.push(tab);
        }

        Self {
            running: true,
            vault,
            colors: ColorScheme::default(),
            events: EventHandler::new(Duration::from_millis(16)), // ~60fps
            layout: LayoutState {
                focus: FocusArea::LeftSidebar,
                activity_bar: ActivityBarItem::Explorer,
                left_sidebar_visible: true,
                right_sidebar_visible: true,
                bottom_panel_visible: false,
                bottom_panel_tab: BottomPanelTab::Terminal,
                right_sidebar_tab: RightSidebarTab::Backlinks,
                open_tabs,
                active_tab: 0,
                explorer_selected: 0,
                explorer_scroll: 0,
                editor_scroll_y: 0.0,
                editor_scroll_x: 0.0,
                bottom_panel_height: 12,
                left_sidebar_width: 28,
                right_sidebar_width: 28,
                status_message: format!("{} notes loaded", note_count),
                is_loading: false,
                focus_transition: 1.0,
            },
            mouse: MouseState::new(),
            layout_areas: LayoutAreas::new(),
            spinner_frame: 0,
            scroll_target: 0.0,
            scroll_velocity: 0.0,
        }
    }

    pub fn active_tab(&self) -> Option<&EditorTab> {
        self.layout.open_tabs.get(self.layout.active_tab)
    }

    pub fn active_note(&self) -> Option<&iron_core::Note> {
        self.active_tab()
            .and_then(|tab| self.vault.notes.get(tab.note_index))
    }

    pub fn open_note(&mut self, note_index: usize) {
        if let Some(tab_index) = self
            .layout
            .open_tabs
            .iter()
            .position(|t| t.note_index == note_index)
        {
            self.layout.active_tab = tab_index;
        } else {
            let note = &self.vault.notes[note_index];
            let tab = EditorTab {
                title: note.title.clone(),
                path: note.path.clone(),
                note_index,
            };
            self.layout.open_tabs.push(tab);
            self.layout.active_tab = self.layout.open_tabs.len() - 1;
        }
        self.layout.focus = FocusArea::Editor;
        self.layout.editor_scroll_y = 0.0;
        self.scroll_target = 0.0;
    }

    pub fn close_tab(&mut self, index: usize) {
        if index < self.layout.open_tabs.len() {
            self.layout.open_tabs.remove(index);
            if self.layout.active_tab >= self.layout.open_tabs.len() {
                self.layout.active_tab = self.layout.open_tabs.len().saturating_sub(1);
            }
        }
    }

    pub fn update_animations(&mut self) {
        // Smooth focus transition
        if self.layout.focus_transition < 1.0 {
            self.layout.focus_transition = (self.layout.focus_transition + 0.1).min(1.0);
        }

        // Smooth scrolling
        let scroll_diff = self.scroll_target - self.layout.editor_scroll_y;
        if scroll_diff.abs() > 0.1 {
            self.layout.editor_scroll_y += scroll_diff * 0.3;
            self.scroll_velocity = scroll_diff * 0.3;
        } else {
            self.layout.editor_scroll_y = self.scroll_target;
            self.scroll_velocity = 0.0;
        }

        // Spinner animation
        self.spinner_frame = (self.spinner_frame + 1) % 10;
    }

    pub fn get_spinner(&self) -> &str {
        const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
        FRAMES[self.spinner_frame]
    }

    pub fn update_layout_areas(&mut self, terminal_width: u16, terminal_height: u16) {
        let gap: u16 = 1;
        let content_height = terminal_height - 1; // Status bar
        let content_y = gap;

        let mut x = 0;

        // Activity bar (3 wide)
        self.layout_areas.activity_bar = Rect::new(x, content_y, 3, content_height - gap);
        x += 3;

        // Left sidebar
        if self.layout.left_sidebar_visible {
            self.layout_areas.left_sidebar = Rect::new(x, content_y, self.layout.left_sidebar_width, content_height - gap);
            x += self.layout.left_sidebar_width + gap;
        }

        // Center area
        let center_width = terminal_width - x - if self.layout.right_sidebar_visible { self.layout.right_sidebar_width + gap } else { 0 };
        let center_area = Rect::new(x, content_y, center_width, content_height - gap);

        // Editor and bottom panel
        if self.layout.bottom_panel_visible {
            let editor_height = center_area.height - self.layout.bottom_panel_height - gap;
            self.layout_areas.editor = Rect::new(center_area.x, center_area.y, center_area.width, editor_height);
            self.layout_areas.bottom_panel = Rect::new(center_area.x, center_area.y + editor_height + gap, center_area.width, self.layout.bottom_panel_height);
        } else {
            self.layout_areas.editor = center_area;
        }

        // Tab bar and breadcrumbs (inside editor area)
        self.layout_areas.tab_bar = Rect::new(self.layout_areas.editor.x, self.layout_areas.editor.y, self.layout_areas.editor.width, 1);
        self.layout_areas.breadcrumbs = Rect::new(self.layout_areas.editor.x, self.layout_areas.editor.y + 1, self.layout_areas.editor.width, 1);

        x += center_width + gap;

        // Right sidebar
        if self.layout.right_sidebar_visible {
            self.layout_areas.right_sidebar = Rect::new(x, content_y, self.layout.right_sidebar_width, content_height - gap);
        }

        // Status bar
        self.layout_areas.status_bar = Rect::new(0, terminal_height - 1, terminal_width, 1);
    }

    pub fn handle_event(&mut self, event: Event) -> Result<()> {
        match event {
            Event::Tick => {
                self.update_animations();
            }
            Event::Key(key_event) => {
                self.handle_key_event(key_event)?;
            }
            Event::Mouse(mouse_event) => {
                let action = self.mouse.handle_mouse_event(mouse_event, &self.layout_areas);
                self.handle_mouse_action(action)?;
            }
            Event::Resize(_w, _h) => {
                self.layout.bottom_panel_height = self.layout.bottom_panel_height.min(_h / 3);
            }
        }
        Ok(())
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> Result<()> {
        // Ctrl-based keybindings
        match (key.modifiers, key.code) {
            // Quit
            (KeyModifiers::CONTROL, KeyCode::Char('q')) => {
                self.running = false;
                return Ok(());
            }
            // Toggle left sidebar
            (KeyModifiers::CONTROL, KeyCode::Char('b')) => {
                self.layout.left_sidebar_visible = !self.layout.left_sidebar_visible;
                return Ok(());
            }
            // Toggle right sidebar
            (KeyModifiers::CONTROL, KeyCode::Char('r')) => {
                self.layout.right_sidebar_visible = !self.layout.right_sidebar_visible;
                return Ok(());
            }
            // Toggle bottom panel
            (KeyModifiers::CONTROL, KeyCode::Char('j')) => {
                self.layout.bottom_panel_visible = !self.layout.bottom_panel_visible;
                return Ok(());
            }
            // Focus activity bar
            (KeyModifiers::CONTROL, KeyCode::Char('0')) => {
                self.layout.focus = FocusArea::ActivityBar;
                self.layout.focus_transition = 0.0;
                return Ok(());
            }
            // Focus left sidebar
            (KeyModifiers::CONTROL, KeyCode::Char('1')) => {
                self.layout.focus = FocusArea::LeftSidebar;
                self.layout.left_sidebar_visible = true;
                self.layout.focus_transition = 0.0;
                return Ok(());
            }
            // Focus editor
            (KeyModifiers::CONTROL, KeyCode::Char('2')) => {
                self.layout.focus = FocusArea::Editor;
                self.layout.focus_transition = 0.0;
                return Ok(());
            }
            // Focus right sidebar
            (KeyModifiers::CONTROL, KeyCode::Char('3')) => {
                self.layout.focus = FocusArea::RightSidebar;
                self.layout.right_sidebar_visible = true;
                self.layout.focus_transition = 0.0;
                return Ok(());
            }
            // Focus bottom panel
            (KeyModifiers::CONTROL, KeyCode::Char('4')) => {
                self.layout.focus = FocusArea::BottomPanel;
                self.layout.bottom_panel_visible = true;
                self.layout.focus_transition = 0.0;
                return Ok(());
            }
            // Activity bar quick access
            (KeyModifiers::CONTROL, KeyCode::Char('e')) => {
                self.layout.activity_bar = ActivityBarItem::Explorer;
                self.layout.left_sidebar_visible = true;
                self.layout.focus = FocusArea::LeftSidebar;
                return Ok(());
            }
            (KeyModifiers::CONTROL, KeyCode::Char('s')) => {
                self.layout.activity_bar = ActivityBarItem::Search;
                self.layout.left_sidebar_visible = true;
                self.layout.focus = FocusArea::LeftSidebar;
                return Ok(());
            }
            (KeyModifiers::CONTROL, KeyCode::Char('g')) => {
                self.layout.activity_bar = ActivityBarItem::Graph;
                self.layout.left_sidebar_visible = true;
                self.layout.focus = FocusArea::LeftSidebar;
                return Ok(());
            }
            (KeyModifiers::CONTROL, KeyCode::Char('t')) => {
                self.layout.activity_bar = ActivityBarItem::Tags;
                self.layout.left_sidebar_visible = true;
                self.layout.focus = FocusArea::LeftSidebar;
                return Ok(());
            }
            (KeyModifiers::CONTROL, KeyCode::Char('o')) => {
                self.layout.activity_bar = ActivityBarItem::Outline;
                self.layout.left_sidebar_visible = true;
                self.layout.focus = FocusArea::LeftSidebar;
                return Ok(());
            }
            // Close tab
            (KeyModifiers::CONTROL, KeyCode::Char('w')) => {
                if self.layout.focus == FocusArea::Editor {
                    self.close_tab(self.layout.active_tab);
                }
                return Ok(());
            }
            // Next tab
            (KeyModifiers::CONTROL, KeyCode::Tab) => {
                if !self.layout.open_tabs.is_empty() {
                    self.layout.active_tab =
                        (self.layout.active_tab + 1) % self.layout.open_tabs.len();
                }
                return Ok(());
            }
            // Previous tab
            (KeyModifiers::CONTROL | KeyModifiers::SHIFT, KeyCode::BackTab) => {
                if !self.layout.open_tabs.is_empty() {
                    self.layout.active_tab = if self.layout.active_tab == 0 {
                        self.layout.open_tabs.len() - 1
                    } else {
                        self.layout.active_tab - 1
                    };
                }
                return Ok(());
            }
            // Help
            (KeyModifiers::CONTROL, KeyCode::Char('h')) => {
                self.layout.status_message = "Ctrl+B: Left sidebar | Ctrl+R: Right sidebar | Ctrl+J: Bottom panel | Ctrl+1-4: Focus | Ctrl+Tab: Switch tabs | Ctrl+Q: Quit".to_string();
                return Ok(());
            }
            // Escape to editor
            (KeyModifiers::NONE, KeyCode::Esc) => {
                self.layout.focus = FocusArea::Editor;
                return Ok(());
            }
            _ => {}
        }

        // Focus-specific keybindings
        match self.layout.focus {
            FocusArea::ActivityBar => self.handle_activity_bar_keys(key)?,
            FocusArea::LeftSidebar => self.handle_left_sidebar_keys(key)?,
            FocusArea::Editor => self.handle_editor_keys(key)?,
            FocusArea::RightSidebar => self.handle_right_sidebar_keys(key)?,
            FocusArea::BottomPanel => self.handle_bottom_panel_keys(key)?,
        }
        Ok(())
    }

    fn handle_mouse_action(&mut self, action: MouseAction) -> Result<()> {
        match action {
            MouseAction::Click(area) => {
                match area {
                    Some(Area::ActivityBar) => {
                        self.layout.focus = FocusArea::ActivityBar;
                    }
                    Some(Area::LeftSidebar) => {
                        self.layout.focus = FocusArea::LeftSidebar;
                    }
                    Some(Area::Editor) | Some(Area::TabBar) | Some(Area::Breadcrumbs) => {
                        self.layout.focus = FocusArea::Editor;
                    }
                    Some(Area::RightSidebar) => {
                        self.layout.focus = FocusArea::RightSidebar;
                    }
                    Some(Area::BottomPanel) => {
                        self.layout.focus = FocusArea::BottomPanel;
                    }
                    Some(Area::StatusBar) => {
                        // Could toggle a command palette
                    }
                    _ => {}
                }
            }
            MouseAction::DoubleClick(area) => {
                if let Some(Area::LeftSidebar) = area {
                    if self.layout.activity_bar == ActivityBarItem::Explorer {
                        let note_index = self.layout.explorer_selected;
                        if note_index < self.vault.notes.len() {
                            self.open_note(note_index);
                        }
                    }
                }
            }
            MouseAction::ScrollUp(area) => {
                match area {
                    Some(Area::Editor) => {
                        self.scroll_target = (self.scroll_target - 3.0).max(0.0);
                    }
                    Some(Area::LeftSidebar) => {
                        self.layout.explorer_scroll = self.layout.explorer_scroll.saturating_sub(3);
                        if self.layout.explorer_selected > 0 {
                            self.layout.explorer_selected -= 1;
                        }
                    }
                    Some(Area::RightSidebar) => {
                        // Scroll right sidebar
                    }
                    Some(Area::BottomPanel) => {
                        // Scroll bottom panel
                    }
                    _ => {}
                }
            }
            MouseAction::ScrollDown(area) => {
                match area {
                    Some(Area::Editor) => {
                        self.scroll_target += 3.0;
                    }
                    Some(Area::LeftSidebar) => {
                        self.layout.explorer_scroll += 3;
                        if self.layout.explorer_selected + 1 < self.vault.notes.len() {
                            self.layout.explorer_selected += 1;
                        }
                    }
                    Some(Area::RightSidebar) => {
                        // Scroll right sidebar
                    }
                    Some(Area::BottomPanel) => {
                        // Scroll bottom panel
                    }
                    _ => {}
                }
            }
            MouseAction::Hover(_area) => {
                // Handled by UI for hover effects
            }
            MouseAction::DragComplete(_area, _start, _end) => {
                // Handle resize - could be implemented later
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_activity_bar_keys(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.layout.activity_bar = match self.layout.activity_bar {
                    ActivityBarItem::Explorer => ActivityBarItem::Search,
                    ActivityBarItem::Search => ActivityBarItem::Graph,
                    ActivityBarItem::Graph => ActivityBarItem::Tags,
                    ActivityBarItem::Tags => ActivityBarItem::Outline,
                    ActivityBarItem::Outline => ActivityBarItem::Plugins,
                    ActivityBarItem::Plugins => ActivityBarItem::Explorer,
                };
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.layout.activity_bar = match self.layout.activity_bar {
                    ActivityBarItem::Explorer => ActivityBarItem::Plugins,
                    ActivityBarItem::Search => ActivityBarItem::Explorer,
                    ActivityBarItem::Graph => ActivityBarItem::Search,
                    ActivityBarItem::Tags => ActivityBarItem::Graph,
                    ActivityBarItem::Outline => ActivityBarItem::Tags,
                    ActivityBarItem::Plugins => ActivityBarItem::Outline,
                };
            }
            KeyCode::Enter => {
                self.layout.left_sidebar_visible = true;
                self.layout.focus = FocusArea::LeftSidebar;
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_left_sidebar_keys(&mut self, key: KeyEvent) -> Result<()> {
        match self.layout.activity_bar {
            ActivityBarItem::Explorer | ActivityBarItem::Graph => {
                match key.code {
                    KeyCode::Down | KeyCode::Char('j') => {
                        if self.layout.explorer_selected + 1 < self.vault.notes.len() {
                            self.layout.explorer_selected += 1;
                        }
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        if self.layout.explorer_selected > 0 {
                            self.layout.explorer_selected -= 1;
                        }
                    }
                    KeyCode::Enter => {
                        let note_index = self.layout.explorer_selected;
                        self.open_note(note_index);
                    }
                    KeyCode::Right | KeyCode::Char('l') => {
                        self.layout.focus = FocusArea::Editor;
                    }
                    _ => {}
                }
            }
            _ => {
                match key.code {
                    KeyCode::Right | KeyCode::Char('l') => {
                        self.layout.focus = FocusArea::Editor;
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn handle_editor_keys(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.scroll_target += 1.0;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.scroll_target = (self.scroll_target - 1.0).max(0.0);
            }
            KeyCode::PageDown => {
                self.scroll_target += 20.0;
            }
            KeyCode::PageUp => {
                self.scroll_target = (self.scroll_target - 20.0).max(0.0);
            }
            KeyCode::Home => {
                self.scroll_target = 0.0;
            }
            KeyCode::End => {
                if let Some(note) = self.active_note() {
                    self.scroll_target = note.content.lines().count() as f64;
                }
            }
            KeyCode::Tab => {
                self.layout.focus = FocusArea::RightSidebar;
                self.layout.right_sidebar_visible = true;
            }
            KeyCode::BackTab => {
                self.layout.focus = FocusArea::LeftSidebar;
                self.layout.left_sidebar_visible = true;
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_right_sidebar_keys(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('1') => self.layout.right_sidebar_tab = RightSidebarTab::Backlinks,
            KeyCode::Char('2') => self.layout.right_sidebar_tab = RightSidebarTab::Tags,
            KeyCode::Char('3') => self.layout.right_sidebar_tab = RightSidebarTab::Outline,
            KeyCode::Char('4') => self.layout.right_sidebar_tab = RightSidebarTab::Properties,
            KeyCode::Left | KeyCode::Char('h') => {
                self.layout.focus = FocusArea::Editor;
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_bottom_panel_keys(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('1') => self.layout.bottom_panel_tab = BottomPanelTab::Terminal,
            KeyCode::Char('2') => self.layout.bottom_panel_tab = BottomPanelTab::Search,
            KeyCode::Char('3') => self.layout.bottom_panel_tab = BottomPanelTab::Logs,
            KeyCode::Char('4') => self.layout.bottom_panel_tab = BottomPanelTab::Problems,
            KeyCode::Up | KeyCode::Char('k') => {
                self.layout.focus = FocusArea::Editor;
            }
            KeyCode::Esc => {
                self.layout.bottom_panel_visible = false;
                self.layout.focus = FocusArea::Editor;
            }
            _ => {}
        }
        Ok(())
    }
}
