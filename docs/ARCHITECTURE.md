# Architecture

## Overview

Iron is a Rust workspace with multiple crates, each responsible for a specific domain:

```
iron/
├── crates/
│   ├── iron-core/      # Core data models, vault parsing
│   ├── iron-tui/       # TUI components and rendering
│   ├── iron-editor/    # Markdown editor engine
│   ├── iron-search/    # Full-text search index
│   ├── iron-graph/     # Graph computation
│   ├── iron-plugin/    # WASM plugin runtime
│   └── iron-cli/       # CLI entry point
├── docs/               # Documentation
├── themes/             # Color themes
└── plugins/            # Built-in plugins
```

## Crate Dependencies

```
iron-cli
├── iron-core
├── iron-tui
│   └── iron-core
├── iron-editor
│   └── iron-core
├── iron-search
│   └── iron-core
├── iron-graph
│   └── iron-core
└── iron-plugin
    └── iron-core
```

## Core Concepts

### Note

A note is a markdown file with optional YAML frontmatter:

```markdown
---
title: My Note
tags: [rust, programming]
aliases: [My Note Title]
---

# My Note

This is a [[wiki link]] to another note.

#rust #programming
```

### Vault

A vault is a directory containing markdown files. Iron is compatible with Obsidian vaults and reads the same `.md` files.

### Wiki Links

Wiki links use Obsidian's `[[target]]` syntax:
- `[[Note Title]]` - Link to note
- `[[Note Title|Alias]]` - Link with display alias
- `[[Note Title#Heading]]` - Link to heading
- `[[Note Title^block-id]]` - Block reference

### Tags

Tags can be inline or in frontmatter:
- Inline: `#tag` or `#nested/tag`
- Frontmatter: `tags: [tag1, tag2]`

## UI Architecture

### Layout System

Iron uses a VS Code-inspired layout with the following components:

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

### Focus Areas

The UI has five focus areas:
1. **ActivityBar** - Left icon bar
2. **LeftSidebar** - File explorer, search, graph, tags, outline, plugins
3. **Editor** - Tab bar, breadcrumbs, editor content
4. **RightSidebar** - Backlinks, tags, outline, properties
5. **BottomPanel** - Terminal, search results, logs, problems

### Mouse Handling

Mouse events are handled through a `MouseState` struct that tracks:
- Current position (x, y)
- Hover area
- Click/drag state
- Last click position (for double-click detection)

The `LayoutAreas` struct stores the rectangles for each UI component, enabling proper hit testing.

### Animation System

Animations are tick-based and include:
- **Focus transitions** - Smooth color changes when switching focus
- **Loading spinners** - Animated spinner in logs panel
- **Smooth scrolling** - Eased scroll movement in editor

## Data Flow

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│  File System │────▶│  iron-core  │────▶│  iron-tui   │
│  (.md files) │     │  (parsing)  │     │  (rendering)│
└─────────────┘     └─────────────┘     └─────────────┘
                           │
                           ▼
                    ┌─────────────┐
                    │ iron-search │
                    │  (indexing) │
                    └─────────────┘
```

1. **iron-core** reads markdown files from disk
2. Parses frontmatter, wiki links, and tags
3. **iron-tui** renders the UI using Ratatui
4. **iron-search** indexes content for fast search
5. **iron-graph** computes note relationships

## Editor Architecture

The editor uses a buffer-based approach:

```
┌─────────────────────────────────────┐
│ EditorEngine                        │
├─────────────────────────────────────┤
│ TextBuffer (lines of text)         │
│ Cursor (x, y position)            │
│ Mode (Normal, Insert, Visual)     │
│ UndoStack (history)               │
└─────────────────────────────────────┘
```

### TextBuffer

The TextBuffer stores text as a vector of strings (lines):

```rust
pub struct TextBuffer {
    lines: Vec<String>,
}
```

Operations:
- `insert_char(x, y, ch)` - Insert character
- `delete_char(x, y)` - Delete character
- `split_line(x, y)` - Split line at position
- `insert_line(y)` - Insert new line

### Cursor

The Cursor tracks position and maintains desired column:

```rust
pub struct Cursor {
    x: usize,
    y: usize,
    desired_x: usize,  // Remembers column when moving vertically
}
```

## Search Architecture

Search uses Tantivy, a Rust full-text search engine:

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│  SearchQuery │────▶│ SearchIndex  │────▶│SearchResult │
└─────────────┘     └─────────────┘     └─────────────┘
```

Indexed fields:
- `title` - Note title
- `content` - Full note content
- `path` - File path
- `tags` - Tags

## Plugin System

Plugins are WebAssembly modules loaded at runtime:

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│ PluginManifest│───▶│PluginRuntime │───▶│PluginInstance│
└─────────────┘     └─────────────┘     └─────────────┘
```

### Plugin API

Plugins can:
- Hook into note lifecycle events
- Register custom commands
- Add custom keybindings
- Render custom content

### Plugin Manifest

```toml
# plugin.toml
name = "git-sync"
version = "0.1.0"
description = "Sync vault with git"
author = "Iron Team"
entry = "git_sync.wasm"

hooks = ["on_note_save"]

[[commands]]
name = "git-sync"
description = "Sync vault with git"
keybinding = "Ctrl+Shift+S"
```

## Theme System

Iron uses the Catppuccin Mocha color palette by default:

```rust
pub struct ColorScheme {
    // Backgrounds
    pub bg_main: Color,      // #1e1e2e
    pub bg_sidebar: Color,   // #181825
    pub bg_editor: Color,    // #1e1e2e
    pub bg_panel: Color,     // #181825
    pub bg_activity_bar: Color, // #11111b
    pub bg_status_bar: Color,   // #11111b
    pub bg_tab_active: Color,   // #1e1e2e
    pub bg_tab_inactive: Color, // #181825
    pub bg_hover: Color,     // #313244
    pub bg_selected: Color,  // #45475a
    pub bg_gap: Color,       // #11111b

    // Foregrounds
    pub fg_text: Color,      // #cdd6f4
    pub fg_muted: Color,     // #a6adc8
    pub fg_accent: Color,    // #cba6f7
    pub fg_link: Color,      // #89b4fa
    pub fg_heading: Color,   // #89dceb
    pub fg_code: Color,      // #a6e9a1
    pub fg_tag: Color,       // #f5c7e7
    pub fg_success: Color,   // #a6e9a1
    pub fg_warning: Color,   // #f9e2af
    pub fg_error: Color,     // #f38ba8

    // Focus states
    pub focus_border: Color, // #cba6f7
    pub unfocus_border: Color, // #45475a
}
```

## Performance Targets

| Metric | Target |
|---|---|
| Cold start | < 50ms |
| File open | < 10ms |
| Search | < 50ms |
| Graph render | < 100ms |
| Memory | < 50MB |
