#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerMetadata {
    pub playing: bool,
    pub title: String,
    pub artist: String,
    pub player: String,
    pub art_url: String,
    pub position_secs: f64,
    pub length_secs: f64,
}

impl PlayerMetadata {
    pub fn is_playing(&self) -> bool {
        self.playing
    }
}

pub fn parse_metadata(line: &str) -> (PlayerMetadata, bool) {
    let mut metadata = PlayerMetadata::default();
    let parts: Vec<&str> = line.split("|//|").collect();
    if parts.len() < 5 {
        return (metadata, false);
    }

    let status = parts[0].trim();
    metadata.title = parts[1].trim().to_string();
    metadata.artist = parts[2].trim().to_string();
    metadata.player = parts[3].trim().to_string();
    metadata.art_url = parts[4].trim().to_string();
    if parts.len() >= 7 {
        metadata.position_secs = parts[5].trim().parse::<f64>().unwrap_or(0.0) / 1_000_000.0;
        metadata.length_secs = parts[6].trim().parse::<f64>().unwrap_or(0.0) / 1_000_000.0;
    }

    let playing = status.eq_ignore_ascii_case("playing");
    let active = playing || status.eq_ignore_ascii_case("paused");
    metadata.playing = playing;
    (metadata, active)
}

pub fn merge_transient_metadata(
    previous: &PlayerMetadata,
    mut incoming: PlayerMetadata,
) -> PlayerMetadata {
    if previous.title.is_empty() && previous.artist.is_empty() {
        return incoming;
    }

    let same_player = !previous.player.is_empty()
        && !incoming.player.is_empty()
        && previous.player.eq_ignore_ascii_case(&incoming.player);
    if !same_player {
        return incoming;
    }

    if incoming.title.is_empty() {
        incoming.title = previous.title.clone();
        incoming.artist = previous.artist.clone();
        incoming.art_url = previous.art_url.clone();
    } else if incoming.title == previous.title {
        if incoming.artist.is_empty() {
            incoming.artist = previous.artist.clone();
        }
        if incoming.art_url.is_empty() {
            incoming.art_url = previous.art_url.clone();
        }
    }

    incoming
}

pub fn format_time(seconds: f64) -> String {
    if seconds <= 0.0 || seconds.is_nan() || seconds.is_infinite() {
        return "0:00".to_string();
    }

    let total = seconds as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_playerctl_metadata() {
        let (metadata, active) =
            parse_metadata("Playing|//|Song|//|Artist|//|player|//|art|//|1000000|//|2000000");

        assert!(active);
        assert!(metadata.playing);
        assert_eq!(metadata.title, "Song");
        assert_eq!(metadata.artist, "Artist");
        assert_eq!(metadata.position_secs, 1.0);
        assert_eq!(metadata.length_secs, 2.0);
    }

    #[test]
    fn paused_players_stay_active() {
        let (metadata, active) = parse_metadata("Paused|//|Song|//|Artist|//|player|//|art");

        assert!(active);
        assert!(!metadata.playing);
    }

    #[test]
    fn malformed_metadata_is_inactive() {
        let (metadata, active) = parse_metadata("Playing|//|Song");

        assert!(!active);
        assert_eq!(metadata, PlayerMetadata::default());
    }

    #[test]
    fn transient_metadata_keeps_the_previous_track() {
        let previous = PlayerMetadata {
            title: "Song".to_string(),
            artist: "Artist".to_string(),
            player: "player".to_string(),
            art_url: "art".to_string(),
            ..PlayerMetadata::default()
        };
        let incoming = PlayerMetadata {
            playing: true,
            player: "player".to_string(),
            ..PlayerMetadata::default()
        };

        let merged = merge_transient_metadata(&previous, incoming);

        assert_eq!(merged.title, "Song");
        assert_eq!(merged.artist, "Artist");
        assert_eq!(merged.art_url, "art");
    }

    #[test]
    fn a_different_player_replaces_metadata() {
        let previous = PlayerMetadata {
            title: "Song".to_string(),
            player: "a".to_string(),
            ..PlayerMetadata::default()
        };
        let incoming = PlayerMetadata {
            player: "b".to_string(),
            ..PlayerMetadata::default()
        };

        let merged = merge_transient_metadata(&previous, incoming);

        assert!(merged.title.is_empty());
    }

    #[test]
    fn formats_short_and_long_durations() {
        assert_eq!(format_time(0.0), "0:00");
        assert_eq!(format_time(65.0), "1:05");
        assert_eq!(format_time(3665.0), "1:01:05");
        assert_eq!(format_time(f64::NAN), "0:00");
    }
}
