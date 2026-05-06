use anyhow::Result;
use colored::Colorize;
use comfy_table::{Cell, Table};
use rspotify::AuthCodeSpotify;
use rspotify::clients::{BaseClient, OAuthClient};
use rspotify::model::{PlayContextId, PlayableId, SearchResult, SearchType};
use crate::format::format_artists;
use crate::SearchKind;

pub async fn run(
    sp: &AuthCodeSpotify,
    query: &str,
    kind: SearchKind,
    limit: u32,
    play: bool,
) -> Result<()> {
    let search_type = match kind {
        SearchKind::Track => SearchType::Track,
        SearchKind::Album => SearchType::Album,
        SearchKind::Artist => SearchType::Artist,
        SearchKind::Playlist => SearchType::Playlist,
    };

    let results = sp.search(query, search_type, None, None, Some(limit), None).await?;

    match results {
        SearchResult::Tracks(page) => {
            let items = page.items;
            if items.is_empty() {
                println!("{}", format!("No track results for '{query}'.").dimmed());
                return Ok(());
            }
            let mut table = Table::new();
            table.set_header(vec!["#", "Title", "Artist", "Album"]);
            for (i, t) in items.iter().enumerate() {
                let artists: Vec<String> = t.artists.iter().map(|a| a.name.clone()).collect();
                table.add_row(vec![
                    Cell::new(i + 1),
                    Cell::new(&t.name),
                    Cell::new(format_artists(&artists)),
                    Cell::new(&t.album.name),
                ]);
            }
            println!("{table}");
            if play {
                if let Some(top) = items.first() {
                    if let Some(id) = &top.id {
                        sp.start_uris_playback([PlayableId::Track(id.clone())], None, None, None).await?;
                        println!("{} {}", "▶ Playing:".green(), top.name);
                    }
                }
            }
        }
        SearchResult::Albums(page) => {
            let items = page.items;
            if items.is_empty() {
                println!("{}", format!("No album results for '{query}'.").dimmed());
                return Ok(());
            }
            let mut table = Table::new();
            table.set_header(vec!["#", "Album", "Artist", "Year"]);
            for (i, a) in items.iter().enumerate() {
                let artists: Vec<String> = a.artists.iter().map(|a| a.name.clone()).collect();
                let year = a.release_date.as_deref().unwrap_or("").get(..4).unwrap_or("").to_string();
                table.add_row(vec![
                    Cell::new(i + 1),
                    Cell::new(&a.name),
                    Cell::new(format_artists(&artists)),
                    Cell::new(year),
                ]);
            }
            println!("{table}");
            if play {
                if let Some(top) = items.first() {
                    if let Some(id) = &top.id {
                        sp.start_context_playback(PlayContextId::Album(id.clone()), None, None, None).await?;
                        println!("{} {}", "▶ Playing:".green(), top.name);
                    }
                }
            }
        }
        SearchResult::Artists(page) => {
            let items = page.items;
            if items.is_empty() {
                println!("{}", format!("No artist results for '{query}'.").dimmed());
                return Ok(());
            }
            let mut table = Table::new();
            table.set_header(vec!["#", "Artist", "Followers", "Genres"]);
            for (i, a) in items.iter().enumerate() {
                let followers = format!("{}", a.followers.total);
                let genres = a.genres.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
                table.add_row(vec![
                    Cell::new(i + 1),
                    Cell::new(&a.name),
                    Cell::new(followers),
                    Cell::new(genres),
                ]);
            }
            println!("{table}");
            if play {
                if let Some(top) = items.first() {
                    sp.start_context_playback(PlayContextId::Artist(top.id.clone()), None, None, None).await?;
                    println!("{} {}", "▶ Playing:".green(), top.name);
                }
            }
        }
        SearchResult::Playlists(page) => {
            let items = page.items;
            if items.is_empty() {
                println!("{}", format!("No playlist results for '{query}'.").dimmed());
                return Ok(());
            }
            let mut table = Table::new();
            table.set_header(vec!["#", "Playlist", "Owner", "Tracks"]);
            for (i, p) in items.iter().enumerate() {
                table.add_row(vec![
                    Cell::new(i + 1),
                    Cell::new(&p.name),
                    Cell::new(p.owner.display_name.as_deref().unwrap_or("")),
                    Cell::new(p.tracks.total),
                ]);
            }
            println!("{table}");
            if play {
                if let Some(top) = items.first() {
                    sp.start_context_playback(PlayContextId::Playlist(top.id.clone()), None, None, None).await?;
                    println!("{} {}", "▶ Playing:".green(), top.name);
                }
            }
        }
        _ => {}
    }

    Ok(())
}
