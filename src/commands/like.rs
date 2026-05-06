use anyhow::Result;
use colored::Colorize;
use rspotify::AuthCodeSpotify;
use rspotify::clients::OAuthClient;
use rspotify::model::PlayableItem;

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

    let Some(id) = track.id else {
        println!("{}", "Track has no ID (local file?).".dimmed());
        return Ok(());
    };

    sp.current_user_saved_tracks_add([id]).await?;
    println!("{} {}", "♥ Liked:".green(), track.name);
    Ok(())
}
