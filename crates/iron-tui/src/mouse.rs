use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};

/// Tracks mouse state for hover, click, and drag operations
pub struct MouseState {
    pub x: u16,
    pub y: u16,
    pub left_pressed: bool,
    pub right_pressed: bool,
    pub hover_area: Option<Area>,
    pub drag_start: Option<(u16, u16)>,
    pub last_click: Option<(u16, u16, std::time::Instant)>,
}

/// Identifies which area the mouse is hovering over
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Area {
    ActivityBar,
    LeftSidebar,
    Editor,
    RightSidebar,
    BottomPanel,
    StatusBar,
    TabBar,
    Breadcrumbs,
    LeftResizer,
    RightResizer,
    BottomResizer,
}

impl MouseState {
    pub fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            left_pressed: false,
            right_pressed: false,
            hover_area: None,
            drag_start: None,
            last_click: None,
        }
    }

    pub fn handle_mouse_event(&mut self, event: MouseEvent, layout: &LayoutAreas) -> MouseAction {
        self.x = event.column;
        self.y = event.row;

        // Determine which area the mouse is in
        self.hover_area = self.get_area_at(self.x, self.y, layout);

        match event.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                self.left_pressed = true;
                self.drag_start = Some((self.x, self.y));

                // Check for double click
                let is_double_click = if let Some((last_x, last_y, last_time)) = self.last_click {
                    last_x == self.x
                        && last_y == self.y
                        && last_time.elapsed().as_millis() < 500
                } else {
                    false
                };

                self.last_click = Some((self.x, self.y, std::time::Instant::now()));

                if is_double_click {
                    MouseAction::DoubleClick(self.hover_area)
                } else {
                    MouseAction::Click(self.hover_area)
                }
            }
            MouseEventKind::Up(MouseButton::Left) => {
                self.left_pressed = false;
                if let Some((start_x, start_y)) = self.drag_start {
                    if start_x != self.x || start_y != self.y {
                        let action = MouseAction::DragComplete(
                            self.hover_area,
                            (start_x, start_y),
                            (self.x, self.y),
                        );
                        self.drag_start = None;
                        return action;
                    }
                }
                self.drag_start = None;
                MouseAction::Release
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                if self.drag_start.is_some() {
                    MouseAction::Dragging(self.hover_area, (self.x, self.y))
                } else {
                    MouseAction::None
                }
            }
            MouseEventKind::ScrollUp => MouseAction::ScrollUp(self.hover_area),
            MouseEventKind::ScrollDown => MouseAction::ScrollDown(self.hover_area),
            MouseEventKind::Moved => MouseAction::Hover(self.hover_area),
            _ => MouseAction::None,
        }
    }

    fn get_area_at(&self, x: u16, y: u16, layout: &LayoutAreas) -> Option<Area> {
        let pos = Position::new(x, y);

        // Check resizers first (they're narrow, so check them before main areas)
        if layout.left_resizer.contains(pos) {
            return Some(Area::LeftResizer);
        }
        if layout.right_resizer.contains(pos) {
            return Some(Area::RightResizer);
        }
        if layout.bottom_resizer.contains(pos) {
            return Some(Area::BottomResizer);
        }

        if layout.activity_bar.contains(pos) {
            return Some(Area::ActivityBar);
        }
        if layout.left_sidebar.contains(pos) {
            return Some(Area::LeftSidebar);
        }
        if layout.tab_bar.contains(pos) {
            return Some(Area::TabBar);
        }
        if layout.breadcrumbs.contains(pos) {
            return Some(Area::Breadcrumbs);
        }
        if layout.editor.contains(pos) {
            return Some(Area::Editor);
        }
        if layout.right_sidebar.contains(pos) {
            return Some(Area::RightSidebar);
        }
        if layout.bottom_panel.contains(pos) {
            return Some(Area::BottomPanel);
        }
        if layout.status_bar.contains(pos) {
            return Some(Area::StatusBar);
        }

        None
    }
}

/// Actions that can be triggered by mouse events
#[derive(Debug, Clone)]
pub enum MouseAction {
    None,
    Click(Option<Area>),
    DoubleClick(Option<Area>),
    Release,
    Dragging(Option<Area>, (u16, u16)),
    DragComplete(Option<Area>, (u16, u16), (u16, u16)),
    ScrollUp(Option<Area>),
    ScrollDown(Option<Area>),
    Hover(Option<Area>),
}

/// Layout areas for mouse hit testing
#[derive(Debug, Clone)]
pub struct LayoutAreas {
    pub activity_bar: Rect,
    pub left_sidebar: Rect,
    pub editor: Rect,
    pub right_sidebar: Rect,
    pub bottom_panel: Rect,
    pub status_bar: Rect,
    pub tab_bar: Rect,
    pub breadcrumbs: Rect,
    pub left_resizer: Rect,
    pub right_resizer: Rect,
    pub bottom_resizer: Rect,
}

impl LayoutAreas {
    pub fn new() -> Self {
        Self {
            activity_bar: Rect::default(),
            left_sidebar: Rect::default(),
            editor: Rect::default(),
            right_sidebar: Rect::default(),
            bottom_panel: Rect::default(),
            status_bar: Rect::default(),
            tab_bar: Rect::default(),
            breadcrumbs: Rect::default(),
            left_resizer: Rect::default(),
            right_resizer: Rect::default(),
            bottom_resizer: Rect::default(),
        }
    }
}
