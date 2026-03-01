use std::path::PathBuf;

use walkdir::WalkDir;

use crate::model::track::Track;

#[derive(Default)]
pub struct TrackStore {
    tracks: Vec<Track>
}

impl TrackStore {
    pub fn new(path: PathBuf) -> Self {
        let mut store = TrackStore::default();
        
        for entry in WalkDir::new(path) {
            if let Ok(entry) = entry {
                if let Some(ext) = entry.path().extension() {
                    if ext == "mp3" {
                        store.tracks.push(Track::new(entry.into_path()));
                    }
                }
            };
        }

        store
    }
}