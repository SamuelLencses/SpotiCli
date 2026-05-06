"""Spotify CLI - control Spotify from your terminal."""
from __future__ import annotations

import sys
import os
from pathlib import Path

import click
import spotipy
from spotipy.oauth2 import SpotifyOAuth
from rich.console import Console
from rich.table import Table
from rich.panel import Panel

# Scopes needed for full playback control + library reading.
SCOPES = " ".join([
    "user-read-playback-state",
    "user-modify-playback-state",
    "user-read-currently-playing",
    "user-library-read",
    "user-library-modify",
    "playlist-read-private",
    "playlist-read-collaborative",
])

CONFIG_DIR = Path.home() / ".config" / "spotify-cli"
CACHE_PATH = CONFIG_DIR / "token.cache"

console = Console()


def get_client() -> spotipy.Spotify:
    """Build an authenticated Spotipy client.

    Credentials come from env vars (SPOTIPY_CLIENT_ID, SPOTIPY_CLIENT_SECRET,
    SPOTIPY_REDIRECT_URI). On first run, a browser opens for OAuth; the token
    is cached so future runs are silent.
    """
    CONFIG_DIR.mkdir(parents=True, exist_ok=True)

    client_id = os.getenv("SPOTIPY_CLIENT_ID")
    client_secret = os.getenv("SPOTIPY_CLIENT_SECRET")
    redirect_uri = os.getenv("SPOTIPY_REDIRECT_URI", "http://127.0.0.1:8888/callback")

    if not client_id or not client_secret:
        console.print(
            "[red]Missing credentials.[/red] Set SPOTIPY_CLIENT_ID and "
            "SPOTIPY_CLIENT_SECRET environment variables.\n"
            "Get them from https://developer.spotify.com/dashboard"
        )
        sys.exit(1)

    auth = SpotifyOAuth(
        client_id=client_id,
        client_secret=client_secret,
        redirect_uri=redirect_uri,
        scope=SCOPES,
        cache_path=str(CACHE_PATH),
        open_browser=True,
    )
    return spotipy.Spotify(auth_manager=auth)


def require_active_device(sp: spotipy.Spotify) -> str | None:
    """Return active device id, or print a helpful message and return None."""
    devices = sp.devices().get("devices", [])
    active = next((d for d in devices if d.get("is_active")), None)
    if active:
        return active["id"]
    if devices:
        # No active device, but devices are available.
        console.print(
            "[yellow]No active device.[/yellow] Open Spotify on a device "
            "and start playback once, then retry. Available devices:"
        )
        for d in devices:
            console.print(f"  • {d['name']} ({d['type']})")
    else:
        console.print(
            "[yellow]No Spotify devices found.[/yellow] "
            "Open the Spotify app on your phone, desktop, or web player."
        )
    return None


def format_artists(artists: list[dict]) -> str:
    return ", ".join(a["name"] for a in artists)


# ---------------------------------------------------------------------------
# Click command group
# ---------------------------------------------------------------------------

@click.group()
@click.version_option("0.1.0", prog_name="spotify-cli")
def cli():
    """Control Spotify from the command line."""
    pass


@cli.command()
def now():
    """Show the currently playing track."""
    sp = get_client()
    current = sp.current_playback()
    if not current or not current.get("item"):
        console.print("[dim]Nothing is playing.[/dim]")
        return

    item = current["item"]
    progress_ms = current.get("progress_ms", 0)
    duration_ms = item.get("duration_ms", 0)

    def fmt(ms):
        s = ms // 1000
        return f"{s // 60}:{s % 60:02d}"

    state = "▶" if current.get("is_playing") else "⏸"
    body = (
        f"[bold]{item['name']}[/bold]\n"
        f"by {format_artists(item['artists'])}\n"
        f"on {item['album']['name']}\n\n"
        f"{state}  {fmt(progress_ms)} / {fmt(duration_ms)}"
    )
    console.print(Panel(body, title="Now Playing", border_style="green"))


@cli.command()
def play():
    """Resume playback."""
    sp = get_client()
    if not require_active_device(sp):
        return
    sp.start_playback()
    console.print("[green]▶ Playing[/green]")


@cli.command()
def pause():
    """Pause playback."""
    sp = get_client()
    try:
        sp.pause_playback()
        console.print("[yellow]⏸ Paused[/yellow]")
    except spotipy.SpotifyException as e:
        console.print(f"[red]Error:[/red] {e.msg}")


