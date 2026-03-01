use std::path::PathBuf;

#[derive(Debug)]
pub enum Cmd {
    // Discard everything else, play this
    Start(PathBuf),
    TogglePause,
    Enqueue(PathBuf),
    Quit,
}