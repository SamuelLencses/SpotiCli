use anyhow::Result;
use colored::Colorize;
use rspotify::AuthCodeSpotify;
use rspotify::clients::OAuthClient;

pub async fn run(sp: &AuthCodeSpotify) -> Result<()> {
    let devices = sp.device().await?;
    let active = devices.iter().find(|d| d.is_active);

    if active.is_none() {
        if devices.is_empty() {
            println!("{}", "No Spotify devices found. Open the Spotify app on your phone, desktop, or web player.".yellow());
        } else {
            println!("{}", "No active device. Open Spotify on a device and start playback once, then retry.".yellow());
            for d in &devices {
                println!("  • {} ({:?})", d.name, d._type);
            }
        }
        return Ok(());
    }

    sp.resume_playback(None, None).await?;
    println!("{}", "▶ Playing".green());
    Ok(())
}
