mod auth;
mod commands;
mod format;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use colored::Colorize;

#[derive(Parser)]
#[command(name = "spotify", version = "0.1.0", about = "Control Spotify from the command line.")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, ValueEnum)]
pub enum SearchKind {
    Track,
    Album,
    Artist,
    Playlist,
}

#[derive(Subcommand)]
enum Commands {
    /// Show the currently playing track.
    Now,
    /// Resume playback.
    Play,
    /// Pause playback.
    Pause,
    /// Skip to the next track.
    Next,
    /// Go to the previous track.
    Prev,
    /// Set volume (0-100).
    Volume {
        #[arg(value_parser = clap::value_parser!(u8).range(0..=100))]
        level: u8,
    },
    /// Toggle shuffle on/off.
    Shuffle,
    /// Save the current track to your library.
    Like,
    /// Search for tracks, albums, artists, or playlists.
    Search {
        query: Vec<String>,
        #[arg(long = "type", value_enum, default_value_t = SearchKind::Track)]
        kind: SearchKind,
        #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u32).range(1..=50))]
        limit: u32,
        #[arg(long, help = "Play the top result immediately.")]
        play: bool,
    },
    /// List available Spotify devices.
    Devices,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli).await {
        eprintln!("{}", format!("Error: {e}").red());
        std::process::exit(1);
    }
}

async fn run(cli: Cli) -> Result<()> {
    let sp = auth::build_client().await?;
    match cli.command {
        Commands::Now => commands::now::run(&sp).await,
        Commands::Play => commands::play::run(&sp).await,
        Commands::Pause => commands::pause::run(&sp).await,
        Commands::Next => commands::next::run(&sp).await,
        Commands::Prev => commands::prev::run(&sp).await,
        Commands::Volume { level } => commands::volume::run(&sp, level).await,
        Commands::Shuffle => commands::shuffle::run(&sp).await,
        Commands::Like => commands::like::run(&sp).await,
        Commands::Search { query, kind, limit, play } => {
            commands::search::run(&sp, &query.join(" "), kind, limit, play).await
        }
        Commands::Devices => commands::devices::run(&sp).await,
    }
}
