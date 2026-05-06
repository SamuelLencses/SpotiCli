use anyhow::Result;
use colored::Colorize;
use rspotify::AuthCodeSpotify;
use rspotify::clients::OAuthClient;

pub async fn run(sp: &AuthCodeSpotify) -> Result<()> {
    sp.pause_playback(None).await?;
    println!("{}", "⏸ Paused".yellow());
    Ok(())
}
