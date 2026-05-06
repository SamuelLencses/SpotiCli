use anyhow::Result;
use colored::Colorize;
use rspotify::AuthCodeSpotify;
use rspotify::clients::OAuthClient;

pub async fn run(sp: &AuthCodeSpotify) -> Result<()> {
    sp.next_track(None).await?;
    println!("{}", "⏭ Next".cyan());
    Ok(())
}
