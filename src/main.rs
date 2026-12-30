mod config;
mod github;
mod tui;

use clap::Parser;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Terminal UI for browsing, searching and creating GitHub gists"
)]
struct Args {
    /// Path to file containing the GitHub personal access token
    #[arg(long, default_value = config::DEFAULT_TOKEN_FILE)]
    token_file: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let token = match config::load_token(&args.token_file) {
        Ok(t) => t,
        Err(err) => {
            eprintln!("gist-cli-rs: {}", err);
            eprintln!(
                "Create {:?} with a GitHub token that has the 'gist' scope.",
                args.token_file
            );
            std::process::exit(1);
        }
    };

    // Terminal setup
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let client = github::Client::new(token);
    let mut app = tui::App::new(client);

    let res = app.run(&mut terminal).await;

    // Terminal cleanup
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("gist-cli-rs error: {:?}", err);
        std::process::exit(1);
    }

    Ok(())
}
