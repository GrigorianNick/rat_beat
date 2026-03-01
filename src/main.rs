use std::{any::Any, sync::mpsc};

use crate::music::music::MusicPlayer;

pub mod tui;
pub mod music;
pub mod model;

fn main() -> Result<(), Box<dyn Any + Send>>{

    let (tx, rx) = mpsc::channel();

    let mut handlers = vec![];

    handlers.push( std::thread::spawn(move || {
        tui::tui::run(tx).unwrap()
    }));

    handlers.push(std::thread::spawn(move || {
        let mut player = MusicPlayer::new(rx);
        player.play()
    }));

    for handler in handlers {
        handler.join()?;
    }
    Ok(())
}