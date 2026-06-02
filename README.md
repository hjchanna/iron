# Iron

A terminal-based knowledge management application inspired by Obsidian, built with Rust and Ratatui.

![Iron Screenshot](docs/screenshot.png)

## Features

- **VS Code-like layout** - Dual sidebar, tab-based editor, bottom panel
- **Markdown editing** - Rich syntax highlighting with line numbers
- **Wiki links** - Obsidian-compatible `[[wiki links]]` with backlinks
- **Graph view** - Note relationship visualization
- **Full-text search** - Fast search using Tantivy
- **Tags** - Hierarchical tag system
- **Daily notes** - Auto-create daily journal entries
- **Templates** - Note templates with variable substitution
- **WASM plugins** - Extensible via WebAssembly plugins
- **Mouse support** - Click, scroll, double-click, hover
- **Catppuccin Mocha** - Beautiful color scheme
- **Cross-platform** - Linux, macOS, Windows

## Installation

### From Source

```bash
git clone https://github.com/hjchanna/iron.git
cd iron
cargo build --release
cp target/release/iron ~/.local/bin/
```

### From crates.io (coming soon)

```bash
cargo install iron-cli
```

## Quick Start

```bash
# Open existing vault
iron --vault ~/obsidian/my-vault

# Initialize a new vault
iron init ~/notes

# Search vault
iron search "rust programming"

# Open specific note
iron open "My Note"
```

## Layout

Iron uses a VS Code-inspired layout:

```
┌─────────────────────────────────────────────────────────────────────┐
│ Activity │ Breadcrumb: folder › file (N lines)            │ Tabs── │
│ Bar      ├────────────────────────────────────────────────┤        │
│ [E]xplr  │ Left Panel  │  Editor Area        │ Right Panel│        │
│ [S]earch │             │ ┌────────────────┐  │ Backlinks  │        │
│ [G]raph  │ File        │ │ Line numbers   │  │ Tags       │        │
│ [T]ags   │ Explorer    │ │ Syntax         │  │ Outline    │        │
│ [O]utln  │             │ │ highlighting   │  │ Properties │        │
│ [P]lugin │             │ └────────────────┘  │            │        │
│          ├─────────────┴─────────────────────┴────────────┤        │
│          │ Bottom Panel (Terminal / Search / Logs)         │        │
├──────────┴────────────────────────────────────────────────┴────────┤
│ Status Bar                                                          │
└─────────────────────────────────────────────────────────────────────┘
```

## Keybindings

### Panel Navigation
| Key | Action |
|---|---|
| `Ctrl+0` | Focus activity bar |
| `Ctrl+1` | Focus left sidebar |
| `Ctrl+2` | Focus editor |
| `Ctrl+3` | Focus right sidebar |
| `Ctrl+4` | Focus bottom panel |
| `Tab` | Editor → right sidebar |
| `Shift+Tab` | Editor → left sidebar |

### Toggle Panels
| Key | Action |
|---|---|
| `Ctrl+B` | Toggle left sidebar |
| `Ctrl+R` | Toggle right sidebar |
| `Ctrl+J` | Toggle bottom panel |

### Activity Bar
| Key | Action |
|---|---|
| `Ctrl+E` | Explorer |
| `Ctrl+S` | Search |
| `Ctrl+G` | Graph |
| `Ctrl+T` | Tags |
| `Ctrl+O` | Outline |

### Tabs
| Key | Action |
|---|---|
| `Ctrl+Tab` | Next tab |
| `Ctrl+Shift+Tab` | Previous tab |
| `Ctrl+W` | Close tab |

### Editor
| Key | Action |
|---|---|
| `j/k` | Scroll down/up |
| `PageDown/Up` | Page scroll |
| `Home/End` | Top/bottom |

### Global
| Key | Action |
|---|---|
| `Ctrl+Q` | Quit |
| `Ctrl+H` | Show help |
| `Esc` | Back to editor |

## Mouse Support

- **Click** on notes, tabs, panels to select/focus
- **Scroll wheel** in editor and lists
- **Double-click** to open notes in explorer

## Configuration

Iron reads configuration from `.iron/config.toml` in your vault:

```toml
[vault]
path = "~/notes"
daily_folder = "daily"
template_folder = "templates"

[editor]
vim_mode = true
auto_save = true
auto_save_interval = 5000
tab_size = 2
line_numbers = true
word_wrap = true

[theme]
name = "catppuccin-mocha"

[search]
max_results = 50
context_lines = 2

[graph]
layout = "force-directed"
show_tags = true

[plugins]
enabled = []
```

## Templates

Iron includes built-in templates:

- **daily.md** - Daily journal template
- **note.md** - Basic note template
- **problem-solution.md** - Problem/solution template
- **adr.md** - Architecture Decision Record template

## Themes

Built-in themes:
- **Catppuccin Mocha** (default) - Warm dark with pastel colors
- **Gruvbox Dark** - Warm dark with earthy tones

## Architecture

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for detailed architecture documentation.

## Contributing

See [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) for contribution guidelines.

## License

MIT

## Acknowledgments

Inspired by [Obsidian](https://obsidian.md) and built with:
- [Ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI framework
- [Tantivy](https://github.com/quickwit-oss/tantivy) - Full-text search
- [Wasmtime](https://github.com/bytecodealliance/wasmtime) - WASM runtime
- [Catppuccin](https://github.com/catppuccin/catppuccin) - Color palette
