# Iron Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- VS Code-inspired layout with dual sidebar, tab-based editor, bottom panel
- Activity bar with quick access icons (Explorer, Search, Graph, Tags, Outline, Plugins)
- Tab-based editor with multiple open notes
- Breadcrumb navigation showing folder › file path
- Bottom panel with tabs (Terminal, Search, Logs, Problems)
- Right sidebar with tabs (Backlinks, Tags, Outline, Properties)
- Catppuccin Mocha color scheme
- Borderless design with background colors and spacing
- Mouse support (click, scroll, double-click, hover)
- Focus transitions animation
- Loading spinner animation
- Smooth scrolling with easing
- Wiki link syntax highlighting
- Markdown syntax highlighting (headings, lists, code blocks, blockquotes)
- File explorer with note list and preview
- Graph view showing note relationships
- Tags panel with tag hierarchy
- Outline panel showing document headings
- Properties panel showing note metadata
- Status bar with focus indicator, tab info, and cursor position
- Help screen with keybinding reference
- Ctrl-based keybindings
- Panel toggle shortcuts (Ctrl+B, Ctrl+R, Ctrl+J)
- Focus shortcuts (Ctrl+1-4)
- Tab management (Ctrl+Tab, Ctrl+W)
- Activity bar shortcuts (Ctrl+E, Ctrl+S, Ctrl+G, Ctrl+T, Ctrl+O)

### Changed
- Migrated from bordered to borderless design
- Switched from Alt-based to Ctrl-based keybindings
- Improved UI layout to match VS Code style
- Enhanced color scheme using Catppuccin Mocha palette
- Updated documentation with latest features

### Fixed
- Mouse event handling and hit testing
- Layout area calculation for proper mouse support
- Smooth scrolling behavior

## [0.1.0] - 2024-01-01

### Added
- Initial release
- Core data models (Note, Vault, Config)
- Wiki link parsing
- Tag parsing
- TUI framework with Ratatui
- Editor engine with TextBuffer and Cursor
- Search index with Tantivy
- Graph layout with force-directed algorithm
- WASM plugin runtime with Wasmtime
- CLI with clap
- Basic file explorer
- Basic editor view
- Basic graph view
