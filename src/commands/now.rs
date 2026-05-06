use anyhow::Result;
use colored::Colorize;
use rspotify::AuthCodeSpotify;
use rspotify::clients::OAuthClient;
use rspotify::model::PlayableItem;
use crate::format::{format_artists, format_duration, print_panel};

pub async fn run(sp: &AuthCodeSpotify) -> Result<()> {
    let playback = sp.current_playback(None, None::<Vec<_>>).await?;

    let Some(ctx) = playback else {
        println!("{}", "Nothing is playing.".dimmed());
        return Ok(());
    };

    let Some(PlayableItem::Track(track)) = ctx.item else {
        println!("{}", "Nothing is playing.".dimmed());
        return Ok(());
    };

    let artists: Vec<String> = track.artists.iter().map(|a| a.name.clone()).collect();
    let progress = ctx.progress.map(|d| d.num_milliseconds() as u32).unwrap_or(0);
    let duration = track.duration.num_milliseconds() as u32;
    let state = if ctx.is_playing { "▶" } else { "⏸" };

    let body = format!(
        "{}\nby {}\non {}\n\n{}  {} / {}",
        track.name.bold(),
        format_artists(&artists),
        track.album.name,
        state,
        format_duration(progress),
        format_duration(duration),
    );

    print_panel("Now Playing", &body);
    Ok(())
}
