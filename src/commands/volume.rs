use anyhow::Result;
use colored::Colorize;
use rspotify::AuthCodeSpotify;
use rspotify::clients::OAuthClient;

pub async fn run(sp: &AuthCodeSpotify, level: u8) -> Result<()> {
    sp.volume(level, None).await?;
    println!("{}", format!("🔊 Volume: {}%", level).blue());
    Ok(())
}
