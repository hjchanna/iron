# Contributing to Iron

Thank you for your interest in contributing to Iron! This guide will help you get started.

## Getting Started

### Prerequisites

- Rust 1.75 or later
- Git

### Setup

```bash
# Clone the repository
git clone https://github.com/hjchanna/iron.git
cd iron

# Build the project
cargo build

# Run tests
cargo test

# Run the application
cargo run --bin iron -- --vault ~/notes
```

## Development

### Project Structure

```
iron/
├── crates/
│   ├── iron-core/      # Core data models
│   ├── iron-tui/       # TUI components
│   ├── iron-editor/    # Editor engine
│   ├── iron-search/    # Search index
│   ├── iron-graph/     # Graph computation
│   ├── iron-plugin/    # Plugin runtime
│   └── iron-cli/       # CLI entry point
├── docs/               # Documentation
├── themes/             # Color themes
└── plugins/            # Built-in plugins
```

### Code Style

- Use `cargo fmt` to format code
- Use `cargo clippy` to check for lints
- Follow Rust naming conventions
- Write documentation for public APIs

### Commit Messages

Follow conventional commits:

```
feat: Add new feature
fix: Fix bug
docs: Update documentation
refactor: Refactor code
test: Add tests
chore: Update dependencies
```

## Pull Requests

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'feat: Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### PR Guidelines

- Write a clear description of changes
- Include tests for new features
- Update documentation if needed
- Ensure CI passes

## Issues

### Bug Reports

When reporting bugs, include:
- Steps to reproduce
- Expected behavior
- Actual behavior
- Environment (OS, Rust version, terminal)

### Feature Requests

When requesting features, include:
- Use case description
- Proposed solution
- Alternatives considered

## Development Areas

### Good First Issues

Look for issues labeled `good-first-issue`:
- Documentation improvements
- Test additions
- Small bug fixes

### Areas for Contribution

- **Editor features** - Vim keybindings, syntax highlighting
- **Search** - Search improvements, regex support
- **Graph** - Layout algorithms, visualization
- **Plugins** - Plugin API, built-in plugins
- **Themes** - New color themes
- **Documentation** - Guides, examples

## Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p iron-core

# Run tests with output
cargo test -- --nocapture
```

### Writing Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature() {
        // Arrange
        let input = "test";

        // Act
        let result = function(input);

        // Assert
        assert_eq!(result, expected);
    }
}
```

## Documentation

### Building Docs

```bash
# Build documentation
cargo doc --open

# Check documentation
cargo doc --no-deps
```

### Writing Docs

- Document all public APIs
- Include examples in doc comments
- Use `# Examples` section

```rust
/// Brief description
///
/// # Arguments
///
/// * `arg` - Description of argument
///
/// # Returns
///
/// Description of return value
///
/// # Examples
///
/// ```
/// let result = function("input");
/// assert_eq!(result, "expected");
/// ```
pub fn function(arg: &str) -> String {
    // Implementation
}
```

## Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Create a git tag
4. Push to crates.io

## Questions?

- Open an issue for bugs
- Check existing issues before asking

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
