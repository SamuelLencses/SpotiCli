use anyhow::{anyhow, Result};
use rspotify::clients::OAuthClient;
use rspotify::{AuthCodeSpotify, Config, Credentials, OAuth, scopes};

pub async fn build_client() -> Result<AuthCodeSpotify> {
    let client_id = std::env::var("RSPOTIFY_CLIENT_ID")
        .map_err(|_| anyhow!("Missing RSPOTIFY_CLIENT_ID. Get credentials at https://developer.spotify.com/dashboard"))?;
    let client_secret = std::env::var("RSPOTIFY_CLIENT_SECRET")
        .map_err(|_| anyhow!("Missing RSPOTIFY_CLIENT_SECRET. Get credentials at https://developer.spotify.com/dashboard"))?;
    let redirect_uri = std::env::var("RSPOTIFY_REDIRECT_URI")
        .unwrap_or_else(|_| "http://127.0.0.1:8888/callback".to_string());

    let config_dir = dirs::home_dir()
        .ok_or_else(|| anyhow!("Could not determine home directory"))?
        .join(".config")
        .join("spotify-cli");
    std::fs::create_dir_all(&config_dir)?;

    let creds = Credentials::new(&client_id, &client_secret);
    let oauth = OAuth {
        redirect_uri,
        scopes: scopes!(
            "user-read-playback-state",
            "user-modify-playback-state",
            "user-read-currently-playing",
            "user-library-read",
            "user-library-modify",
            "playlist-read-private",
            "playlist-read-collaborative"
        ),
        ..Default::default()
    };
    let config = Config {
        token_cached: true,
        token_refreshing: true,
        cache_path: config_dir.join("token.cache"),
        ..Default::default()
    };

    let spotify = AuthCodeSpotify::with_config(creds, oauth, config);
    let url = spotify.get_authorize_url(false)?;
    spotify.prompt_for_token(&url).await?;

    Ok(spotify)
}