@cli.command()
def next():
    """Skip to the next track."""
    sp = get_client()
    sp.next_track()
    console.print("[cyan]⏭ Next[/cyan]")


@cli.command()
def prev():
    """Go to the previous track."""
    sp = get_client()
    sp.previous_track()
    console.print("[cyan]⏮ Previous[/cyan]")


@cli.command()
@click.argument("level", type=click.IntRange(0, 100))
def volume(level: int):
    """Set volume (0-100)."""
    sp = get_client()
    sp.volume(level)
    console.print(f"[blue]🔊 Volume: {level}%[/blue]")


@cli.command()
@click.argument("query", nargs=-1, required=True)
@click.option("--type", "kind", default="track",
              type=click.Choice(["track", "album", "artist", "playlist"]))
@click.option("--limit", default=10, type=click.IntRange(1, 50))
@click.option("--play", "play_first", is_flag=True,
              help="Play the top result immediately.")
def search(query: tuple[str, ...], kind: str, limit: int, play_first: bool):
    """Search for tracks/albums/artists/playlists."""
    sp = get_client()
    q = " ".join(query)
    results = sp.search(q=q, type=kind, limit=limit)
    items = results[f"{kind}s"]["items"]

    if not items:
        console.print(f"[dim]No {kind} results for '{q}'.[/dim]")
        return

    table = Table(title=f"{kind.title()} results for '{q}'")
    table.add_column("#", style="dim", width=3)

    if kind == "track":
        table.add_column("Title")
        table.add_column("Artist")
        table.add_column("Album")
        for i, t in enumerate(items, 1):
            table.add_row(str(i), t["name"], format_artists(t["artists"]),
                          t["album"]["name"])
    elif kind == "album":
        table.add_column("Album")
        table.add_column("Artist")
        table.add_column("Year")
        for i, a in enumerate(items, 1):
            year = (a.get("release_date") or "")[:4]
            table.add_row(str(i), a["name"], format_artists(a["artists"]), year)
    elif kind == "artist":
        table.add_column("Artist")
        table.add_column("Followers")
        table.add_column("Genres")
        for i, a in enumerate(items, 1):
            followers = f"{a['followers']['total']:,}"
            genres = ", ".join(a.get("genres", [])[:3])
            table.add_row(str(i), a["name"], followers, genres)
    elif kind == "playlist":
        table.add_column("Playlist")
        table.add_column("Owner")
        table.add_column("Tracks")
        for i, p in enumerate(items, 1):
            if not p:  # Spotify occasionally returns nulls.
                continue
            table.add_row(str(i), p["name"], p["owner"]["display_name"],
                          str(p["tracks"]["total"]))

    console.print(table)

    if play_first:
        if not require_active_device(sp):
            return
        top = items[0]
        if kind == "track":
            sp.start_playback(uris=[top["uri"]])
        else:
            sp.start_playback(context_uri=top["uri"])
        console.print(f"[green]▶ Playing:[/green] {top['name']}")


@cli.command()
def devices():
    """List available Spotify devices."""
    sp = get_client()
    devs = sp.devices().get("devices", [])
    if not devs:
        console.print("[dim]No devices found. Open Spotify somewhere.[/dim]")
        return

    table = Table(title="Devices")
    table.add_column("Name")
    table.add_column("Type")
    table.add_column("Active")
    table.add_column("Volume")
    for d in devs:
        table.add_row(
            d["name"],
            d["type"],
            "✓" if d["is_active"] else "",
            f"{d.get('volume_percent', '?')}%",
        )
    console.print(table)


@cli.command()
def like():
    """Save the current track to your library."""
    sp = get_client()
    current = sp.current_playback()
    if not current or not current.get("item"):
        console.print("[dim]Nothing is playing.[/dim]")
        return
    track_id = current["item"]["id"]
    sp.current_user_saved_tracks_add([track_id])
    console.print(f"[green]♥ Liked:[/green] {current['item']['name']}")


@cli.command()
def shuffle():
    """Toggle shuffle on/off."""
    sp = get_client()
    current = sp.current_playback()
    new_state = not (current and current.get("shuffle_state"))
    sp.shuffle(new_state)
    console.print(f"🔀 Shuffle {'on' if new_state else 'off'}")


if __name__ == "__main__":
    cli()