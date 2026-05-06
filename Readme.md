# SpotiCli

Control Spotify from the command line.

## Prerequisites

- A Spotify account
- A Spotify app — create one at [developer.spotify.com/dashboard](https://developer.spotify.com/dashboard)
- Set the redirect URI to `http://127.0.0.1:8888/callback` in your app settings

## Setup

Copy the example env file and fill in your credentials:

```
cp .env.example .env
```

```
RSPOTIFY_CLIENT_ID=your_client_id
RSPOTIFY_CLIENT_SECRET=your_client_secret
RSPOTIFY_REDIRECT_URI=http://127.0.0.1:8888/callback
```

## Running with Docker (recommended)

Build the image:

```
docker compose build
```

First run — completes the OAuth login:

```
docker compose run --service-ports spotify now
```

After that:

```
docker compose run spotify <command>
```

## Running without Docker

Requires Rust (install via [rustup.rs](https://rustup.rs)).

```
cargo build --release
```

Export your credentials and run:

```
export RSPOTIFY_CLIENT_ID=...
export RSPOTIFY_CLIENT_SECRET=...
./target/release/spotify <command>
```

## Commands

| Command | Description |
|---------|-------------|
| `spotify now` | Show the currently playing track |
| `spotify play` | Resume playback |
| `spotify pause` | Pause playback |
| `spotify next` | Skip to next track |
| `spotify prev` | Go to previous track |
| `spotify volume <0-100>` | Set volume |
| `spotify shuffle` | Toggle shuffle on/off |
| `spotify like` | Save current track to library |
| `spotify search <query>` | Search for tracks |
| `spotify search <query> --type album` | Search albums, artists, or playlists |
| `spotify search <query> --play` | Search and play the top result |
| `spotify devices` | List available Spotify devices |
