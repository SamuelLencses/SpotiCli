use anyhow::Result;
use rspotify::AuthCodeSpotify;
use rspotify::clients::OAuthClient;

pub async fn run(sp: &AuthCodeSpotify) -> Result<()> {
    let playback = sp.current_playback(None, None::<Vec<_>>).await?;
    let current = playback.map(|p| p.shuffle_state).unwrap_or(false);
    let new_state = !current;
    sp.shuffle(new_state, None).await?;
    println!("🔀 Shuffle {}", if new_state { "on" } else { "off" });
    Ok(())
}
