use std::{fmt::Display, path::PathBuf};

use id3::{Tag, TagLike};

#[derive(Default, Hash)]
pub struct Track {
    pub path: PathBuf,
    pub name: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>
}

impl Track {
    pub fn new(path: PathBuf) -> Self {
        let mut track = Track::default();
        match Tag::read_from_path(&path) {
            Ok(t) => {
                track.name = t.title().map(|s| s.to_string());
                track.artist = t.artist().map(|s| s.to_string());
                track.album = t.album().map(|s| s.to_string());
            },
            _ => (),
        }
        track.path = path;
        track
    }

    fn build_display_trail(&self) -> Option<String> {
        match (&self.artist, &self.album) {
            (Some(artist), Some(album)) => Some(format!("({}; {})", artist, album)),
            (Some(artist), None) => Some(format!("({})", artist)),
            (None, Some(album)) => Some(format!("({})", album)),
            _ => None
        }
    }
}

impl Display for Track {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (&self.name, self.build_display_trail()) {
            (Some(track), Some(trail)) => write!(f, "{} {}", track, trail),
            (Some(track), None) => write!(f, "{}", track),
            (None, Some(trail)) => write!(f, "{} {}", self.path.file_name().unwrap_or_default().to_string_lossy(), trail),
            (None, None) => write!(f, "{}", self.path.file_name().unwrap_or_default().to_string_lossy()),
        }
    }
}