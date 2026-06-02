use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

use iron_core::Vault;
use iron_tui::{App, ui};

/// Iron - A terminal-based knowledge management application
#[derive(Parser)]
#[command(name = "iron", version, about, long_about = None)]
struct Cli {
    /// Path to the vault directory
    #[arg(short, long, default_value = ".")]
    vault: PathBuf,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new Iron vault
    Init {
        /// Path for the new vault
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Search the vault
    Search {
        /// Search query
        query: String,
    },
    /// Open a specific note
    Open {
        /// Note title or path
        note: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize logging
    if cli.debug {
        tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::from_default_env())
            .init();
    }

    match cli.command {
        Some(Commands::Init { path }) => {
            init_vault(&path)?;
        }
        Some(Commands::Search { query }) => {
            search_vault(&cli.vault, &query)?;
        }
        Some(Commands::Open { note }) => {
            open_note(&cli.vault, &note)?;
        }
        None => {
            // Launch TUI
            run_tui(&cli.vault)?;
        }
    }

    Ok(())
}

/// Initialize a new vault
fn init_vault(path: &PathBuf) -> Result<()> {
    use iron_core::Config;

    let iron_dir = path.join(".iron");
    std::fs::create_dir_all(&iron_dir)?;

    let config = Config::default();
    config.save(path)?;

    // Create default folders
    std::fs::create_dir_all(path.join("daily"))?;
    std::fs::create_dir_all(path.join("templates"))?;

    println!("Initialized Iron vault at {:?}", path);
    Ok(())
}

/// Search the vault
fn search_vault(vault_path: &PathBuf, query: &str) -> Result<()> {
    let vault = Vault::open(vault_path)?;

    let mut results = Vec::new();
    for note in &vault.notes {
        if note.content.to_lowercase().contains(&query.to_lowercase())
            || note.title.to_lowercase().contains(&query.to_lowercase())
        {
            results.push(note);
        }
    }

    if results.is_empty() {
        println!("No results found for: {}", query);
    } else {
        println!("Found {} results:", results.len());
        for note in results {
            println!("  - {}", note.title);
        }
    }

    Ok(())
}

/// Open a specific note
fn open_note(vault_path: &PathBuf, note_title: &str) -> Result<()> {
    let vault = Vault::open(vault_path)?;

    if let Some(note) = vault.find_by_title(note_title) {
        println!("# {}", note.title);
        println!();
        println!("{}", note.content);
    } else {
        println!("Note not found: {}", note_title);
    }

    Ok(())
}

/// Run the TUI application
fn run_tui(vault_path: &PathBuf) -> Result<()> {
    // Setup terminal
    crossterm::terminal::enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    crossterm::execute!(
        stdout,
        crossterm::terminal::EnterAlternateScreen,
        crossterm::event::EnableMouseCapture
    )?;
    let backend = ratatui::backend::CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;

    // Load vault
    let vault = Vault::open(vault_path)?;
    let mut app = App::new(vault);

    // Main loop
    while app.running {
        // Get terminal size and update layout areas
        let terminal_size = terminal.size()?;
        app.update_layout_areas(terminal_size.width, terminal_size.height);

        // Draw UI
        terminal.draw(|frame| {
            ui::draw(frame, &app);
        })?;

        // Handle events
        let event = app.events.next()?;
        app.handle_event(event)?;
    }

    // Restore terminal
    crossterm::terminal::disable_raw_mode()?;
    crossterm::execute!(
        terminal.backend_mut(),
        crossterm::terminal::LeaveAlternateScreen,
        crossterm::event::DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}
