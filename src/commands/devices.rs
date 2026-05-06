use anyhow::Result;
use colored::Colorize;
use comfy_table::{Cell, Table};
use rspotify::AuthCodeSpotify;
use rspotify::clients::OAuthClient;

pub async fn run(sp: &AuthCodeSpotify) -> Result<()> {
    let devices = sp.device().await?;

    if devices.is_empty() {
        println!("{}", "No devices found. Open Spotify somewhere.".dimmed());
        return Ok(());
    }

    let mut table = Table::new();
    table.set_header(vec!["Name", "Type", "Active", "Volume"]);
    for d in &devices {
        table.add_row(vec![
            Cell::new(&d.name),
            Cell::new(format!("{:?}", d._type)),
            Cell::new(if d.is_active { "✓" } else { "" }),
            Cell::new(d.volume_percent.map(|v| format!("{}%", v)).unwrap_or_else(|| "?".to_string())),
        ]);
    }
    println!("{table}");
    Ok(())
}
