use colored::Colorize;

pub fn format_artists(artists: &[String]) -> String {
    artists.join(", ")
}

pub fn format_duration(ms: u32) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn print_panel(title: &str, body: &str) {
    let width: usize = 52;
    let inner = width - 2;
    let border = "─".repeat(inner);
    println!("╭{}╮", border);
    println!("│ {:<width$}│", title.bold(), width = inner - 1);
    println!("├{}┤", border);
    for line in body.lines() {
        println!("│ {:<width$}│", line, width = inner - 1);
    }
    println!("╰{}╯", border);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_artists_single() {
        assert_eq!(format_artists(&["Radiohead".to_string()]), "Radiohead");
    }

    #[test]
    fn test_format_artists_multiple() {
        assert_eq!(
            format_artists(&["Jay-Z".to_string(), "Kanye West".to_string()]),
            "Jay-Z, Kanye West"
        );
    }

    #[test]
    fn test_format_artists_empty() {
        assert_eq!(format_artists(&[]), "");
    }

    #[test]
    fn test_format_duration_seconds() {
        assert_eq!(format_duration(35_000), "0:35");
    }

    #[test]
    fn test_format_duration_minutes() {
        assert_eq!(format_duration(213_000), "3:33");
    }

    #[test]
    fn test_format_duration_leading_zero() {
        assert_eq!(format_duration(65_000), "1:05");
    }
}
