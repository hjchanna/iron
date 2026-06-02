use ratatui::style::Color;

/// Catppuccin Mocha color palette
/// https://github.com/catppuccin/catppuccin

// Base colors
pub const ROSEWATER: Color = Color::Rgb(245, 224, 220); // #f5e0dc
pub const FLAMINGO: Color = Color::Rgb(242, 205, 205);  // #f2cdcd
pub const PINK: Color = Color::Rgb(245, 194, 231);      // #f5c7e7
pub const MAUVE: Color = Color::Rgb(203, 166, 247);     // #cba6f7
pub const RED: Color = Color::Rgb(243, 139, 168);       // #f38ba8
pub const MAROON: Color = Color::Rgb(235, 160, 172);    // #eba0ac
pub const PEACH: Color = Color::Rgb(250, 179, 135);     // #fab387
pub const YELLOW: Color = Color::Rgb(249, 226, 175);    // #f9e2af
pub const GREEN: Color = Color::Rgb(166, 227, 161);     // #a6e9a1
pub const TEAL: Color = Color::Rgb(148, 226, 213);      // #94e2d5
pub const SKY: Color = Color::Rgb(137, 220, 235);       // #89dceb
pub const SAPPHIRE: Color = Color::Rgb(116, 199, 236);  // #74c7ec
pub const BLUE: Color = Color::Rgb(137, 180, 250);      // #89b4fa
pub const LAVENDER: Color = Color::Rgb(180, 190, 254);  // #b4befe

// Surface colors (backgrounds)
pub const CRUST: Color = Color::Rgb(17, 17, 27);        // #11111b
pub const MANTLE: Color = Color::Rgb(24, 24, 37);       // #181825
pub const BASE: Color = Color::Rgb(30, 30, 46);         // #1e1e2e
pub const SURFACE0: Color = Color::Rgb(49, 50, 68);     // #313244
pub const SURFACE1: Color = Color::Rgb(69, 71, 90);     // #45475a
pub const SURFACE2: Color = Color::Rgb(88, 91, 112);    // #585b70
pub const OVERLAY0: Color = Color::Rgb(108, 112, 134);  // #6c7086
pub const OVERLAY1: Color = Color::Rgb(127, 132, 156);  // #7f849c
pub const OVERLAY2: Color = Color::Rgb(147, 153, 178);  // #9399b2

// Text colors
pub const SUBTEXT0: Color = Color::Rgb(166, 173, 200);  // #a6adc8
pub const SUBTEXT1: Color = Color::Rgb(186, 194, 222);  // #bac2de
pub const TEXT: Color = Color::Rgb(205, 214, 244);       // #cdd6f4

/// Color scheme for the application
pub struct ColorScheme {
    // Backgrounds
    pub bg_main: Color,
    pub bg_sidebar: Color,
    pub bg_editor: Color,
    pub bg_panel: Color,
    pub bg_activity_bar: Color,
    pub bg_status_bar: Color,
    pub bg_tab_active: Color,
    pub bg_tab_inactive: Color,
    pub bg_hover: Color,
    pub bg_selected: Color,
    pub bg_gap: Color,

    // Foregrounds
    pub fg_text: Color,
    pub fg_muted: Color,
    pub fg_accent: Color,
    pub fg_link: Color,
    pub fg_heading: Color,
    pub fg_code: Color,
    pub fg_tag: Color,
    pub fg_success: Color,
    pub fg_warning: Color,
    pub fg_error: Color,

    // Focus states
    pub focus_border: Color,
    pub unfocus_border: Color,
}

impl Default for ColorScheme {
    fn default() -> Self {
        Self {
            // Backgrounds
            bg_main: BASE,
            bg_sidebar: MANTLE,
            bg_editor: BASE,
            bg_panel: MANTLE,
            bg_activity_bar: CRUST,
            bg_status_bar: CRUST,
            bg_tab_active: BASE,
            bg_tab_inactive: MANTLE,
            bg_hover: SURFACE0,
            bg_selected: SURFACE1,
            bg_gap: CRUST,

            // Foregrounds
            fg_text: TEXT,
            fg_muted: SUBTEXT0,
            fg_accent: MAUVE,
            fg_link: BLUE,
            fg_heading: SKY,
            fg_code: GREEN,
            fg_tag: PINK,
            fg_success: GREEN,
            fg_warning: YELLOW,
            fg_error: RED,

            // Focus states
            focus_border: MAUVE,
            unfocus_border: SURFACE1,
        }
    }
}
